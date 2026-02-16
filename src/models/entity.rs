use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Company {
    pub id: i64,
    pub ico: Option<String>,
    pub name: String,
    pub legal_form: Option<String>,
    pub address: Option<String>,
    pub date_created: Option<String>,
    pub date_dissolved: Option<String>,
    pub source: Option<String>,
    pub raw_json: Option<String>,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: i64,
    pub name: String,
    pub role: Option<String>,
    pub company_id: Option<i64>,
    pub source: Option<String>,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoliticalParty {
    pub id: i64,
    pub name: String,
    pub abbreviation: Option<String>,
    pub ico: Option<String>,
    pub website: Option<String>,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub id: i64,
    pub hlidac_id: Option<String>,
    pub subject: Option<String>,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub date_signed: Option<String>,
    pub party_ico: Option<String>,
    pub supplier_ico: Option<String>,
    pub raw_json: Option<String>,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Donation {
    pub id: i64,
    pub donor_name: String,
    pub donor_ico: Option<String>,
    pub party_id: Option<i64>,
    pub amount: f64,
    pub currency: Option<String>,
    pub year: Option<i32>,
    pub source: Option<String>,
    pub updated_at: NaiveDateTime,
}
