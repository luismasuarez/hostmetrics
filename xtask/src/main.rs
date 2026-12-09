//! Repository automation.

#![forbid(unsafe_code)]

mod openapi;

fn main() {
    let command = std::env::args().nth(1);

    match command.as_deref() {
        None | Some("-h" | "--help") => print_help(),
        Some("openapi") => {
            if let Err(error) = openapi::generate() {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        Some(other) => {
            eprintln!("unknown xtask command: {other}");
            std::process::exit(2);
        }
    }
}

fn print_help() {
    println!("Usage: cargo xtask <command>");
    println!();
    println!("Commands:");
    println!("  openapi   Generate openapi/openapi.json (M2)");
}
