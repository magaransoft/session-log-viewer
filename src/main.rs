#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut file_path = None;
    let mut output_path = None;
    let mut no_browser = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--no-browser" => no_browser = true,
            "--output" | "-o" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Error: --output requires a file path argument");
                    process::exit(1);
                }
                output_path = Some(args[i].clone());
            }
            arg if arg.starts_with('-') => {
                eprintln!("Unknown option: {}", arg);
                process::exit(1);
            }
            _ => {
                if file_path.is_some() {
                    eprintln!("Error: multiple input files not supported");
                    process::exit(1);
                }
                file_path = Some(args[i].clone());
            }
        }
        i += 1;
    }

    let file_path = match file_path {
        Some(p) => p,
        None => {
            eprintln!("Usage: view-session [--output|-o <file>] [--no-browser] <file.chat.md>");
            process::exit(1);
        }
    };

    let input = match fs::read_to_string(&file_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", file_path, e);
            process::exit(1);
        }
    };

    let chat_log = match view_session::parser::parse(&input) {
        Ok(log) => log,
        Err(e) => {
            eprintln!("Error parsing file '{}': {}", file_path, e);
            process::exit(1);
        }
    };

    let html = view_session::renderer::render(&chat_log);

    let dest = match output_path {
        Some(p) => std::path::PathBuf::from(p),
        None => {
            let input_stem = std::path::Path::new(&file_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("session");
            env::temp_dir().join(format!("view-session-{}.html", input_stem))
        }
    };

    if let Err(e) = fs::write(&dest, &html) {
        eprintln!("Error writing file: {}", e);
        process::exit(1);
    }

    if no_browser {
        println!("{}", dest.display());
    } else if let Err(e) = open::that(&dest) {
        eprintln!("Error opening browser: {}", e);
        eprintln!("HTML file written to: {}", dest.display());
        process::exit(1);
    }
}
