mod analysis;
mod cli;
mod config;
mod discovery;
mod enrichment;
mod models;
mod storage;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use cli::{AnalyzeAction, Cli, Commands, EnrichAction, QueryAction, SeedAction};
use config::Config;
use storage::Database;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize tracing
    let filter = if cli.verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    // Load config
    let config = Config::load()?;
    config.save_default_if_missing()?;

    // Connect to database
    let db = Database::connect(&config.database_path).await?;

    // Dispatch subcommands
    match cli.command {
        Commands::Seed { action } => match action {
            SeedAction::Add { domain } => {
                let domain = db.insert_seed_domain(&domain).await?;
                println!("Added seed domain: {}", domain.name);
            }
            SeedAction::List => {
                let seeds = db.list_seed_domains().await?;
                if seeds.is_empty() {
                    println!("No seed domains configured.");
                } else {
                    println!("Seed domains:");
                    for seed in &seeds {
                        println!("  {} (added: {})", seed.name, seed.first_seen);
                    }
                }
            }
            SeedAction::Remove { domain } => {
                if db.remove_seed_domain(&domain).await? {
                    println!("Removed seed domain: {domain}");
                } else {
                    println!("Seed domain not found: {domain}");
                }
            }
        },

        Commands::Discover {
            domain,
            skip_crtsh,
            skip_dns,
        } => {
            let runner = discovery::DiscoveryRunner::new(&db, skip_crtsh, skip_dns);
            runner.run(domain.as_deref()).await?;
        }

        Commands::Enrich { action } => match action {
            EnrichAction::Fingerprint => {
                let fp = enrichment::fingerprint::HttpFingerprinter::new(
                    &config.http.user_agent,
                    config.http.timeout_seconds,
                )?;
                fp.run(&db).await?;
            }
            EnrichAction::Analytics => {
                let extractor = enrichment::analytics::AnalyticsExtractor::new(
                    &config.http.user_agent,
                    config.http.timeout_seconds,
                )?;
                extractor.run(&db).await?;
            }
            EnrichAction::Ares { ico } => {
                let client = enrichment::ares::AresClient::new()?;
                client.lookup_ico(&ico, &db).await?;
            }
            EnrichAction::Hlidac { ico } => {
                let token = config
                    .hlidac_api_token
                    .as_deref()
                    .filter(|t| !t.is_empty())
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "Hlidac statu API token not configured. Set hlidac_api_token in config.toml"
                        )
                    })?;
                let client = enrichment::hlidac::HlidacClient::new(token)?;
                client.lookup_contracts(&ico, &db).await?;
            }
        },

        Commands::Query { action } => match action {
            QueryAction::Domains => {
                let domains = db.list_all_domains().await?;
                if domains.is_empty() {
                    println!("No domains in database.");
                } else {
                    println!("Domains ({}):", domains.len());
                    for d in &domains {
                        let seed = if d.is_seed { " [seed]" } else { "" };
                        let via = d.discovered_via.as_deref().unwrap_or("?");
                        println!("  {}{seed} (via: {via})", d.name);
                    }
                }
            }
            QueryAction::SharedIp { ip } => {
                let domains = db.get_domains_sharing_ip(&ip).await?;
                if domains.is_empty() {
                    println!("No domains found for IP {ip}");
                } else {
                    println!("Domains sharing IP {ip} ({}):", domains.len());
                    for d in &domains {
                        println!("  - {d}");
                    }
                }
            }
            QueryAction::SharedAnalytics { id } => {
                let domains = db.get_domains_sharing_analytics(&id).await?;
                if domains.is_empty() {
                    println!("No domains found for analytics ID {id}");
                } else {
                    println!("Domains sharing analytics ID {id} ({}):", domains.len());
                    for d in &domains {
                        println!("  - {d}");
                    }
                }
            }
        },

        Commands::Analyze { action } => match action {
            AnalyzeAction::Clusters => {
                analysis::clusters::find_clusters(&db).await?;
            }
            AnalyzeAction::Graph => {
                analysis::shared_infra::find_shared_infrastructure(&db).await?;
            }
        },

        Commands::Export { format, output } => {
            analysis::graph::export_graph(&db, &format, output.as_deref()).await?;
        }
    }

    Ok(())
}
