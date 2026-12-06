//! Word wrapping that never exceeds a requested column count.

/// Splits `text` into lines no wider than `width` columns.
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let limit = width.max(1);
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.trim().is_empty() {
            out.push(String::new());
            continue;
        }
        out.extend(wrap_line(paragraph, limit));
    }
    out
}

/// Wraps a single line, hard-splitting words that exceed the limit.
pub fn wrap_line(line: &str, width: usize) -> Vec<String> {
    let limit = width.max(1);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in line.split_whitespace() {
        for chunk in split_word(word, limit) {
            if current.is_empty() {
                current.push_str(&chunk);
            } else if current.chars().count() + 1 + chunk.chars().count() <= limit {
                current.push(' ');
                current.push_str(&chunk);
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(&chunk);
            }
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Splits an over-long word into limit-sized chunks on char boundaries.
fn split_word(word: &str, limit: usize) -> Vec<String> {
    if word.chars().count() <= limit {
        return vec![word.to_string()];
    }
    let mut chunks = Vec::new();
    let mut buf = String::new();
    for ch in word.chars() {
        if buf.chars().count() == limit {
            chunks.push(std::mem::take(&mut buf));
        }
        buf.push(ch);
    }
    if !buf.is_empty() {
        chunks.push(buf);
    }
    chunks
}
