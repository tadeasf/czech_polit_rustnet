use anyhow::Result;
use reqwest::Client;
use std::time::Duration;
use tracing::{debug, info};

use crate::storage::Database;

const INTERESTING_HEADERS: &[&str] = &[
    "server",
    "x-powered-by",
    "x-generator",
    "x-aspnet-version",
    "x-drupal-cache",
    "x-varnish",
    "x-cache",
    "x-cdn",
    "via",
];

pub struct HttpFingerprinter {
    client: Client,
}

impl HttpFingerprinter {
    pub fn new(user_agent: &str, timeout_secs: u64) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .user_agent(user_agent)
            .redirect(reqwest::redirect::Policy::limited(5))
            .danger_accept_invalid_certs(true)
            .build()?;
        Ok(Self { client })
    }

    pub async fn fingerprint_domain(&self, domain_name: &str, domain_id: i64, db: &Database) -> Result<usize> {
        let mut count = 0;

        for scheme in &["https", "http"] {
            let url = format!("{scheme}://{domain_name}/");
            match self.client.get(&url).send().await {
                Ok(response) => {
                    let status = response.status();
                    debug!("{url} -> {status}");

                    for header_name in INTERESTING_HEADERS {
                        if let Some(value) = response.headers().get(*header_name) {
                            if let Ok(value_str) = value.to_str() {
                                db.insert_http_header(domain_id, header_name, value_str).await?;
                                count += 1;

                                // Detect technologies from headers
                                detect_tech_from_header(header_name, value_str, domain_id, db).await?;
                            }
                        }
                    }

                    // If HTTPS worked, no need to try HTTP
                    if *scheme == "https" {
                        break;
                    }
                }
                Err(e) => {
                    debug!("{url} -> error: {e}");
                    // If HTTPS failed, try HTTP
                    continue;
                }
            }
        }

        Ok(count)
    }

    pub async fn run(&self, db: &Database) -> Result<()> {
        let domains = db.get_domains_without_headers().await?;
        if domains.is_empty() {
            println!("All domains already fingerprinted.");
            return Ok(());
        }

        info!("Fingerprinting {} domain(s)...", domains.len());
        let mut total = 0;

        for domain in &domains {
            match self.fingerprint_domain(&domain.name, domain.id, db).await {
                Ok(count) => {
                    if count > 0 {
                        println!("  [HTTP] {}: {count} header(s)", domain.name);
                        total += count;
                    }
                }
                Err(e) => {
                    debug!("Fingerprint failed for {}: {e}", domain.name);
                }
            }
        }

        println!("HTTP fingerprinting complete: {total} header(s) captured from {} domain(s)", domains.len());
        Ok(())
    }
}

async fn detect_tech_from_header(header: &str, value: &str, domain_id: i64, db: &Database) -> Result<()> {
    let lower = value.to_lowercase();
    match header {
        "server" => {
            let (name, version) = parse_server_token(value);
            db.insert_technology(domain_id, "server", &name, version.as_deref()).await?;
        }
        "x-powered-by" => {
            let (name, version) = parse_server_token(value);
            db.insert_technology(domain_id, "framework", &name, version.as_deref()).await?;
        }
        "x-generator" => {
            let (name, version) = parse_server_token(value);
            db.insert_technology(domain_id, "cms", &name, version.as_deref()).await?;
        }
        "x-drupal-cache" => {
            db.insert_technology(domain_id, "cms", "Drupal", None).await?;
        }
        "x-varnish" => {
            db.insert_technology(domain_id, "cdn", "Varnish", None).await?;
        }
        _ => {
            if lower.contains("cloudflare") {
                db.insert_technology(domain_id, "cdn", "Cloudflare", None).await?;
            }
        }
    }
    Ok(())
}

fn parse_server_token(value: &str) -> (String, Option<String>) {
    // Parse "nginx/1.21.0" or "Apache" style tokens
    if let Some((name, version)) = value.split_once('/') {
        (name.trim().to_string(), Some(version.trim().to_string()))
    } else {
        (value.trim().to_string(), None)
    }
}
