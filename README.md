# CzechPolitiNet

OSINT tool for mapping web infrastructure connected to Czech political parties. Automates discovery, enrichment, and analysis workflows that investigative journalists currently perform manually.

## What it does

Given seed domains (e.g. `ods.cz`, `cssd.cz`), CzechPolitiNet:

1. **Discovers** subdomains via certificate transparency logs (crt.sh) and DNS enumeration
2. **Enriches** domains with HTTP fingerprints, analytics IDs (GA/GTM/FB Pixel), ARES business registry data, and Hlidac statu contract records
3. **Stores** everything in a local SQLite database
4. **Analyzes** shared infrastructure — clusters domains by shared IPs, nameservers, and analytics IDs
5. **Exports** relationship graphs as JSON, DOT (Graphviz), or CSV

## Quick start

```bash
# Build
cargo build --release

# Add seed domains
czechpolitinet seed add ods.cz
czechpolitinet seed add ano2011.cz

# Discover subdomains and resolve DNS
czechpolitinet discover

# Enrich with HTTP fingerprints and analytics IDs
czechpolitinet enrich fingerprint
czechpolitinet enrich analytics

# Find shared infrastructure clusters
czechpolitinet analyze clusters

# Export graph for visualization
czechpolitinet export --format dot --output graph.dot
```

### Example output

```
$ czechpolitinet analyze clusters

=== Infrastructure Clusters ===

Found 3 cluster(s) across 8 domain(s)

Cluster 1 (4 domains):
  - apka.ods.cz
  - app.ods.cz
  - mlada.ods.cz
  - mladi.ods.cz

Cluster 2 (2 domains):
  - hlasovani.ods.cz
  - vyzva.ods.cz

Cluster 3 (2 domains):
  - ods.cz
  - www.ods.cz
```

## Configuration

Config lives at `~/.config/czechpolitinet/config.toml` (created automatically on first run). See [`config.example.toml`](config.example.toml) for all options.

Database is stored at `~/.local/share/czechpolitinet/czechpolitinet.db`.

## Requirements

- Rust 1.85+ (2024 edition)
- Internet access for crt.sh, DNS, and HTTP requests
- (Optional) Free API token from [Hlidac statu](https://www.hlidacstatu.cz/api/v2/) for government contract data

## Documentation

- [Architecture](docs/architecture.md) — system design, data pipeline, design decisions
- [Modules](docs/modules.md) — source code layout and module descriptions
- [Usage](docs/usage.md) — full CLI reference with examples
- [Database schema](docs/schema.md) — table definitions and relationships

## License

MIT
