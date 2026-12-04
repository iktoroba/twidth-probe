//! Terminal width resolution from environment hints and explicit fallbacks.

use std::collections::HashMap;
use std::env;

/// Smallest width the probe will report.
pub const MIN_WIDTH: usize = 1;
/// Largest width accepted from an untrusted hint.
pub const MAX_WIDTH: usize = 1000;
/// Width used when nothing else resolves.
pub const DEFAULT_FALLBACK: usize = 80;

/// Parses a raw `COLUMNS`-style hint, rejecting zero and non-numeric values.
pub fn parse_hint(raw: &str) -> Option<usize> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let value: usize = trimmed.parse().ok()?;
    if value < MIN_WIDTH {
        return None;
    }
    Some(value.min(MAX_WIDTH))
}

/// Clamps an explicit width, falling back when the value is out of range.
pub fn clamp_width(value: usize, fallback: usize) -> usize {
    if (MIN_WIDTH..=MAX_WIDTH).contains(&value) {
        value
    } else if (MIN_WIDTH..=MAX_WIDTH).contains(&fallback) {
        fallback
    } else {
        DEFAULT_FALLBACK
    }
}

/// Memoised width lookups keyed by source label.
#[derive(Debug, Default)]
pub struct WidthCache {
    entries: HashMap<String, usize>,
}

impl WidthCache {
    /// Creates an empty cache.
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    /// Records a width for `source` after clamping and returns the stored value.
    pub fn record(&mut self, source: &str, width: usize) -> usize {
        let clamped = clamp_width(width, DEFAULT_FALLBACK);
        self.entries.insert(source.to_string(), clamped);
        clamped
    }

    /// Returns the width stored for `source`, if any.
    pub fn lookup(&self, source: &str) -> Option<usize> {
        self.entries.get(source).copied()
    }

    /// Number of cached sources.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when nothing has been recorded yet.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Resolves the width, consulting `COLUMNS` before the fallback value.
pub fn resolve(cache: &mut WidthCache, fallback: usize) -> usize {
    if let Some(width) = cache.lookup("flag") {
        return width;
    }
    if let Some(raw) = env::var_os("COLUMNS") {
        if let Some(width) = raw.to_str().and_then(parse_hint) {
            return cache.record("COLUMNS", width);
        }
    }
    cache.record("fallback", clamp_width(fallback, DEFAULT_FALLBACK))
}
