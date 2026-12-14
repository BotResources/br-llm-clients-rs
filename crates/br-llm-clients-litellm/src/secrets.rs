use br_llm_clients_common_http::Secret;

const ABBREVIATION_PREFIX: &str = "sk-...";
const ABBREVIATION_TAIL: usize = 4;
// The proxy writes the hash of a refused key in its message, after this label.
const KEY_HASH_LABEL: &str = "Key Hash (Token) =";
const REDACTED: &str = "[redacted]";
const HASH_END: &[char] = &[',', '.', ';'];

pub(crate) fn key_secrets(key: &Secret) -> Vec<Secret> {
    let mut secrets = vec![key.clone()];
    secrets.extend(abbreviated(key.expose()));
    secrets
}

fn abbreviated(key: &str) -> Option<Secret> {
    let start = key.len().checked_sub(ABBREVIATION_TAIL)?;
    let tail = key.get(start..)?;
    Secret::new(format!("{ABBREVIATION_PREFIX}{tail}")).ok()
}

// The message with the value of every `Key Hash (Token) =` removed; the rest is kept.
pub(crate) fn without_key_hash(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some((before, after)) = rest.split_once(KEY_HASH_LABEL) {
        out.push_str(before);
        out.push_str(KEY_HASH_LABEL);
        let value = after.trim_start();
        out.push_str(after.strip_suffix(value).unwrap_or_default());
        let end = value
            .find(|c: char| c.is_whitespace() || HASH_END.contains(&c))
            .unwrap_or(value.len());
        let (hash, tail) = value.split_at(end);
        if !hash.is_empty() {
            out.push_str(REDACTED);
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}
