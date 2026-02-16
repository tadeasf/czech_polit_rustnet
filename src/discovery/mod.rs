pub mod crtsh;
pub mod dns;

use anyhow::Result;
use tracing::info;

use crate::storage::Database;

pub struct DiscoveryRunner<'a> {
    db: &'a Database,
    skip_crtsh: bool,
    skip_dns: bool,
}

impl<'a> DiscoveryRunner<'a> {
    pub fn new(db: &'a Database, skip_crtsh: bool, skip_dns: bool) -> Self {
        Self {
            db,
            skip_crtsh,
            skip_dns,
        }
    }

    pub async fn run(&self, seed_filter: Option<&str>) -> Result<()> {
        let seeds = match seed_filter {
            Some(domain) => vec![domain.to_string()],
            None => self.db.get_seed_domain_names().await?,
        };

        if seeds.is_empty() {
            println!("No seed domains found. Add seeds with: czechpolitinet seed add <domain>");
            return Ok(());
        }

        println!("Starting discovery for {} seed domain(s)...", seeds.len());

        let mut total_new_domains = 0usize;
        let mut total_dns_records = 0usize;

        // Phase 1: crt.sh subdomain discovery
        if !self.skip_crtsh {
            info!("Phase 1: Certificate transparency lookup via crt.sh");
            let client = crtsh::CrtShClient::new()?;

            for seed in &seeds {
                match client.discover_subdomains(seed, self.db).await {
                    Ok(count) => {
                        println!("  [crt.sh] {seed}: found {count} subdomain(s)");
                        total_new_domains += count;
                    }
                    Err(e) => {
                        eprintln!("  [crt.sh] {seed}: error - {e}");
                    }
                }
            }
        }

        // Phase 2: DNS resolution for all known domains
        if !self.skip_dns {
            info!("Phase 2: DNS resolution");
            let resolver = dns::DnsEnumerator::new().await?;
            let all_domains = self.db.list_all_domains().await?;

            for domain in &all_domains {
                match resolver.resolve_all(&domain.name, domain.id, self.db).await {
                    Ok(count) => {
                        if count > 0 {
                            println!("  [DNS] {}: {count} record(s)", domain.name);
                            total_dns_records += count;
                        }
                    }
                    Err(e) => {
                        eprintln!("  [DNS] {}: error - {e}", domain.name);
                    }
                }
                self.db.mark_domain_checked(domain.id).await?;
            }
        }

        // Summary
        let total_domains = self.db.count_domains().await?;
        let total_ips = self.db.count_ips().await?;
        let total_records = self.db.count_dns_records().await?;

        println!();
        println!("=== Discovery Summary ===");
        println!("  New subdomains discovered: {total_new_domains}");
        println!("  DNS records added: {total_dns_records}");
        println!("  Total domains in DB: {total_domains}");
        println!("  Total IPs in DB: {total_ips}");
        println!("  Total DNS records: {total_records}");

        Ok(())
    }
}
