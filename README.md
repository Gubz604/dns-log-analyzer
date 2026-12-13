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
cargo run -- dns.log
```

The application currently validates the number of command-line arguments and displays the supplied file path.

File reading and DNS log analysis are not yet implemented.

## Project Status

In development.

Implemented functionality:

- Rust project initialization
- Command-line argument collection
- Argument count validation
- Basic error reporting and process exit codes

The next development milestone is DNS log file ingestion.