use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;
use std::time::Duration;
use tracing::{debug, info};

use crate::storage::Database;

const CRTSH_URL: &str = "https://crt.sh/";

#[derive(Debug, Deserialize)]
struct CrtShEntry {
    #[serde(default)]
    common_name: String,
    #[serde(default)]
    name_value: String,
}

pub struct CrtShClient {
    client: Client,
}

impl CrtShClient {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .user_agent("CzechPolitiNet/0.1 (OSINT research tool)")
            .build()
            .context("Failed to create HTTP client for crt.sh")?;

        Ok(Self { client })
    }

    /// Query crt.sh for certificate transparency entries matching `%.{base_domain}`
    /// and extract unique subdomains. Returns count of newly discovered domains.
    pub async fn discover_subdomains(&self, base_domain: &str, db: &Database) -> Result<usize> {
        info!("Querying crt.sh for *.{base_domain}");

        let query = format!("%.{base_domain}");
        let url = format!("{CRTSH_URL}?q={query}&output=json");

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("crt.sh request failed for {base_domain}"))?;

        if !response.status().is_success() {
            anyhow::bail!(
                "crt.sh returned HTTP {} for {base_domain}",
                response.status()
            );
        }

        let entries: Vec<CrtShEntry> = response
            .json()
            .await
            .with_context(|| format!("Failed to parse crt.sh JSON for {base_domain}"))?;

        debug!("crt.sh returned {} entries for {base_domain}", entries.len());

        // Extract unique domain names from both common_name and name_value fields
        let mut subdomains = HashSet::new();
        for entry in &entries {
            for name in entry
                .name_value
                .split('\n')
                .chain(std::iter::once(entry.common_name.as_str()))
            {
                let name = name.trim().to_lowercase();
                // Skip wildcards and empty strings
                if name.is_empty() || name.starts_with('*') {
                    continue;
                }
                // Must be a subdomain of the base domain
                if name == base_domain || name.ends_with(&format!(".{base_domain}")) {
                    subdomains.insert(name);
                }
            }
        }

        info!(
            "Found {} unique subdomains for {base_domain}",
            subdomains.len()
        );

        let mut new_count = 0;
        for subdomain in &subdomains {
            // insert_domain returns existing ID if already present
            db.insert_domain(subdomain, "crtsh").await?;
            new_count += 1;
        }

        Ok(new_count)
    }
}
