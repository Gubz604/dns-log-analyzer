use std::net::IpAddr;
use std::println;
use std::process::ExitCode;

mod model;
mod parser;
mod ingestion;
mod cli;
mod stats;

use clap::Parser;

use crate::ingestion::ingest_file;
use crate::cli::Cli;
use crate::stats::analyze_queries;

fn main() -> ExitCode {
    const VERSION: &str = env!("CARGO_PKG_VERSION");

    let cli = Cli::parse();

    println!("DNS Log Analyzer v{VERSION}\n");

    let path = &cli.input_file;

    match ingest_file(path) {
        Ok(ingestion) => {
            println!("Ingestion summary");
            println!("-----------------");
            println!("Total lines: {:>15}", ingestion.total_lines());
            println!("Valid Records: {:>13}", ingestion.get_records_total());
            println!("Malformed records: {:>9}", ingestion.get_errors_total());

            let stats = analyze_queries(ingestion.get_records());
            println!("\nQuery statistics");
            println!("----------------");
            println!("Total queries:{:>14}", stats.get_total_queries());
            let no_error_rate = stats.get_noerror_rate();
            println!("NOERROR rate:\t{no_error_rate:.2}%");
            let nx_domain_rate =  stats.get_nxdomain_rate();
            println!("NXDOMAIN rate:\t{nx_domain_rate:.2}%");
            println!("\nQuery types");
            println!("-------------");
            let mut query_types: Vec<(&model::QueryType, &usize)> = stats.get_query_type_counts().iter().collect();
            query_types.sort_by_key(|(key , _)| key.to_string());
            for (query, size) in query_types {
                println!("{:<5} {:>10}", query, size);
            }
            println!("\nResponse codes");
            println!("----------------");
            let mut response_codes: Vec<(&model::ResponseCode, &usize)> = stats.get_response_code_counts().iter().collect();
            response_codes.sort_by_key(|(key, _)| key.to_string());
            for (query, size) in response_codes {
                println!("{:<10} {:>10}", query, size);
            }
            println!("\nDomain statistics");
            println!("-------------------");
            let mut domain_stats: Vec<(&String, &usize)> = stats.get_domain_counts().iter().collect();
            domain_stats.sort_by(|a, b| {
                b.1.cmp(a.1).then_with(|| a.0.cmp(b.0))
            });
            println!("Unique domains: {}\n", stats.get_unique_domains());
            for (domain, size) in domain_stats {
                println!("{:<10} {:>10}", domain, size);
            }
            println!("\nClient statistics");
            println!("-------------------");
            let mut client_stats: Vec<(&IpAddr, &usize)> = stats.get_client_counts().iter().collect();
            client_stats.sort_by(|a, b| {
                b.1.cmp(a.1).then_with(|| a.0.cmp(b.0))
            });
            println!("Unique clients: {}\n", stats.get_unique_clients());
            for (client, size) in client_stats {
                println!("{:<10} {:>10}", client, size);
            }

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
