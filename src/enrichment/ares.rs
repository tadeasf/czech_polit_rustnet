use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;
use tracing::{debug, info};

use crate::storage::Database;

const ARES_BASE_URL: &str = "https://ares.gov.cz/ekonomicke-subjekty-v-be/rest/ekonomicke-subjekty";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct AresResponse {
    ico: Option<String>,
    obchodni_jmeno: Option<String>,
    pravni_forma: Option<String>,
    sidlo: Option<AresSidlo>,
    datum_vzniku: Option<String>,
    datum_zaniku: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AresSidlo {
    text_adresy: Option<String>,
}

pub struct AresClient {
    client: Client,
}

impl AresClient {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("CzechPolitiNet/0.1 (OSINT research tool)")
            .build()?;
        Ok(Self { client })
    }

    pub async fn lookup_ico(&self, ico: &str, db: &Database) -> Result<i64> {
        info!("Looking up ICO {ico} in ARES");

        let url = format!("{ARES_BASE_URL}/{ico}");
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("ARES request failed for ICO {ico}"))?;

        if !response.status().is_success() {
            anyhow::bail!("ARES returned HTTP {} for ICO {ico}", response.status());
        }

        let raw_json = response
            .text()
            .await
            .with_context(|| format!("Failed to read ARES response for ICO {ico}"))?;

        let data: AresResponse = serde_json::from_str(&raw_json)
            .with_context(|| format!("Failed to parse ARES JSON for ICO {ico}"))?;

        let name = data.obchodni_jmeno.as_deref().unwrap_or("Unknown");
        let legal_form = data.pravni_forma.as_deref();
        let address = data.sidlo.as_ref().and_then(|s| s.text_adresy.as_deref());
        let date_created = data.datum_vzniku.as_deref();

        debug!("ARES: {ico} -> {name}");

        let company_id = db
            .insert_company(ico, name, legal_form, address, date_created, "ares", Some(&raw_json))
            .await?;

        println!("  [ARES] {ico}: {name}");
        if let Some(addr) = address {
            println!("         Address: {addr}");
        }
        if let Some(form) = legal_form {
            println!("         Legal form: {form}");
        }

        Ok(company_id)
    }
}
