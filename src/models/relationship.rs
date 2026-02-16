use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityType {
    Domain,
    Ip,
    Company,
    Person,
    Party,
}

impl fmt::Display for EntityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain => write!(f, "domain"),
            Self::Ip => write!(f, "ip"),
            Self::Company => write!(f, "company"),
            Self::Person => write!(f, "person"),
            Self::Party => write!(f, "party"),
        }
    }
}

impl EntityType {
    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "domain" => Some(Self::Domain),
            "ip" => Some(Self::Ip),
            "company" => Some(Self::Company),
            "person" => Some(Self::Person),
            "party" => Some(Self::Party),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationshipType {
    Hosts,
    Owns,
    Registered,
    SharesAnalytics,
    SharesIp,
    Contracted,
    Donated,
}

impl fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hosts => write!(f, "hosts"),
            Self::Owns => write!(f, "owns"),
            Self::Registered => write!(f, "registered"),
            Self::SharesAnalytics => write!(f, "shares_analytics"),
            Self::SharesIp => write!(f, "shares_ip"),
            Self::Contracted => write!(f, "contracted"),
            Self::Donated => write!(f, "donated"),
        }
    }
}

impl RelationshipType {
    #[allow(dead_code)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "hosts" => Some(Self::Hosts),
            "owns" => Some(Self::Owns),
            "registered" => Some(Self::Registered),
            "shares_analytics" => Some(Self::SharesAnalytics),
            "shares_ip" => Some(Self::SharesIp),
            "contracted" => Some(Self::Contracted),
            "donated" => Some(Self::Donated),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: i64,
    pub source_type: String,
    pub source_id: i64,
    pub target_type: String,
    pub target_id: i64,
    pub relationship_type: String,
    pub metadata: Option<String>,
    pub discovered_at: NaiveDateTime,
}
