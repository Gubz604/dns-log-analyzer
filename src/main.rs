use std::{path::Path, println, process::ExitCode};

use crate::ingestion::ingest_file;

mod model;
mod parser;
mod ingestion;

fn main() -> ExitCode {
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    println!("DNS Log Analyzer v{VERSION}\n");

    let path = Path::new("samples/mixed.log");

    match ingest_file(path) {
        Ok(ingestion) => {
            println!("Ingestion summary");
            println!("-----------------");
            println!("Total lines: \t\t{}", ingestion.total_lines());
            println!("Valid Records: \t\t{}", ingestion.get_records_total());
            println!("Malformed records: \t{}", ingestion.get_errors_total());
            if ingestion.get_errors_total() > 0 {
                println!("\n\nLine errors:");
                let errors = ingestion.get_errors();
                for error in errors {
                    println!("Line {}: {}", error.get_line_number(), error.get_error());
                }
            }
        },
        Err(error) => {
            eprintln!("Error ingesting file: {} -- {}", path.display(), error);
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
