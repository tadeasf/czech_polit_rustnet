#![allow(dead_code)]

//! Table and column name constants for the CzechPolitiNet database schema.
//! Used to avoid magic strings in queries that can't use sqlx macros.

pub const TABLE_DOMAINS: &str = "domains";
pub const TABLE_IP_ADDRESSES: &str = "ip_addresses";
pub const TABLE_DNS_RECORDS: &str = "dns_records";
pub const TABLE_DOMAIN_IPS: &str = "domain_ips";
pub const TABLE_ANALYTICS_IDS: &str = "analytics_ids";
pub const TABLE_HTTP_HEADERS: &str = "http_headers";
pub const TABLE_TECHNOLOGIES: &str = "technologies";
pub const TABLE_COMPANIES: &str = "companies";
pub const TABLE_PERSONS: &str = "persons";
pub const TABLE_POLITICAL_PARTIES: &str = "political_parties";
pub const TABLE_RELATIONSHIPS: &str = "relationships";
pub const TABLE_CONTRACTS: &str = "contracts";
pub const TABLE_DONATIONS: &str = "donations";
