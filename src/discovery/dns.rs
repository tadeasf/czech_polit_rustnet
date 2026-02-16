use anyhow::Result;
use hickory_resolver::config::{ResolverConfig, ResolverOpts};
use hickory_resolver::proto::rr::RecordType;
use hickory_resolver::TokioResolver;
use std::net::IpAddr;
use tracing::debug;

use crate::storage::Database;

pub struct DnsEnumerator {
    resolver: TokioResolver,
}

impl DnsEnumerator {
    pub async fn new() -> Result<Self> {
        let resolver = TokioResolver::builder_with_config(
            ResolverConfig::cloudflare(),
            hickory_resolver::name_server::TokioConnectionProvider::default(),
        )
        .with_options({
            let mut opts = ResolverOpts::default();
            opts.timeout = std::time::Duration::from_secs(10);
            opts.attempts = 2;
            opts
        })
        .build();

        Ok(Self { resolver })
    }

    /// Resolve A, AAAA, MX, NS, TXT, CNAME records for a domain.
    /// Returns the total number of records stored.
    pub async fn resolve_all(
        &self,
        domain_name: &str,
        domain_id: i64,
        db: &Database,
    ) -> Result<usize> {
        let mut count = 0;

        // A + AAAA via lookup_ip
        count += self.resolve_ip(domain_name, domain_id, db).await?;
        // CNAME records
        count += self.resolve_type(domain_name, domain_id, RecordType::CNAME, "CNAME", db).await?;
        // MX records
        count += self.resolve_type(domain_name, domain_id, RecordType::MX, "MX", db).await?;
        // NS records
        count += self.resolve_type(domain_name, domain_id, RecordType::NS, "NS", db).await?;
        // TXT records
        count += self.resolve_type(domain_name, domain_id, RecordType::TXT, "TXT", db).await?;

        Ok(count)
    }

    async fn resolve_ip(&self, domain_name: &str, domain_id: i64, db: &Database) -> Result<usize> {
        let mut count = 0;
        match self.resolver.lookup_ip(domain_name).await {
            Ok(response) => {
                for ip in response.iter() {
                    let version = match ip {
                        IpAddr::V4(_) => 4,
                        IpAddr::V6(_) => 6,
                    };
                    let addr = ip.to_string();
                    let record_type = if version == 4 { "A" } else { "AAAA" };

                    debug!("{domain_name} {record_type} -> {addr}");

                    let ip_id = db.insert_ip_address(&addr, version).await?;
                    db.insert_dns_record(domain_id, record_type, &addr, None)
                        .await?;
                    db.link_domain_ip(domain_id, ip_id).await?;
                    count += 1;
                }
            }
            Err(e) => {
                debug!("DNS A/AAAA lookup failed for {domain_name}: {e}");
            }
        }
        Ok(count)
    }

    async fn resolve_type(
        &self,
        domain_name: &str,
        domain_id: i64,
        record_type: RecordType,
        type_str: &str,
        db: &Database,
    ) -> Result<usize> {
        let mut count = 0;
        match self.resolver.lookup(domain_name, record_type).await {
            Ok(response) => {
                for record in response.record_iter() {
                    let value = record.data().to_string();
                    if value.is_empty() {
                        continue;
                    }
                    debug!("{domain_name} {type_str} -> {value}");
                    db.insert_dns_record(domain_id, type_str, &value, None)
                        .await?;
                    count += 1;
                }
            }
            Err(e) => {
                debug!("DNS {type_str} lookup failed for {domain_name}: {e}");
            }
        }
        Ok(count)
    }
}
