use anyhow::Result;
use regex::Regex;
use reqwest::Client;
use std::time::Duration;
use tracing::{debug, info};

use crate::storage::Database;

pub struct AnalyticsExtractor {
    client: Client,
    ga_universal: Regex,
    ga4: Regex,
    gtm: Regex,
    fb_pixel: Regex,
}

impl AnalyticsExtractor {
    pub fn new(user_agent: &str, timeout_secs: u64) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .user_agent(user_agent)
            .redirect(reqwest::redirect::Policy::limited(5))
            .danger_accept_invalid_certs(true)
            .build()?;

        Ok(Self {
            client,
            ga_universal: Regex::new(r"UA-\d{4,}-\d+")?,
            ga4: Regex::new(r"G-[A-Z0-9]{10,}")?,
            gtm: Regex::new(r"GTM-[A-Z0-9]{4,}")?,
            fb_pixel: Regex::new(r"fbq\(\s*'init'\s*,\s*'(\d{10,})'")?,
        })
    }

    pub async fn extract_from_domain(&self, domain_name: &str, domain_id: i64, db: &Database) -> Result<usize> {
        let mut count = 0;

        for scheme in &["https", "http"] {
            let url = format!("{scheme}://{domain_name}/");
            match self.client.get(&url).send().await {
                Ok(response) => {
                    if !response.status().is_success() {
                        debug!("{url} returned {}", response.status());
                        if *scheme == "https" { continue; }
                        break;
                    }

                    let body = match response.text().await {
                        Ok(b) => b,
                        Err(e) => {
                            debug!("Failed to read body from {url}: {e}");
                            if *scheme == "https" { continue; }
                            break;
                        }
                    };

                    // Google Analytics Universal
                    for cap in self.ga_universal.find_iter(&body) {
                        let id = cap.as_str();
                        debug!("{domain_name}: found GA {id}");
                        db.insert_analytics_id(domain_id, "google_analytics", id).await?;
                        count += 1;
                    }

                    // Google Analytics 4
                    for cap in self.ga4.find_iter(&body) {
                        let id = cap.as_str();
                        debug!("{domain_name}: found GA4 {id}");
                        db.insert_analytics_id(domain_id, "google_analytics", id).await?;
                        count += 1;
                    }

                    // Google Tag Manager
                    for cap in self.gtm.find_iter(&body) {
                        let id = cap.as_str();
                        debug!("{domain_name}: found GTM {id}");
                        db.insert_analytics_id(domain_id, "gtm", id).await?;
                        count += 1;
                    }

                    // Facebook Pixel
                    for cap in self.fb_pixel.captures_iter(&body) {
                        if let Some(id) = cap.get(1) {
                            let id = id.as_str();
                            debug!("{domain_name}: found FB Pixel {id}");
                            db.insert_analytics_id(domain_id, "fb_pixel", id).await?;
                            count += 1;
                        }
                    }

                    // If HTTPS worked, stop
                    break;
                }
                Err(e) => {
                    debug!("{url} -> error: {e}");
                    continue;
                }
            }
        }

        Ok(count)
    }

    pub async fn run(&self, db: &Database) -> Result<()> {
        let domains = db.get_domains_without_analytics().await?;
        if domains.is_empty() {
            println!("All domains already scanned for analytics IDs.");
            return Ok(());
        }

        info!("Scanning {} domain(s) for analytics IDs...", domains.len());
        let mut total = 0;

        for domain in &domains {
            match self.extract_from_domain(&domain.name, domain.id, db).await {
                Ok(count) => {
                    if count > 0 {
                        println!("  [Analytics] {}: {count} ID(s)", domain.name);
                        total += count;
                    }
                }
                Err(e) => {
                    debug!("Analytics extraction failed for {}: {e}", domain.name);
                }
            }
        }

        println!("Analytics extraction complete: {total} ID(s) from {} domain(s)", domains.len());
        Ok(())
    }
}
