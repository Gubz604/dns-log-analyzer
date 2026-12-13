use std::env;
use std::eprintln;
use std::println;
use std::process;

fn main() {
    let args: Vec<String>= env::args().collect();

    if args.len() != 2 {
        eprintln!("Error: Expected exactly one file path.");
        eprintln!("Usage: dns-log-analyzer <file_path>");

        process::exit(1);
    }

    let file_path = &args[1];

    println!("DNS Log Analyzer");
    println!("================");
    println!("Input file: {}", file_path);
}
