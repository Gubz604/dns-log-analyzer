use std::{collections::HashMap, net::IpAddr};

use crate::model::{DnsRecord, QueryType, ResponseCode};

pub(crate) struct QueryStats {
    total_queries: usize,
    query_type_counts: HashMap<QueryType, usize>,
    response_code_counts: HashMap<ResponseCode, usize>,
    domain_counts: HashMap<String, usize>,
    client_counts: HashMap<IpAddr, usize>,
}

impl QueryStats {
    fn new() -> Self {
        Self {
            total_queries: 0,
            query_type_counts: HashMap::new(),
            response_code_counts: HashMap::new(),
            domain_counts: HashMap::new(),
            client_counts: HashMap::new(),
        }
    }

    pub(crate) fn get_total_queries(&self) -> usize {
        self.total_queries
    }

    pub(crate) fn get_query_type_counts(&self) -> &HashMap<QueryType, usize> {
        &self.query_type_counts
    }

    pub(crate) fn get_response_code_counts(&self) -> &HashMap<ResponseCode, usize> {
        &self.response_code_counts
    }

    pub(crate) fn get_noerror_count(&self) -> usize {
        self.response_code_counts.get(&ResponseCode::NoError).copied().unwrap_or(0)
    }

    pub(crate) fn get_nxdomain_count(&self) -> usize {
        self.response_code_counts.get(&ResponseCode::NxDomain).copied().unwrap_or(0)
    }

    pub(crate) fn get_noerror_rate(&self) -> f64 {
        self.get_response_rate(self.get_noerror_count())
    }

    pub(crate) fn get_nxdomain_rate(&self) -> f64 {
        self.get_response_rate(self.get_nxdomain_count())
    }

    pub(crate) fn get_domain_counts(&self) -> &HashMap<String, usize> {
        &self.domain_counts
    }

    pub(crate) fn get_client_counts(&self) -> &HashMap<IpAddr, usize> {
        &self.client_counts
    }

    pub(crate) fn get_unique_domains(&self) -> usize {
        self.domain_counts.len()
    }

    pub(crate) fn get_unique_clients(&self) -> usize {
        self.client_counts.len()
    }

    fn get_response_rate(&self, count: usize) -> f64 {
        if self.total_queries == 0 {
            return 0.0;
        }

        count as f64 / self.total_queries as f64 * 100.0
    }
}

pub(crate) fn analyze_queries(records: &[DnsRecord]) -> QueryStats {
    let mut query_stats = QueryStats::new();

    for record in records {
        *query_stats.query_type_counts.entry(record.get_query_type().clone()).or_insert(0) += 1;
        *query_stats.response_code_counts.entry(record.get_response_code().clone()).or_insert(0) += 1;
        *query_stats.client_counts.entry(record.get_client_ip()).or_insert(0) += 1;
        *query_stats.domain_counts.entry(record.get_domain().to_string()).or_insert(0) += 1;
    }

    query_stats.total_queries = records.len();
    query_stats
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, net::IpAddr, str::FromStr};

use super::*;

    const TOLERANCE: f64 = 1e-9;


    fn create_record(query_type: QueryType, response_code: ResponseCode) -> DnsRecord {
        DnsRecord::new(
            String::from("2026-12-21T10:00:01Z"), 
            IpAddr::from_str("192.0.2.10").unwrap(), 
            String::from("example.net"), 
            query_type, 
            response_code
        )
    }

    fn create_record_with_ip_and_domain(client_ip: IpAddr, domain: String, query_type: QueryType, response_code: ResponseCode) -> DnsRecord {
        DnsRecord::new(
            String::from("2026-12-21T10:00:01Z"), 
            client_ip, 
            domain, 
            query_type, 
            response_code
        )
    }

    #[test]
    fn empty_input() {
        let dns_records: Vec<DnsRecord> = Vec::new();

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 0);
        assert!(stats.get_query_type_counts().is_empty());
        assert!(stats.get_response_code_counts().is_empty());
        assert_eq!(stats.get_noerror_count(), 0);
        assert_eq!(stats.get_nxdomain_count(), 0);
        assert!((stats.get_noerror_rate() - 0.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 0.0).abs() < TOLERANCE);
    }

    #[test]
    fn single_query() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::NoError),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 1);
        assert_eq!(stats.get_query_type_counts().len(), 1);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&1));
        assert_eq!(stats.get_noerror_count(), 1);
        assert_eq!(stats.get_nxdomain_count(), 0);
        assert!((stats.get_noerror_rate() - 100.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 0.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), Some(&1));
        assert_eq!(stats.get_response_code_counts().len(), 1);
    }

    #[test]
    fn identical_query_types() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::NoError),
            create_record(QueryType::A, ResponseCode::NoError),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_query_type_counts().len(), 1);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&2));
        assert_eq!(stats.get_noerror_count(), 2);
        assert_eq!(stats.get_nxdomain_count(), 0);
        assert!((stats.get_noerror_rate() - 100.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 0.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), Some(&2));
        assert_eq!(stats.get_response_code_counts().len(), 1);
    }

    #[test]
    fn distinct_query_types() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::NoError),
            create_record(QueryType::AAAA, ResponseCode::NoError),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_query_type_counts().len(), 2);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&1));
        assert_eq!(stats.get_query_type_counts().get(&QueryType::AAAA), Some(&1));
        assert_eq!(stats.get_noerror_count(), 2);
        assert_eq!(stats.get_nxdomain_count(), 0);
        assert!((stats.get_noerror_rate() - 100.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 0.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), Some(&2));
        assert_eq!(stats.get_response_code_counts().len(), 1);
    }

    #[test]
    fn multiple_response_codes() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::NoError),
            create_record(QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_query_type_counts().len(), 2);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&1));
        assert_eq!(stats.get_query_type_counts().get(&QueryType::AAAA), Some(&1));
        assert_eq!(stats.get_noerror_count(), 1);
        assert_eq!(stats.get_nxdomain_count(), 1);
        assert!((stats.get_noerror_rate() - 50.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 50.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), Some(&1));
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NxDomain), Some(&1));
        assert_eq!(stats.get_response_code_counts().len(), 2);
    }

    #[test]
    fn unknown_query_type() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::Other(String::from("unknown")), ResponseCode::NoError),
            create_record(QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_query_type_counts().len(), 2);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::Other(String::from("unknown"))), Some(&1));
        assert_eq!(stats.get_query_type_counts().get(&QueryType::AAAA), Some(&1));
        assert_eq!(stats.get_noerror_count(), 1);
        assert_eq!(stats.get_nxdomain_count(), 1);
        assert!((stats.get_noerror_rate() - 50.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 50.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), Some(&1));
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NxDomain), Some(&1));
        assert_eq!(stats.get_response_code_counts().len(), 2);
    }

    #[test]
    fn unknown_response_code() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::Other(String::from("unknown"))),
            create_record(QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_query_type_counts().len(), 2);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&1));
        assert_eq!(stats.get_query_type_counts().get(&QueryType::AAAA), Some(&1));
        assert_eq!(stats.get_noerror_count(), 0);
        assert_eq!(stats.get_nxdomain_count(), 1);
        assert!((stats.get_noerror_rate() - 0.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 50.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::Other(String::from("unknown"))), Some(&1));
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NxDomain), Some(&1));
        assert_eq!(stats.get_response_code_counts().len(), 2);
    }

    #[test]
    fn fractional_percentage() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::NoError),
            create_record(QueryType::AAAA, ResponseCode::NxDomain),
            create_record(QueryType::A, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 3);
        assert_eq!(stats.get_query_type_counts().len(), 2);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&2));
        assert_eq!(stats.get_query_type_counts().get(&QueryType::AAAA), Some(&1));
        assert_eq!(stats.get_noerror_count(), 1);
        assert_eq!(stats.get_nxdomain_count(), 2);
        assert!((stats.get_noerror_rate() - 33.333333333).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 66.666666667).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), Some(&1));
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NxDomain), Some(&2));
        assert_eq!(stats.get_response_code_counts().len(), 2);
    }

    #[test]
    fn all_nx_domain_responses() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record(QueryType::A, ResponseCode::NxDomain),
            create_record(QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_query_type_counts().len(), 2);
        assert_eq!(stats.get_query_type_counts().get(&QueryType::A), Some(&1));
        assert_eq!(stats.get_query_type_counts().get(&QueryType::AAAA), Some(&1));
        assert_eq!(stats.get_noerror_count(), 0);
        assert_eq!(stats.get_nxdomain_count(), 2);
        assert!((stats.get_noerror_rate() - 0.0).abs() < TOLERANCE);
        assert!((stats.get_nxdomain_rate() - 100.0).abs() < TOLERANCE);
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NxDomain), Some(&2));
        assert_eq!(stats.get_response_code_counts().get(&ResponseCode::NoError), None);
        assert_eq!(stats.get_response_code_counts().len(), 1);
    }

    #[test]
    fn empty_domain_counts() {
        let dns_records: Vec<DnsRecord> = Vec::new();

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 0);
        assert!(stats.domain_counts.is_empty());
        assert_eq!(stats.get_unique_domains(), 0);
    }

    #[test]
    fn empty_client_counts() {
        let dns_records: Vec<DnsRecord> = Vec::new();

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 0);
        assert!(stats.client_counts.is_empty());
        assert_eq!(stats.get_unique_clients(), 0);
    }

    #[test]
    fn single_domain() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 1);
        assert_eq!(stats.get_domain_counts().get("example.net"), Some(&1));
        assert_eq!(stats.get_unique_domains(), 1);
    }

    #[test]
    fn repeated_domains() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.11").unwrap(), String::from("example.net"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_domain_counts().get("example.net"), Some(&2));
        assert_eq!(stats.get_unique_domains(), 1);
    }

    #[test]
    fn distinct_domains() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.11").unwrap(), String::from("example.com"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_domain_counts().get("example.net"), Some(&1));
        assert_eq!(stats.get_domain_counts().get("example.com"), Some(&1));
        assert_eq!(stats.get_unique_domains(), 2);
    }

    #[test]
    fn single_client() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 1);
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("192.0.2.10").unwrap()), Some(&1));
        assert_eq!(stats.get_unique_clients(), 1);
    }

    #[test]
    fn repeated_clients() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.com"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("192.0.2.10").unwrap()), Some(&2));
        assert_eq!(stats.get_unique_clients(), 1);
    }

    #[test]
    fn distinct_clients() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.12").unwrap(), String::from("example.com"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 2);
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("192.0.2.10").unwrap()), Some(&1));
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("192.0.2.12").unwrap()), Some(&1));
        assert_eq!(stats.get_unique_clients(), 2);
    }

    #[test]
    fn mixed_ip_versions() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.12").unwrap(), String::from("example.com"),QueryType::AAAA, ResponseCode::NxDomain),
            create_record_with_ip_and_domain(IpAddr::from_str("fdf8:f53b:82e4::53").unwrap(), String::from("example.org"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 3);
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("192.0.2.10").unwrap()), Some(&1));
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("192.0.2.12").unwrap()), Some(&1));
        assert_eq!(stats.get_client_counts().get(&IpAddr::from_str("fdf8:f53b:82e4::53").unwrap()), Some(&1));
        assert!(stats.get_client_counts().get_key_value(&IpAddr::from_str("192.0.2.10").unwrap()).unwrap().0.is_ipv4());
        assert!(stats.get_client_counts().get_key_value(&IpAddr::from_str("192.0.2.12").unwrap()).unwrap().0.is_ipv4());
        assert!(stats.get_client_counts().get_key_value(&IpAddr::from_str("fdf8:f53b:82e4::53").unwrap()).unwrap().0.is_ipv6());
        assert_eq!(stats.get_unique_clients(), 3);
        assert_eq!(stats.get_unique_domains(), 3);
    }

    #[test]
    fn domain_representation() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("Example.org"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.12").unwrap(), String::from("example.org."),QueryType::AAAA, ResponseCode::NxDomain),
            create_record_with_ip_and_domain(IpAddr::from_str("fdf8:f53b:82e4::53").unwrap(), String::from("example.org"),QueryType::AAAA, ResponseCode::NxDomain),
            create_record_with_ip_and_domain(IpAddr::from_str("fdf8:f53b:82e4::53").unwrap(), String::from("example.org"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_total_queries(), 4);
        assert_eq!(stats.get_domain_counts().get("example.org"), Some(&2));
        assert_eq!(stats.get_domain_counts().get("Example.org"), Some(&1));
        assert_eq!(stats.get_domain_counts().get("example.org."), Some(&1));
        assert_eq!(stats.get_unique_domains(), 3);
    }

    #[test]
    fn aggregation_invariants() {
        let dns_records: Vec<DnsRecord> = vec![
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.10").unwrap(), String::from("example.net"),QueryType::A, ResponseCode::NoError),
            create_record_with_ip_and_domain(IpAddr::from_str("192.0.2.12").unwrap(), String::from("example.com"),QueryType::AAAA, ResponseCode::NxDomain),
            create_record_with_ip_and_domain(IpAddr::from_str("fdf8:f53b:82e4::53").unwrap(), String::from("example.org"),QueryType::AAAA, ResponseCode::NxDomain),
        ];

        let stats = analyze_queries(&dns_records);

        assert_eq!(stats.get_query_type_counts().values().sum::<usize>(), stats.get_total_queries());
        assert_eq!(stats.get_response_code_counts().values().sum::<usize>(), stats.get_total_queries());
        assert_eq!(stats.get_client_counts().values().sum::<usize>(), stats.get_total_queries());
        assert_eq!(stats.get_domain_counts().values().sum::<usize>(), stats.get_total_queries());
        assert_eq!(stats.get_unique_clients(), 3);
        assert_eq!(stats.get_unique_domains(), 3);
    }
}