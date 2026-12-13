# DNS Log Analyzer

A command-line application written in Rust for processing and analyzing DNS logs.

## Overview

The project explores network telemetry, DNS fundamentals, security analysis, and systems programming through the development of a lightweight DNS log analyzer.

## Planned Features

- DNS log file ingestion and parsing
- Log entry validation
- Domain and client activity statistics
- DNS query type and response code analysis
- Identification of unusual DNS activity
- Human-readable and JSON reports

## Technologies

- Rust
- Cargo
- Git

## Getting Started

### Prerequisites

- Rust toolchain
- Cargo

### Build

```bash
cargo build
```

### Run

Supply a DNS log file path as a positional command-line argument.

```bash
cargo run -- samples/dns.log
```

The application reads the supplied file sequentially using buffered I/O, displays its contents, and reports the total number of successfully read lines.

A synthetic DNS log dataset is provided in `samples/dns.log`.

The expected input format is:

```text
timestamp client_ip domain query_type response_code
```

Example:

```text
2026-12-12T10:00:01Z 192.168.1.10 example.com A NOERROR
```

Structured parsing, validation, and DNS activity analysis are not yet implemented.

## Project Status

In development.

Implemented functionality:

- Rust project initialization
- Command-line argument collection
- Argument count validation
- Basic error reporting and process exit codes

The next development milestone is DNS log file ingestion.