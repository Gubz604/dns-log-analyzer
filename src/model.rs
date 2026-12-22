use std::net::IpAddr;

#[derive(Debug, PartialEq, Eq, Hash)]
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

#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) enum ResponseCode {
    NoError,
    FormErr,
    ServFail,
    NxDomain,
    NotImp,
    Refused,
    Other(String),
}

#[derive(Debug)]
pub(crate) struct DnsRecord {
    timestamp: String,
    client_ip: IpAddr,
    domain: String,
    query_type: QueryType,
    response_code: ResponseCode,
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
}