//! Repository automation.

#![forbid(unsafe_code)]

mod openapi;

fn main() {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next();
    let flags: Vec<String> = arguments.collect();

    match command.as_deref() {
        None | Some("-h" | "--help") => print_help(),
        Some("openapi") => {
            let check = match flags.as_slice() {
                [] => false,
                [flag] if flag == "--check" => true,
                _ => {
                    eprintln!("usage: cargo xtask openapi [--check]");
                    std::process::exit(2);
                }
            };
            if let Err(error) = openapi::generate(check) {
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
    println!("  openapi [--check]   Generate or verify openapi/openapi.json");
}
