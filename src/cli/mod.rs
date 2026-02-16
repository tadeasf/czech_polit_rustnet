use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "czechpolitinet",
    about = "OSINT tool for mapping Czech political web infrastructure",
    version
)]
pub struct Cli {
    /// Enable verbose/debug logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Path to config file (default: ~/.config/czechpolitinet/config.toml)
    #[arg(short, long, global = true)]
    pub config: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Manage seed domains
    Seed {
        #[command(subcommand)]
        action: SeedAction,
    },

    /// Discover subdomains and related infrastructure
    Discover {
        /// Only discover for a specific seed domain
        #[arg(short, long)]
        domain: Option<String>,

        /// Skip crt.sh certificate transparency lookup
        #[arg(long)]
        skip_crtsh: bool,

        /// Skip DNS resolution
        #[arg(long)]
        skip_dns: bool,
    },

    /// Enrich discovered domains with additional data
    Enrich {
        #[command(subcommand)]
        action: EnrichAction,
    },

    /// Query the database
    Query {
        #[command(subcommand)]
        action: QueryAction,
    },

    /// Run analysis on collected data
    Analyze {
        #[command(subcommand)]
        action: AnalyzeAction,
    },

    /// Export data in various formats
    Export {
        /// Output format
        #[arg(short, long, default_value = "json")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
pub enum SeedAction {
    /// Add a seed domain
    Add {
        /// Domain name (e.g., ods.cz)
        domain: String,
    },

    /// List all seed domains
    List,

    /// Remove a seed domain
    Remove {
        /// Domain name to remove
        domain: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum EnrichAction {
    /// Run HTTP fingerprinting on discovered domains
    Fingerprint,
    /// Extract analytics IDs from domains
    Analytics,
    /// Look up companies in ARES registry
    Ares {
        /// Company ICO to look up
        ico: String,
    },
    /// Query Hlídač státu API
    Hlidac {
        /// Company ICO to look up
        ico: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum QueryAction {
    /// List all discovered domains
    Domains,
    /// Show domains sharing an IP address
    SharedIp {
        /// IP address to query
        ip: String,
    },
    /// Show domains sharing an analytics ID
    SharedAnalytics {
        /// Analytics ID value
        id: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum AnalyzeAction {
    /// Find shared infrastructure clusters
    Clusters,
    /// Build and display the relationship graph
    Graph,
}
