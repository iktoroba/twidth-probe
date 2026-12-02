# twidth-probe

Resolve a terminal width and wrap text so no line exceeds it. The width comes
from an explicit `--width` flag, the `COLUMNS` environment variable, or the
value passed to `--fallback` (default 80). Rust standard library only.

cargo run -- --fallback 100 --width 72 "wrap this sentence to the detected column count"

Build and test with `cargo test`; the binary is called `twidth`.
