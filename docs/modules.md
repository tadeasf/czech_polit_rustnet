# Modules

## Source layout

```
src/
  main.rs              Entry point, CLI parsing, subcommand dispatch
  config.rs            TOML configuration with XDG paths
  cli/
    mod.rs             clap derive CLI definitions
  models/
    mod.rs             Re-exports
    domain.rs          Domain, IpAddress, DnsRecord, DomainIp, AnalyticsId,
                       HttpHeader, Technology
    entity.rs          Company, Person, PoliticalParty, Contract, Donation
    relationship.rs    Relationship, EntityType, RelationshipType
  storage/
    mod.rs             Database connection, migrations, CRUD operations
    schema.rs          Table name constants
  discovery/
    mod.rs             DiscoveryRunner — orchestrates discovery phases
    crtsh.rs           CrtShClient — certificate transparency lookup
    dns.rs             DnsEnumerator — multi-record-type DNS resolution
  enrichment/
    mod.rs             Re-exports
    fingerprint.rs     HttpFingerprinter — HTTP header capture + tech detection
    analytics.rs       AnalyticsExtractor — GA/GTM/FB Pixel ID extraction
    ares.rs            AresClient — Czech business registry lookup
    hlidac.rs          HlidacClient — Hlidac statu contract search
  analysis/
    mod.rs             Re-exports
    shared_infra.rs    Shared IP and analytics ID detection
    clusters.rs        Connected component clustering via petgraph
    graph.rs           Graph export (DOT, JSON, CSV)
migrations/
  20240101000001_initial_schema.sql   13-table SQLite schema
docs/
  architecture.md      System design and design decisions
  modules.md           This file
  usage.md             Full CLI reference
  schema.md            Database table documentation
```

## Module details

### `cli`

Uses clap's derive API to define the command tree. All subcommands are defined as enums with `#[derive(Subcommand)]`. Global flags (`--verbose`, `--config`) are available to all commands.

Commands: `seed`, `discover`, `enrich`, `query`, `analyze`, `export`.

### `config`

Loads TOML configuration from `~/.config/czechpolitinet/config.toml`. Creates a default config file on first run. All fields have sensible defaults so the tool works with zero configuration.

Key config sections:
- `database_path` — SQLite file location
- `hlidac_api_token` — optional API token for Hlidac statu
- `[http]` — user agent, rate limit, timeout
- `[dns]` — resolver servers, timeout

### `models`

Plain data structs matching database tables. Uses `chrono::NaiveDateTime` for timestamps, `serde` for serialization. The `EntityType` and `RelationshipType` enums define the vocabulary for the polymorphic relationships table.

### `storage`

Wraps a `SqlitePool` with typed CRUD methods. Key patterns:
- `insert_*` methods use `ON CONFLICT DO NOTHING` + fallback `SELECT` for idempotent upserts
- `domain_from_row()` helper maps `SqliteRow` to `Domain` struct
- Migrations are embedded and auto-applied on connection
- Query helpers for shared-IP and shared-analytics lookups

### `discovery`

Two-phase discovery orchestrated by `DiscoveryRunner`:

1. **crt.sh** (`CrtShClient`) — queries `https://crt.sh/?q=%.{domain}&output=json`, parses certificate transparency entries, extracts unique subdomains from `common_name` and `name_value` fields
2. **DNS** (`DnsEnumerator`) — resolves A, AAAA, CNAME, MX, NS, TXT records for every known domain using hickory-resolver with Cloudflare DNS

### `enrichment`

Four enrichment modules, each with a client struct and a `run()` or lookup method:

- **`HttpFingerprinter`** — GETs each domain (HTTPS first, HTTP fallback), captures 9 interesting headers (`Server`, `X-Powered-By`, `X-Generator`, etc.), auto-detects technologies with version parsing from `name/version` tokens
- **`AnalyticsExtractor`** — fetches page HTML and runs regex patterns for Google Analytics (`UA-\d+-\d+`, `G-[A-Z0-9]+`), Google Tag Manager (`GTM-[A-Z0-9]+`), and Facebook Pixel (`fbq('init', 'ID')`)
- **`AresClient`** — queries the ARES REST API (`/ekonomicke-subjekty/{ico}`) for company name, legal form, address; stores in companies table
- **`HlidacClient`** — searches Hlidac statu for contracts by ICO; requires API token from config; stores in contracts table

### `analysis`

Three analysis modules:

- **`shared_infra`** — queries the database for IPs and analytics IDs shared across multiple domains, prints a grouped report
- **`clusters`** — builds an undirected petgraph where domains sharing an IP or analytics ID are connected by edges, then runs connected components to identify clusters of related domains
- **`graph`** — exports the relationships table in three formats:
  - **DOT** — Graphviz digraph with node shapes by entity type (box for domains, ellipse for IPs, diamond for companies, hexagon for parties)
  - **JSON** — nodes and edges with human-readable labels
  - **CSV** — flat table with source/target labels and metadata
