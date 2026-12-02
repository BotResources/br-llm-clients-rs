// A long, fixed text so that every cached prefix passes the minimum the model caches
// (1 024 tokens for the OpenAI family; the cache grows by 128 tokens). About 6 000 tokens.
pub fn long_context(title: &str) -> String {
    let mut text = format!("{title}\nReference notes of the recipe book, one fact per line.\n");
    for line in 1..=260u32 {
        let ingredient = line.wrapping_mul(7) % 31;
        let minutes = line % 13 + 2;
        text.push_str(&format!(
            "Fact {line}: step {line} of recipe {} uses ingredient {ingredient}, takes {minutes} minutes and is done at {} degrees.\n",
            line % 17,
            150 + (line % 9) * 10
        ));
    }
    text
}
