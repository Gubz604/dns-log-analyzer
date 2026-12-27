# DNS Log Analyzer

A command-line tool designed for efficient DNS log analysis. Built in Rust for ingesting raw DNS query logs, generating traffic statistics, and flagging potentially suspicious activity.

## Features

**Planned / In Progress:**
- **Log Ingestion:** Read and stream raw DNS query log files efficiently.
- **Parsing:** Extract structured query data (timestamps, client IPs, queried domains, record types, and response codes).
- **Statistics & Analysis:** Compute key metrics such as top queried domains, active clients, query volume over time, and record-type distributions.
- **Anomaly Detection:** Flag suspicious patterns (e.g., high query bursts, unusually long/high-entropy subdomains, or excessive `NXDOMAIN` responses).
- **Reporting:** Output concise summaries directly to the terminal (with structured formats like JSON/CSV planned later).

## Built With

- [Rust](https://www.rust-lang.org/)
- [Cargo](https://doc.rust-lang.org/cargo/)


## Getting Started

cargo run -- <INPUT_FILE>

### Prerequisites

- Rust and Cargo installed ([rustup.rs](https://rustup.rs/))

### Build & Run

Clone the repository and build the project using Cargo:

```bash
git clone https://github.com/Gubz604/dns-log-analyzer
cd dns-log-analyzer
cargo build --release
```

## Project Status

Just getting started.

## License

This project is licensed under the MIT License.
See the [LICENSE](LICENSE) file for details.