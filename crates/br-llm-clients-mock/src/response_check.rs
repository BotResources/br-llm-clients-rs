use br_llm_clients_core::{Capabilities, ClientError, ClientRequest, ClientSettings, OutputMode};
use br_llm_messages::{ContentBlock, ModelResponse, ResponseEnding};

#[derive(Default)]
struct Counts {
    text: usize,
    structured: usize,
    tool_calls: usize,
    provider: usize,
}

impl Counts {
    fn has_content(&self) -> bool {
        self.text > 0 || self.structured > 0 || self.tool_calls > 0 || self.provider > 0
    }
}

fn count(response: &ModelResponse) -> Counts {
    let mut counts = Counts::default();
    for block in response.blocks() {
        match block {
            ContentBlock::Text(_) | ContentBlock::Compaction(_) => {
                counts.text = counts.text.saturating_add(1)
            }
            ContentBlock::StructuredContent(_) => {
                counts.structured = counts.structured.saturating_add(1)
            }
            ContentBlock::RuntimeToolCall(_) => {
                counts.tool_calls = counts.tool_calls.saturating_add(1)
            }
            ContentBlock::ProviderToolCall(_)
            | ContentBlock::ProviderToolResult(_)
            | ContentBlock::ProviderToolExecutionRecord(_) => {
                counts.provider = counts.provider.saturating_add(1)
            }
            _ => {}
        }
    }
    counts
}

// A refusal is an error whatever the reply holds; a filtering blocks only a reply that
// holds nothing the caller asked for. The mock has no provider words to give.
pub(crate) fn check(
    capabilities: &Capabilities,
    settings: &ClientSettings,
    request: &ClientRequest,
    response: &ModelResponse,
) -> Result<(), ClientError> {
    let counts = count(response);
    let ending = response.ending();
    if matches!(ending, ResponseEnding::Refusal { .. }) {
        return Err(ClientError::ContentBlocked { detail: None });
    }
    let blocked = matches!(ending, ResponseEnding::Filtering { .. });
    if !counts.has_content() {
        return Err(if blocked {
            ClientError::ContentBlocked { detail: None }
        } else {
            ClientError::ReplyUnusable {
                ending: ending.clone(),
                max_output_tokens: matches!(ending, ResponseEnding::OutputExhaustion { .. })
                    .then(|| settings.max_output_tokens()),
            }
        });
    }
    let structured = matches!(request.output(), OutputMode::Structured(_));
    if structured && counts.structured == 0 && counts.tool_calls == 0 && blocked {
        return Err(ClientError::ContentBlocked { detail: None });
    }
    if structured {
        check_structured_shape(capabilities, request, &counts)
    } else if counts.structured > 0 {
        Err(malformed(
            "a structured block in a reply to a plain request",
        ))
    } else {
        Ok(())
    }
}

fn check_structured_shape(
    capabilities: &Capabilities,
    request: &ClientRequest,
    counts: &Counts,
) -> Result<(), ClientError> {
    let tools_allowed =
        !request.tools().is_empty() && capabilities.accepts_structured_output_with_tools();
    let one_value = counts.structured == 1 && counts.text == 0 && counts.tool_calls == 0;
    let calls_instead = tools_allowed && counts.structured == 0 && counts.tool_calls > 0;
    if one_value || calls_instead {
        return Ok(());
    }
    Err(malformed("the response does not fit a structured request"))
}

fn malformed(detail: &str) -> ClientError {
    ClientError::MalformedResponse {
        detail: detail.to_owned(),
    }
}
