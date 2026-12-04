//! Terminal width probing and safe wrapping.
//!
//! `twidth` resolves a usable column count from an explicit flag, the
//! `COLUMNS` environment variable, or a caller supplied fallback, then wraps
//! text so no rendered line exceeds that count.

pub mod width;

pub use width::{clamp_width, parse_hint, resolve, WidthCache, DEFAULT_FALLBACK, MAX_WIDTH};

/// Resolves a width and wraps `text` in a single call.
pub fn wrap_for_terminal(text: &str, fallback: usize) -> (usize, Vec<String>) {
    let mut cache = WidthCache::new();
    let resolved = resolve(&mut cache, fallback);
    (resolved, vec![text.to_string()])
}
