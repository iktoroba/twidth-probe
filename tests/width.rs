use twidth::width::{clamp_width, parse_hint, WidthCache, DEFAULT_FALLBACK, MAX_WIDTH};
use twidth::wrap::{wrap_line, wrap_text};

#[test]
fn parses_numeric_hint() {
    assert_eq!(parse_hint(" 120 "), Some(120));
    assert_eq!(parse_hint("40"), Some(40));
}

#[test]
fn rejects_zero_and_garbage() {
    assert_eq!(parse_hint("0"), None);
    assert_eq!(parse_hint("wide"), None);
    assert_eq!(parse_hint(""), None);
}

#[test]
fn caps_absurd_hint() {
    assert_eq!(parse_hint("99999"), Some(MAX_WIDTH));
}

#[test]
fn clamp_falls_back() {
    assert_eq!(clamp_width(0, 100), 100);
    assert_eq!(clamp_width(72, 100), 72);
    assert_eq!(clamp_width(MAX_WIDTH + 1, 0), DEFAULT_FALLBACK);
}

#[test]
fn cache_memoises_sources() {
    let mut cache = WidthCache::new();
    assert!(cache.is_empty());
    cache.record("flag", 90);
    assert_eq!(cache.lookup("flag"), Some(90));
    assert_eq!(cache.len(), 1);
}

#[test]
fn wraps_words_to_width() {
    let lines = wrap_line("alpha beta gamma delta", 11);
    assert_eq!(lines, vec!["alpha beta".to_string(), "gamma delta".to_string()]);
}

#[test]
fn hard_splits_long_words() {
    assert_eq!(wrap_line("abcdefgh", 3), vec!["abc", "def", "gh"]);
}

#[test]
fn preserves_blank_lines() {
    let lines = wrap_text("one\n\ntwo", 40);
    assert_eq!(lines, vec!["one".to_string(), String::new(), "two".to_string()]);
}
