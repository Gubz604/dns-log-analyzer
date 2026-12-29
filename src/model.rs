use std::{net::IpAddr, str::FromStr, convert::Infallible, fmt::Display};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub(crate) enum QueryType {
    A,
    AAAA,
    CNAME,
    MX,
    TXT,
    NS,
    PTR,
    SOA,
    SRV,
    HTTPS,
    Other(String),
}

impl FromStr for QueryType {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let query = match s.to_ascii_uppercase().as_str() {
            "A" => QueryType::A,
            "AAAA" => QueryType::AAAA,
            "CNAME" => QueryType::CNAME,
            "MX" => QueryType::MX,
            "TXT" => QueryType::TXT,
            "NS" => QueryType::NS,
            "PTR" => QueryType::PTR,
            "SOA" => QueryType::SOA,
            "SRV" => QueryType::SRV,
            "HTTPS" => QueryType::HTTPS,
            _ => QueryType::Other(s.to_string())
        };
        Ok(query)
    }
}

impl Display for QueryType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueryType::A => write!(f, "A"),
            QueryType::AAAA => write!(f, "AAAA"),
            QueryType::CNAME => write!(f, "CNAME"),
            QueryType::MX => write!(f, "MX"),
            QueryType::TXT => write!(f, "TXT"),
            QueryType::NS => write!(f, "NS"),
            QueryType::PTR => write!(f, "PTR"),
            QueryType::SOA => write!(f, "SOA"),
            QueryType::SRV => write!(f, "SRV"),
            QueryType::HTTPS => write!(f, "HTTPS"),
            QueryType::Other(value) => write!(f, "{value}"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub(crate) enum ResponseCode {
    NoError,
    FormErr,
    ServFail,
    NxDomain,
    NotImp,
    Refused,
    Other(String),
}

impl FromStr for ResponseCode {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let response = match s.to_ascii_uppercase().as_str() {
            "NOERROR" => ResponseCode::NoError,
            "FORMERR" => ResponseCode::FormErr,
            "SERVFAIL" => ResponseCode::ServFail,
            "NXDOMAIN" => ResponseCode::NxDomain,
            "NOTIMP" => ResponseCode::NotImp,
            "REFUSED" => ResponseCode::Refused,
            _ => ResponseCode::Other(s.to_string())
        };
        Ok(response)    
    }
}

impl Display for ResponseCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResponseCode::NoError => write!(f, "NOERROR"),
            ResponseCode::FormErr => write!(f, "FORMERR"),
            ResponseCode::ServFail => write!(f, "SERVFAIL"),
            ResponseCode::NxDomain => write!(f, "NXDOMAIN"),
            ResponseCode::NotImp => write!(f, "NOTIMP"),
            ResponseCode::Refused => write!(f, "REFUSED"),
            ResponseCode::Other(value) => write!(f, "{value}"),
            
        }
    }
}

#[derive(Debug)]
pub(crate) struct DnsRecord {
    timestamp: String,
    client_ip: IpAddr,
    domain: String,
    query_type: QueryType,
    response_code: ResponseCode,
}

impl DnsRecord {
    pub(crate) fn new(
        timestamp: String,
        client_ip: IpAddr,
        domain: String,
        query_type: QueryType,
        response_code: ResponseCode,
    ) -> Self {
        Self {
            timestamp,
            client_ip,
            domain,
            query_type,
            response_code,
        }
    }

    pub(crate) fn get_timestamp(&self) -> &str {
        &self.timestamp
    }

    pub(crate) fn get_client_ip(&self) -> IpAddr {
        self.client_ip
    }

    pub(crate) fn get_domain(&self) -> &str {
        &self.domain
    }

    pub(crate) fn get_query_type(&self) -> &QueryType {
        &self.query_type
    }

    pub(crate) fn get_response_code(&self) -> &ResponseCode {
        &self.response_code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

use core::panic;
use std::assert_eq;
use std::assert_ne;
use std::net::Ipv4Addr;
    use std::net::Ipv6Addr;

    #[test]
    fn record_stores_valid_ipv4_address() {
        let record = DnsRecord {
            timestamp: String::from("2026-12-21T10:00:01Z"),
            client_ip: IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
            domain: String::from("example.com"),
            query_type: QueryType::A,
            response_code: ResponseCode::NoError,
        };

        assert!(record.client_ip.is_ipv4());
    }

    #[test]
    fn record_stores_valid_ipv6_address() {
        let record = DnsRecord {
            timestamp: String::from("2026-12-21T10:00:01Z"),
            client_ip: IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0xc00a, 0x2ff)),
            domain: String::from("example.com"),
            query_type: QueryType::AAAA,
            response_code: ResponseCode::NoError,
        };

        assert!(record.client_ip.is_ipv6());
    }

    #[test]
    fn identical_query_variants_compare_equal() {
        assert_eq!(QueryType::A, QueryType::A);
    }

    #[test]
    fn different_query_variants_compare_unequal() {
        assert_ne!(QueryType::A, QueryType::AAAA);
    }

    #[test]
    fn original_query_type_is_preserved() {
        let query_type = QueryType::Other(String::from("unknown"));

        match query_type {
            QueryType::Other(val) => {
                assert_eq!(val, "unknown");
            },
            _ => {
                panic!("Error, QueryType Other not chosen")
            }
        }
    }

    #[test]
    fn original_response_code_is_preserved() {
        let response_code = ResponseCode::Other(String::from("unknown"));

        match response_code {
            ResponseCode::Other(val) => {
                assert_eq!(val, "unknown");
            },
            _ => {
                panic!("Error, ResponseCode Other not chosen")
            }
        }
    }

    #[test]
    fn parse_unknown_query_type() {
        let query = QueryType::from_str("unknown").unwrap();
        assert_eq!(query, QueryType::Other(String::from("unknown")))
    }

    #[test]
    fn parse_unknown_response_type() {
        let response = ResponseCode::from_str("unknown").unwrap();
        assert_eq!(response, ResponseCode::Other(String::from("unknown")))
    }

    #[test]
    fn lower_case_query_converts() {
        let query = QueryType::from_str("aaaa").unwrap();
        assert_eq!(query, QueryType::AAAA)
    }

    #[test]
    fn known_response_code_converts() {
        let response = ResponseCode::from_str("noERRor").unwrap();
        assert_eq!(response, ResponseCode::NoError)
    }

    #[test]
    fn unknown_response_code_preserves() {
        let response = ResponseCode::from_str("unknown").unwrap();
        assert_eq!(response, ResponseCode::Other("unknown".to_string()))
    }
}