#![forbid(unsafe_code)]

mod ast;
mod highlight;
mod parser;
mod renderer;
mod themes;

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: view-session <file.chat.md>");
        process::exit(1);
    }

    let file_path = &args[1];

    let input = match fs::read_to_string(file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            process::exit(1);
        }
    };

    let chat_log = match parser::parse(&input) {
        Ok(log) => log,
        Err(e) => {
            eprintln!("Error parsing file '{}': {}", file_path, e);
            process::exit(1);
        }
    };

    let html = renderer::render(&chat_log);

    // Write to temp file
    let temp_path = env::temp_dir().join(format!("view-session-{}.html", process::id()));
    if let Err(e) = fs::write(&temp_path, &html) {
        eprintln!("Error writing temp file: {}", e);
        process::exit(1);
    }

    // Open in default browser
    if let Err(e) = open::that(&temp_path) {
        eprintln!("Error opening browser: {}", e);
        eprintln!("HTML file written to: {}", temp_path.display());
        process::exit(1);
    }
}
