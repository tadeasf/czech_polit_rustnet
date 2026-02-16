use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, info};

use crate::storage::Database;

const HLIDAC_BASE_URL: &str = "https://api.hlidacstatu.cz/api/v2";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HlidacSearchResult {
    results: Option<Vec<HlidacContract>>,
    total: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct HlidacContract {
    id: Option<String>,
    predmet: Option<String>,
    #[serde(alias = "hodnotaBezDph")]
    hodnota_bez_dph: Option<f64>,
    #[serde(alias = "hodnotaSdph")]
    hodnota_s_dph: Option<f64>,
    datum_uzavreni: Option<String>,
    platce: Option<HlidacSubject>,
    prijemce: Option<Vec<HlidacSubject>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct HlidacSubject {
    ico: Option<String>,
    nazev: Option<String>,
}

pub struct HlidacClient {
    client: Client,
    api_token: String,
}

impl HlidacClient {
    pub fn new(api_token: &str) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("CzechPolitiNet/0.1 (OSINT research tool)")
            .build()?;
        Ok(Self {
            client,
            api_token: api_token.to_string(),
        })
    }

    pub async fn lookup_contracts(&self, ico: &str, db: &Database) -> Result<usize> {
        info!("Looking up contracts for ICO {ico} via Hlidac statu");

        let query = format!("ico:{ico}");
        let url = format!("{HLIDAC_BASE_URL}/smlouvy/hledat?dotaz={query}&razeni=0&strana=1");

        let response = self
            .client
            .get(&url)
            .header("Authorization", format!("Token {}", self.api_token))
            .send()
            .await
            .with_context(|| format!("Hlidac statu request failed for ICO {ico}"))?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Hlidac statu returned HTTP {} for ICO {ico}",
                response.status()
            );
        }

        let raw = response.text().await?;
        let result: HlidacSearchResult = serde_json::from_str(&raw)
            .with_context(|| format!("Failed to parse Hlidac statu response for ICO {ico}"))?;

        let total = result.total.unwrap_or(0);
        debug!("Hlidac statu: {total} contracts found for ICO {ico}");

        let contracts = result.results.unwrap_or_default();
        let mut count = 0;

        for contract in &contracts {
            let hlidac_id = match &contract.id {
                Some(id) => id.as_str(),
                None => continue,
            };

            let amount = contract.hodnota_s_dph.or(contract.hodnota_bez_dph);
            let party_ico = contract.platce.as_ref().and_then(|p| p.ico.as_deref());
            let supplier_ico = contract
                .prijemce
                .as_ref()
                .and_then(|p| p.first())
                .and_then(|p| p.ico.as_deref());

            let raw_json = serde_json::to_string(contract).ok();

            db.insert_contract(
                hlidac_id,
                contract.predmet.as_deref(),
                amount,
                Some("CZK"),
                contract.datum_uzavreni.as_deref(),
                party_ico,
                supplier_ico,
                raw_json.as_deref(),
            )
            .await?;

            count += 1;
        }

        println!(
            "  [Hlidac] ICO {ico}: {count} contract(s) stored (total available: {total})"
        );
        Ok(count)
    }
}
