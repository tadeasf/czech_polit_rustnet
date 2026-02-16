use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    pub id: i64,
    pub name: String,
    pub is_seed: bool,
    pub discovered_via: Option<String>,
    pub first_seen: NaiveDateTime,
    pub last_checked: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpAddress {
    pub id: i64,
    pub address: String,
    pub version: i32,
    pub asn: Option<String>,
    pub as_org: Option<String>,
    pub first_seen: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    pub id: i64,
    pub domain_id: i64,
    pub record_type: String,
    pub value: String,
    pub ttl: Option<i32>,
    pub recorded_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainIp {
    pub domain_id: i64,
    pub ip_id: i64,
    pub first_seen: NaiveDateTime,
    pub last_seen: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticsId {
    pub id: i64,
    pub domain_id: i64,
    pub id_type: String,
    pub id_value: String,
    pub first_seen: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpHeader {
    pub id: i64,
    pub domain_id: i64,
    pub header_name: String,
    pub header_value: String,
    pub recorded_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Technology {
    pub id: i64,
    pub domain_id: i64,
    pub category: String,
    pub name: String,
    pub version: Option<String>,
    pub detected_at: NaiveDateTime,
}
