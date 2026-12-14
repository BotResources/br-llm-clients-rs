// OpenAI writes a wrong key in its message in a masked form: the first characters, a
// run of stars, the last characters (`sk-inval****************ding`). The secrets of a
// call match only the whole key, so this form is removed here. The rest of the message
// stays as OpenAI wrote it.
const STARS: &str = "****";
const REDACTED: &str = "[redacted]";
const EDGES: &[char] = &['.', ',', ';', ':', '(', ')', '"', '\'', '`'];

pub(crate) fn without_masked_keys(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(start) = rest.find(|c: char| !c.is_whitespace()) {
        let (space, word_on) = rest.split_at(start);
        out.push_str(space);
        let end = word_on.find(char::is_whitespace).unwrap_or(word_on.len());
        let (word, after) = word_on.split_at(end);
        out.push_str(&masked(word));
        rest = after;
    }
    out.push_str(rest);
    out
}

fn masked(word: &str) -> String {
    let after_lead = word.trim_start_matches(EDGES);
    let core = after_lead.trim_end_matches(EDGES);
    if !core.contains(STARS) {
        return word.to_owned();
    }
    let lead = word.strip_suffix(after_lead).unwrap_or_default();
    let tail = after_lead.strip_prefix(core).unwrap_or_default();
    format!("{lead}{REDACTED}{tail}")
}

#[cfg(test)]
mod tests {
    use super::without_masked_keys;

    #[test]
    fn given_a_message_with_a_masked_key_when_cleaned_then_only_the_key_is_redacted() {
        assert_eq!(
            without_masked_keys(
                "Incorrect API key provided: sk-inval****************ding. You can find your API key at https://x."
            ),
            "Incorrect API key provided: [redacted]. You can find your API key at https://x."
        );
        assert_eq!(
            without_masked_keys("key (sk-proj-****ab12)\nagain"),
            "key ([redacted])\nagain"
        );
    }

    #[test]
    fn given_a_message_without_a_masked_key_when_cleaned_then_it_is_unchanged() {
        for message in [
            "",
            "  Rate limit reached  ",
            "a * b ** c *** d",
            "sk-...ab12",
        ] {
            assert_eq!(without_masked_keys(message), message);
        }
    }
}
