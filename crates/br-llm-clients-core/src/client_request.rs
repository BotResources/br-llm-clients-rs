use std::collections::HashSet;

use br_llm_messages::{EntryId, PlainText, ProjectedThread, TurnId};

use crate::build_error::BuildError;
use crate::output_mode::OutputMode;
use crate::tool::ToolSpec;

#[derive(Debug, Clone, PartialEq)]
pub struct ClientRequest {
    system: Option<PlainText>,
    history: ProjectedThread,
    reply_turn: TurnId,
    reply_entry: EntryId,
    tools: Vec<ToolSpec>,
    output: OutputMode,
    last_user_text: Option<PlainText>,
    tool_calls_forbidden: bool,
    compaction_instructions: Option<PlainText>,
}

impl ClientRequest {
    pub fn new(
        system: Option<PlainText>,
        history: ProjectedThread,
        reply_turn: TurnId,
        reply_entry: EntryId,
        tools: Vec<ToolSpec>,
        output: OutputMode,
    ) -> Result<Self, BuildError> {
        if history.turns().is_empty() {
            return Err(BuildError::EmptyThread);
        }
        check_tool_names(&tools)?;
        Ok(Self {
            system,
            history,
            reply_turn,
            reply_entry,
            tools,
            output,
            last_user_text: None,
            tool_calls_forbidden: false,
            compaction_instructions: None,
        })
    }

    pub fn with_last_user_text(mut self, text: PlainText) -> Result<Self, BuildError> {
        if self.compaction_instructions.is_some() {
            return Err(BuildError::CompactionWithLastUserText);
        }
        self.last_user_text = Some(text);
        Ok(self)
    }

    pub fn with_tool_calls_forbidden(mut self) -> Self {
        self.tool_calls_forbidden = true;
        self
    }

    pub fn with_compaction(mut self, instructions: PlainText) -> Result<Self, BuildError> {
        if self.last_user_text.is_some() {
            return Err(BuildError::CompactionWithLastUserText);
        }
        self.compaction_instructions = Some(instructions);
        Ok(self)
    }

    pub fn system(&self) -> Option<&PlainText> {
        self.system.as_ref()
    }

    pub fn history(&self) -> &ProjectedThread {
        &self.history
    }

    pub fn reply_turn(&self) -> TurnId {
        self.reply_turn
    }

    pub fn reply_entry(&self) -> EntryId {
        self.reply_entry
    }

    pub fn tools(&self) -> &[ToolSpec] {
        &self.tools
    }

    pub fn output(&self) -> &OutputMode {
        &self.output
    }

    pub fn last_user_text(&self) -> Option<&PlainText> {
        self.last_user_text.as_ref()
    }

    pub fn tool_calls_forbidden(&self) -> bool {
        self.tool_calls_forbidden
    }

    pub fn compaction_instructions(&self) -> Option<&PlainText> {
        self.compaction_instructions.as_ref()
    }
}

fn check_tool_names(tools: &[ToolSpec]) -> Result<(), BuildError> {
    let mut seen = HashSet::new();
    for tool in tools {
        if !seen.insert(tool.name()) {
            return Err(BuildError::DuplicateToolName {
                name: tool.name().clone(),
            });
        }
    }
    Ok(())
}
