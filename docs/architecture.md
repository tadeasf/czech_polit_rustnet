# Architecture

## Pipeline

CzechPolitiNet processes data through a linear pipeline:

```
Seeds (party domains)
  |
  v
Discovery (crt.sh, DNS)
  |
  v
Enrichment (HTTP fingerprint, analytics, ARES, Hlidac statu)
  |
  v
Storage (SQLite)
  |
  v
Analysis (shared infrastructure, clustering)
  |
  v
Export (JSON, DOT, CSV)
```

Each stage is idempotent — re-running discovery or enrichment updates existing records rather than creating duplicates.

## Design decisions

### SQLite with WAL mode

A single-file embedded database keeps the tool self-contained — no server to manage, trivially portable. WAL journal mode allows concurrent reads during writes, which matters when enrichment queries the database while inserting results.

### Runtime SQL queries (not compile-time macros)

sqlx provides `query!` macros that verify SQL at compile time against a real database. We use the runtime `query()` / `query_as()` variants instead, which avoids requiring a `DATABASE_URL` environment variable and a pre-existing database at build time. Migrations are still embedded in the binary via `sqlx::migrate!()`.

### Generic relationships table

Instead of N x M join tables for every entity pair, a single `relationships` table uses `source_type`/`target_type` columns to encode polymorphic edges. This maps directly to a petgraph graph for analysis — each row becomes an edge, each `(entity_type, entity_id)` pair becomes a node.

### Idempotent inserts

All insert operations use `ON CONFLICT DO NOTHING` (or `DO UPDATE` where appropriate). This means the discovery and enrichment commands can be run repeatedly without creating duplicates, and the pipeline can resume after interruption.

### XDG directory layout

Configuration and data follow the XDG Base Directory Specification via the `directories` crate:

| Purpose | Path |
|---------|------|
| Config  | `~/.config/czechpolitinet/config.toml` |
| Database | `~/.local/share/czechpolitinet/czechpolitinet.db` |

### HTTPS-first with HTTP fallback

Both the HTTP fingerprinter and analytics extractor attempt HTTPS first, falling back to plain HTTP if the TLS connection fails. Invalid certificates are accepted to maximize coverage of misconfigured domains.

### Cluster analysis via petgraph

Shared infrastructure detection builds an undirected graph where domains are nodes and edges connect domains sharing an IP address or analytics ID. petgraph's connected components algorithm then identifies clusters — groups of domains likely operated by the same entity.

## Data sources

| Source | Auth | Purpose |
|--------|------|---------|
| [crt.sh](https://crt.sh/) | None | Certificate transparency subdomain discovery |
| DNS (via Cloudflare) | None | A/AAAA/MX/NS/TXT/CNAME record resolution |
| HTTP headers | None | Server fingerprinting, technology detection |
| HTML content | None | Analytics ID extraction (GA, GTM, FB Pixel) |
| [ARES](https://ares.gov.cz/) | None | Czech business registry lookups by ICO |
| [Hlidac statu](https://www.hlidacstatu.cz/api/v2/) | Free API token | Government contract records |

## Technology detection

The fingerprinter captures specific HTTP headers and maps them to technologies:

| Header | Detected as |
|--------|-------------|
| `Server` | Server software (e.g. nginx, Apache) |
| `X-Powered-By` | Framework (e.g. PHP, ASP.NET) |
| `X-Generator` | CMS (e.g. WordPress, Drupal) |
| `X-Drupal-Cache` | Drupal CMS |
| `X-Varnish` | Varnish CDN |
| `Via` containing "cloudflare" | Cloudflare CDN |

Version numbers are extracted from `name/version` tokens where present.

## Concurrency model

The tool uses tokio as its async runtime. Discovery and enrichment run sequentially per domain to respect rate limits, but DNS resolution for different record types runs concurrently within each domain. The `governor` crate is included for token-bucket rate limiting of HTTP requests.
