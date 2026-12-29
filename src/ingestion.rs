use std::io::{BufRead, BufReader};
use std::fs::File;
use std::path::Path;

use crate::{model::DnsRecord, parser::{ParseError, parse_line}};

#[derive(Debug)]
pub(crate) struct IngestionResult {
    records: Vec<DnsRecord>,
    errors: Vec<LineError>,
}

impl IngestionResult {
    fn new() -> Self {
        Self {
            records: Vec::new(),
            errors: Vec::new(),
        }
    }
    
    pub(crate) fn total_lines(&self) -> usize {
        self.get_records_total() + self.get_errors_total()
    }

    pub(crate) fn get_records_total(&self) -> usize {
        self.records.len()
    }

    pub(crate) fn get_errors_total(&self) -> usize {
        self.errors.len()
    }

    pub(crate) fn get_records(&self) -> &[DnsRecord] {
        &self.records
    }

    pub(crate) fn get_errors(&self) -> &[LineError] {
        &self.errors
    }
}

#[derive(Debug)]
pub(crate) struct LineError {
    line_number: usize,
    error: ParseError,
}

impl LineError {
    pub(crate) fn get_line_number(&self) -> usize {
        self.line_number
    }

    pub(crate) fn get_error(&self) -> &ParseError {
        &self.error
    }
}

pub(crate) fn ingest_reader<R: BufRead>(reader: R) -> Result<IngestionResult, std::io::Error> {
    let lines = reader.lines().enumerate();
    let mut ingestion = IngestionResult::new();

    for (index, line) in lines {
        let line_number = index + 1;
        let line = line?;

        match parse_line(&line) {
            Ok(record) => {
                ingestion.records.push(record);
            },
            Err(error) => {
                let line_error = LineError {
                    line_number,
                    error,
                };

                ingestion.errors.push(line_error);
            }
        }
    }

    Ok(ingestion)
}

pub(crate) fn ingest_file(path: impl AsRef<Path>) -> Result<IngestionResult, std::io::Error> {
    let file = File::open(path)?;

    let reader = BufReader::new(file);
    ingest_reader(reader)
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, println};
    use std::io::{Cursor, ErrorKind};

    use super::*;

    #[test]
    fn all_valid_records() {
        let sample = "
            2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR
            2026-12-21T10:00:02Z 192.0.2.11 example.org AAAA NOERROR
            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN
            2026-12-21T10:00:04Z 192.0.2.12 example.net MX NOERROR
            2026-12-21T10:00:05Z 192.0.2.10 example.com A NOERROR
        ".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 5);
        assert_eq!(ingest.get_errors_total(), 0);
        assert_eq!(ingest.total_lines(), 5);
    }

    #[test]
    fn mixed_valid_and_malformed_records() {
        let sample = "
            2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR
            \t\t
            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN
            2026-12-21T10:00:04Z 192.0.2.12 example.net MX NOERROR Extra
            2026-12-21T10:00:05Z 192.0.2.10 example.com A NOERROR
        ".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 3);
        assert_eq!(ingest.get_errors_total(), 2);
        assert_eq!(ingest.total_lines(), 5);

        assert_eq!(ingest.records[0].get_timestamp(), "2026-12-21T10:00:01Z");
        assert_eq!(ingest.records[1].get_timestamp(), "2026-12-21T10:00:03Z");
        assert_eq!(ingest.records[2].get_timestamp(), "2026-12-21T10:00:05Z");

        assert_eq!(ingest.errors[0].error, ParseError::EmptyLine);
        assert_eq!(ingest.errors[0].line_number, 2);
        assert_eq!(ingest.errors[1].error, ParseError::InvalidFieldCount(6));
        assert_eq!(ingest.errors[1].line_number, 4);
    }

    #[test]
    fn all_malformed_records() {
        let sample = "
            2026-12-21T10:00:01Z not-a-valid-ip example.com A NOERROR
            \t\t
            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN Extra
            
            2026-12-21T10:00:05Z 192.0.2.10 example.com A
        ".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 0);
        assert_eq!(ingest.get_errors_total(), 5);
        assert_eq!(ingest.total_lines(), 5);
    }

    #[test]
    fn empty_input() {
        let sample = "";

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 0);
        assert_eq!(ingest.get_errors_total(), 0);
        assert_eq!(ingest.total_lines(), 0);
    }

    #[test]
    fn single_valid_record() {
        let sample = "
            2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR
        ".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 1);
        assert_eq!(ingest.get_errors_total(), 0);
        assert_eq!(ingest.total_lines(), 1);
    }

    #[test]
    fn blank_lines_between_valid_records() {
        let sample = "
            2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR

            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN

            2026-12-21T10:00:05Z 192.0.2.10 example.com A NOERROR
        ".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 3);
        assert_eq!(ingest.get_errors_total(), 2);
        assert_eq!(ingest.total_lines(), 5);
    }

    #[test]
    fn no_final_newline() {
        let sample = "
            2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR
            2026-12-21T10:00:02Z 192.0.2.11 example.org AAAA NOERROR
            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN
            2026-12-21T10:00:04Z 192.0.2.12 example.net MX NOERROR
            2026-12-21T10:00:05Z 192.0.2.10 example.com A NOERROR".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 5);
        assert_eq!(ingest.get_errors_total(), 0);
        assert_eq!(ingest.total_lines(), 5);
    }

    #[test]
    fn windows_crlf_line_ending() {
        let sample = "2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR\r\n\
            2026-12-21T10:00:02Z 192.0.2.11 example.org AAAA NOERROR\r\n\
            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN\r\n\
            2026-12-21T10:00:04Z 192.0.2.12 example.net MX NOERROR\r\n\
            2026-12-21T10:00:05Z 192.0.2.10 example.com A NOERROR\r\n";

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.get_records_total(), 5);
        assert_eq!(ingest.get_errors_total(), 0);
        assert_eq!(ingest.total_lines(), 5);
    }

    #[test]
    fn record_ordering() {
        let sample = "
            2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR
            2026-12-21T10:00:02Z 192.0.2.11 example.org AAAA NOERROR
            2026-12-21T10:00:03Z 192.0.2.10 missing.example A NXDOMAIN
            2026-12-21T10:00:04Z 192.0.2.12 example.net MX NOERROR
            2026-12-21T10:00:05Z 192.0.2.10 example.com A NOERROR
        ".trim();

        let cursor = Cursor::new(sample.as_bytes());
        let ingest = ingest_reader(cursor).unwrap();

        assert_eq!(ingest.records[0].get_timestamp(), "2026-12-21T10:00:01Z");
        assert_eq!(ingest.records[1].get_timestamp(), "2026-12-21T10:00:02Z");
        assert_eq!(ingest.records[2].get_timestamp(), "2026-12-21T10:00:03Z");
        assert_eq!(ingest.records[3].get_timestamp(), "2026-12-21T10:00:04Z");
        assert_eq!(ingest.records[4].get_timestamp(), "2026-12-21T10:00:05Z");
    }

    #[test]
    fn existing_sample_file() {
        let ingest = ingest_file("samples/dns.log").unwrap();

        assert_eq!(ingest.get_records_total(), 5);
        assert_eq!(ingest.get_errors_total(), 0);
        assert_eq!(ingest.total_lines(), 5);
    }

    #[test]
    fn nonexistant_file() {
        let ingest = ingest_file("path-does-not-exist-dns.log").unwrap_err();
        assert_eq!(ingest.kind(), ErrorKind::NotFound);
    }
}