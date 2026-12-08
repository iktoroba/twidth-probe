use std::process::ExitCode;

use twidth::width::{self, WidthCache};
use twidth::wrap;

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("twidth: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<ExitCode, String> {
    let mut fallback = width::DEFAULT_FALLBACK;
    let mut explicit: Option<usize> = None;
    let mut text: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--fallback" => {
                index += 1;
                let raw = args.get(index).ok_or("--fallback needs a value")?;
                fallback = raw
                    .parse()
                    .map_err(|_| format!("invalid fallback width: {raw}"))?;
            }
            "--width" => {
                index += 1;
                let raw = args.get(index).ok_or("--width needs a value")?;
                let value: usize = raw.parse().map_err(|_| format!("invalid width: {raw}"))?;
                explicit = Some(value);
            }
            "--help" | "-h" => {
                print_help();
                return Ok(ExitCode::SUCCESS);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag: {other}"));
            }
            other => text = Some(other.to_string()),
        }
        index += 1;
    }

    let mut cache = WidthCache::new();
    if let Some(value) = explicit {
        cache.record("flag", value);
    }
    let resolved = width::resolve(&mut cache, fallback);

    match text {
        Some(value) => {
            for line in wrap::wrap_text(&value, resolved) {
                println!("{line}");
            }
        }
        None => println!("{resolved}"),
    }
    Ok(ExitCode::SUCCESS)
}

fn print_help() {
    println!("twidth [--fallback N] [--width N] [TEXT]");
    println!();
    println!("Prints the resolved width, or wraps TEXT to it when given.");
    println!("Resolution order: --width, COLUMNS, then --fallback (default 80).");
}
