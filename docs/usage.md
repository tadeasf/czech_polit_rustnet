# Usage

## Global options

```
czechpolitinet [OPTIONS] <COMMAND>

Options:
  -v, --verbose          Enable debug-level logging
  -c, --config <PATH>    Path to config file (default: ~/.config/czechpolitinet/config.toml)
  -h, --help             Print help
  -V, --version          Print version
```

## Commands

### `seed` — Manage seed domains

Seed domains are the starting points for discovery. These are typically the main domains of political parties.

```bash
# Add a seed domain
czechpolitinet seed add ods.cz

# List all seeds
czechpolitinet seed list

# Remove a seed (domain stays in DB but loses seed status)
czechpolitinet seed remove ods.cz
```

### `discover` — Discover subdomains and DNS records

Runs two discovery phases:

1. **crt.sh** — queries certificate transparency logs to find subdomains
2. **DNS** — resolves A, AAAA, CNAME, MX, NS, TXT records for all known domains

```bash
# Discover for all seeds
czechpolitinet discover

# Discover for a specific domain only
czechpolitinet discover --domain ods.cz

# Skip crt.sh (DNS only)
czechpolitinet discover --skip-crtsh

# Skip DNS resolution (crt.sh only)
czechpolitinet discover --skip-dns

# Verbose output showing individual DNS lookups
czechpolitinet -v discover
```

Example output:

```
Starting discovery for 1 seed domain(s)...
  [crt.sh] ods.cz: found 12 subdomain(s)
  [DNS] ods.cz: 11 record(s)
  [DNS] www.ods.cz: 15 record(s)
  [DNS] app.ods.cz: 1 record(s)
  ...

=== Discovery Summary ===
  New subdomains discovered: 12
  DNS records added: 43
  Total domains in DB: 12
  Total IPs in DB: 10
  Total DNS records: 43
```

### `enrich` — Enrich domains with additional data

#### `enrich fingerprint` — HTTP header fingerprinting

GETs each domain (HTTPS first, HTTP fallback) and captures server headers. Automatically detects technologies like nginx, Apache, PHP, WordPress, Drupal, Cloudflare, and Varnish.

```bash
czechpolitinet enrich fingerprint
```

Example output:

```
  [HTTP] ods.cz: 1 header(s)
  [HTTP] www.ods.cz: 1 header(s)
  [HTTP] hlasovani.ods.cz: 2 header(s)
HTTP fingerprinting complete: 12 header(s) captured from 12 domain(s)
```

#### `enrich analytics` — Analytics ID extraction

Fetches each domain's HTML and extracts tracking IDs using regex patterns.

Detected ID types:
- Google Analytics Universal (`UA-XXXXX-Y`)
- Google Analytics 4 (`G-XXXXXXXXXX`)
- Google Tag Manager (`GTM-XXXXXXX`)
- Facebook Pixel (via `fbq('init', 'ID')`)

```bash
czechpolitinet enrich analytics
```

Example output:

```
  [Analytics] ods.cz: 2 ID(s)
  [Analytics] www.ods.cz: 2 ID(s)
  [Analytics] mlada.ods.cz: 2 ID(s)
Analytics extraction complete: 8 ID(s) from 12 domain(s)
```

#### `enrich ares` — ARES business registry lookup

Looks up a Czech company by its ICO (business identification number) in the ARES registry. No authentication required.

```bash
czechpolitinet enrich ares 00000019
```

#### `enrich hlidac` — Hlidac statu contract search

Searches government contracts associated with a given ICO. Requires a free API token configured in `config.toml`.

```bash
czechpolitinet enrich hlidac 00000019
```

### `query` — Query the database

#### `query domains` — List all discovered domains

```bash
czechpolitinet query domains
```

Example output:

```
Domains (12):
  admin.ods.cz (via: crtsh)
  apka.ods.cz (via: crtsh)
  ods.cz [seed] (via: seed)
  www.ods.cz (via: crtsh)
  ...
```

#### `query shared-ip` — Find domains sharing an IP address

```bash
czechpolitinet query shared-ip 62.109.154.174
```

#### `query shared-analytics` — Find domains sharing an analytics ID

```bash
czechpolitinet query shared-analytics G-5GM0GGK3M3
```

### `analyze` — Run analysis

#### `analyze clusters` — Find infrastructure clusters

Builds an undirected graph of domains connected by shared IPs and analytics IDs, then finds connected components.

```bash
czechpolitinet analyze clusters
```

Example output:

```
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
```

#### `analyze graph` — Show shared infrastructure report

Lists all shared IP addresses and analytics IDs with the domains that share them.

```bash
czechpolitinet analyze graph
```

Example output:

```
=== Shared Infrastructure ===

Shared IP addresses (4):
  62.109.154.174 (4 domains):
    - apka.ods.cz
    - app.ods.cz
    - mlada.ods.cz
    - mladi.ods.cz

Shared analytics IDs (2):
  google_analytics G-5GM0GGK3M3 (2 domains):
    - ods.cz
    - www.ods.cz
```

### `export` — Export data

Exports the relationship graph in various formats. Prints to stdout by default, or writes to a file with `--output`.

```bash
# Export as JSON (to stdout)
czechpolitinet export --format json

# Export as Graphviz DOT (to file)
czechpolitinet export --format dot --output graph.dot

# Export as CSV
czechpolitinet export --format csv --output data.csv

# Render DOT to SVG (requires graphviz)
dot -Tsvg graph.dot -o graph.svg
```

Supported formats: `json`, `dot`, `csv`.

## Typical workflow

```bash
# 1. Add seed domains for parties of interest
czechpolitinet seed add ods.cz
czechpolitinet seed add ano2011.cz
czechpolitinet seed add cssd.cz

# 2. Discover subdomains and DNS records
czechpolitinet discover

# 3. Enrich with HTTP fingerprints and analytics IDs
czechpolitinet enrich fingerprint
czechpolitinet enrich analytics

# 4. Look up related companies in ARES
czechpolitinet enrich ares 00496511    # ODS ICO

# 5. Find shared infrastructure clusters
czechpolitinet analyze clusters

# 6. View shared infrastructure details
czechpolitinet analyze graph

# 7. Query specific overlaps
czechpolitinet query shared-ip 62.109.154.174
czechpolitinet query shared-analytics G-5GM0GGK3M3

# 8. Export for visualization
czechpolitinet export --format dot --output graph.dot
dot -Tsvg graph.dot -o graph.svg
```
