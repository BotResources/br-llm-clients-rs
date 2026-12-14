use br_llm_clients_common_call::{PayloadError, ProviderEvent};
use br_llm_messages::ResponseEnding;
use serde_json::Value;

use crate::decode::Decoder;
use crate::decode_fields::{Fields, malformed, object_field};
use crate::decode_stop::{read_stop_details, read_stop_reason};

impl Decoder {
    pub(crate) fn message_start(
        &mut self,
        fields: &Fields,
    ) -> Result<Vec<ProviderEvent>, PayloadError> {
        if self.started {
            return Err(malformed("a second message_start"));
        }
        let message = object_field(fields, "message")?;
        self.started = true;
        let mut events: Vec<ProviderEvent> = Vec::new();
        events.extend(non_empty_text(message, "model").map(ProviderEvent::Model));
        events.extend(non_empty_text(message, "id").map(ProviderEvent::ResponseId));
        events.extend(self.merge_usage(message.get("usage"))?);
        Ok(events)
    }

    pub(crate) fn message_delta(
        &mut self,
        fields: &Fields,
    ) -> Result<Vec<ProviderEvent>, PayloadError> {
        let delta = object_field(fields, "delta")?;
        if let Some(reason) = read_stop_reason(delta)? {
            self.stop_reason = Some(reason);
        }
        if let Some(detail) = read_stop_details(delta) {
            self.stop_detail = Some(detail);
        }
        self.merge_usage(fields.get("usage"))
    }

    pub(crate) fn message_stop(&mut self) -> Vec<ProviderEvent> {
        let mut events = if self.stop_reason == Some(ResponseEnding::tool_use()) {
            self.blocks.release_held()
        } else {
            self.blocks.drop_held();
            Vec::new()
        };
        events.extend(self.stop_detail.take().map(ProviderEvent::StopDetail));
        events.extend(self.stop_reason.clone().map(ProviderEvent::Stop));
        events.push(ProviderEvent::Complete);
        events
    }

    fn merge_usage(&mut self, usage: Option<&Value>) -> Result<Vec<ProviderEvent>, PayloadError> {
        let before = self.usage;
        self.usage.merge(usage)?;
        let mut events = Vec::new();
        if self.usage != before {
            events.extend(self.usage.usage()?.map(ProviderEvent::Usage));
        }
        events.extend(self.raw_usage.merge(usage).map(ProviderEvent::RawUsage));
        Ok(events)
    }
}

fn non_empty_text(fields: &Fields, name: &str) -> Option<String> {
    fields
        .get(name)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}
