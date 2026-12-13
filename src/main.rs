use std::env;
use std::eprintln;
use std::println;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Error: Expected exactly one file path.");
        eprintln!("Usage: dns-log-analyzer <file_path>");

        return ExitCode::FAILURE
    }

    let file_path = &args[1];

    let file = match File::open(file_path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Error: Failed to open '{}': {}", file_path, error);
            return ExitCode::FAILURE
        }
    };

    let reader = BufReader::new(file);

    println!("DNS Log Analyzer");
    println!("================");
    println!("Input file: {}\n", file_path);

    let mut line_count: u64 = 0;
    for line_result in reader.lines() {
        match line_result {
            Ok(line) => {
                println!("{}", line);
                line_count += 1;
            },
            Err(error) => {
                eprintln!(
                    "Error: Failed to read line {}: {}", 
                    line_count + 1,
                    error
                );

                return ExitCode::FAILURE
            }
        }
    }
    println!("\nTotal lines read: {}", line_count);

    ExitCode::SUCCESS
}
