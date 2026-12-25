use std::str::FromStr;
use std::net::IpAddr;
use std::fmt;

use crate::model::{DnsRecord, QueryType, ResponseCode};


pub(crate) fn parse_line(input: &str) -> Result<DnsRecord, ParseError> {
    let tokens: Vec<&str> = input.split_whitespace().collect();

    if tokens.is_empty() {
        return Err(ParseError::EmptyLine);
    }

    if tokens.len() != 5 {
        return Err(ParseError::InvalidFieldCount(tokens.len()));
    }

    let client_ip = IpAddr::from_str(tokens[1])?; 

    Ok(DnsRecord::new(
        tokens[0].to_owned(),
        client_ip,
        tokens[2].to_owned(),
        QueryType::from_str(tokens[3]).unwrap(),
        ResponseCode::from_str(tokens[4]).unwrap(),
    ))
}

#[derive(Debug, PartialEq)]
pub(crate) enum ParseError {
    EmptyLine,
    InvalidFieldCount(usize),
    InvalidIpAddress(std::net::AddrParseError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLine => write!(f, "empty DNS log line"),
            Self::InvalidFieldCount(fields) => write!(f, "Expected 5 fields, found {fields}"),
            Self::InvalidIpAddress(err) => write!(f, "IP Address cannot be parsed: {err}"),
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidIpAddress(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::net::AddrParseError> for ParseError {
    fn from(value: std::net::AddrParseError) -> Self {
        Self::InvalidIpAddress(value)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn valid_ipv4_record() {
        let line = "2026-12-21T10:00:01Z 192.0.2.10 example.com A NOERROR";
        let parsed_line = parse_line(line).unwrap();
        let ip_address = IpAddr::from_str("192.0.2.10").unwrap();

        assert_eq!(parsed_line.get_timestamp(), "2026-12-21T10:00:01Z");
        assert!(parsed_line.get_client_ip().is_ipv4());
        assert_eq!(parsed_line.get_client_ip(), ip_address);
        assert_eq!(parsed_line.get_domain(), "example.com");
        assert_eq!(*parsed_line.get_query_type(), QueryType::A);
        assert_eq!(*parsed_line.get_response_code(), ResponseCode::NoError);
    }

    #[test]
    fn valid_ipv6_record() {
        let line = "2026-12-21T10:00:01Z 2001:db8::10 example.com AAAA NOERROR";
        let parsed_line = parse_line(line).unwrap();
        let ip_address = IpAddr::from_str("2001:db8::10").unwrap();

        assert_eq!(parsed_line.get_timestamp(), "2026-12-21T10:00:01Z");
        assert!(parsed_line.get_client_ip().is_ipv6());
        assert_eq!(parsed_line.get_client_ip(), ip_address);
        assert_eq!(parsed_line.get_domain(), "example.com");
        assert_eq!(*parsed_line.get_query_type(), QueryType::AAAA);
        assert_eq!(*parsed_line.get_response_code(), ResponseCode::NoError);
    }

    #[test]
    fn multiple_spaces_parses_successfully() {
        let line = "2026-12-21T10:00:01Z    2001:db8::10    example.com AAAA         NOERROR";

        assert!(parse_line(line).is_ok())
    }

    #[test]
    fn tab_separated_fields_parses_successfully() {
        let line = "2026-12-21T10:00:01Z\t2001:db8::10\t\texample.com\tAAAA\tNOERROR";

        assert!(parse_line(line).is_ok())
    }

    #[test]
    fn leading_and_trailing_whitespace_parses_successfully() {
        let line = "   2026-12-21T10:00:01Z 2001:db8::10 example.com AAAA NOERROR    ";

        assert!(parse_line(line).is_ok())
    }

    #[test]
    fn parsing_empty_line() {
        let line = String::new();
        
        assert!(matches!(parse_line(&line).unwrap_err(), ParseError::EmptyLine))
    }

    #[test]
    fn parsing_whitespace_only_line() {
        let line = " ";
        
        assert!(matches!(parse_line(line).unwrap_err(), ParseError::EmptyLine))
    }

    #[test]
    fn parsing_missing_field() {
        let line = "2026-12-21T10:00:01Z 2001:db8::10 AAAA NOERROR";
        
        assert!(matches!(parse_line(line).unwrap_err(), ParseError::InvalidFieldCount(4)))
    }

    #[test]
    fn parsing_extra_field() {
        let line = "2026-12-21T10:00:01Z 2001:db8::10 example.com AAAA NOERROR Extra";
        
        assert!(matches!(parse_line(line).unwrap_err(), ParseError::InvalidFieldCount(6)))
    }

    #[test]
    fn parsing_invalid_ip() {
        let line = "2026-12-21T10:00:01Z invalid-IP example.com AAAA NOERROR";
        
        assert!(matches!(parse_line(line).unwrap_err(), ParseError::InvalidIpAddress(_)))
    }

    #[test]
    fn parses_domain_containing_underscores() {
        let line = "2026-12-21T10:00:01Z 2001:db8::10 __example.com AAAA NOERROR";

        assert!(parse_line(line).is_ok())
    }

    #[test]
    fn parses_unknown_query_type() {
        let line = "2026-12-21T10:00:01Z 2001:db8::10 __example.com unknown NOERROR";
        let parsed_line = parse_line(line).unwrap();

        assert_eq!(*parsed_line.get_query_type(), QueryType::Other(String::from("unknown")))
    }

    #[test]
    fn parses_unknown_response_code() {
        let line = "2026-12-21T10:00:01Z 2001:db8::10 __example.com AAAA unknown";
        let parsed_line = parse_line(line).unwrap();

        assert_eq!(*parsed_line.get_response_code(), ResponseCode::Other(String::from("unknown")))
    }
}