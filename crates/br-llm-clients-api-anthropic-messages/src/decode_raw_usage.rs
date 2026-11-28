use serde_json::{Map, Value};

#[derive(Debug, Default)]
pub(crate) struct RawUsage {
    held: Map<String, Value>,
}

impl RawUsage {
    pub(crate) fn merge(&mut self, usage: Option<&Value>) -> Option<Map<String, Value>> {
        let Some(Value::Object(later)) = usage else {
            return None;
        };
        let before = self.held.clone();
        merge_into(&mut self.held, later);
        (self.held != before).then(|| self.held.clone())
    }
}

fn merge_into(stored: &mut Map<String, Value>, later: &Map<String, Value>) {
    for (name, value) in later {
        match (stored.get_mut(name), value) {
            (_, Value::Null) => {}
            (Some(Value::Object(inner)), Value::Object(update)) => merge_into(inner, update),
            (_, Value::Object(update)) => {
                let mut fresh = Map::new();
                merge_into(&mut fresh, update);
                stored.insert(name.clone(), Value::Object(fresh));
            }
            (_, other) => {
                stored.insert(name.clone(), other.clone());
            }
        }
    }
}
