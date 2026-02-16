# Database Schema

SQLite database with WAL journal mode. All tables use `INTEGER PRIMARY KEY AUTOINCREMENT` for IDs and `TEXT` timestamps (ISO 8601 via `datetime('now')`).

## Entity-relationship overview

```
political_parties ──┐
                    │ donations
                    v
domains ──── domain_ips ──── ip_addresses
  │                              │
  ├── dns_records                │
  ├── analytics_ids              │
  ├── http_headers               │
  ├── technologies               │
  │                              │
  └──────── relationships ───────┘
                │
                ├── companies ── persons
                └── contracts
```

## Tables

### `domains`

Primary entity. Every discovered hostname becomes a row.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | Auto-increment |
| name | TEXT UNIQUE | FQDN, e.g. `www.ods.cz` |
| is_seed | BOOLEAN | TRUE for user-added seeds |
| discovered_via | TEXT | `seed`, `crtsh`, `dns`, `link` |
| first_seen | TEXT | Auto-set on insert |
| last_checked | TEXT | Updated after DNS/enrichment |

### `ip_addresses`

Unique IP addresses resolved from domains.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| address | TEXT UNIQUE | IPv4 or IPv6 string |
| version | INTEGER | 4 or 6 |
| asn | TEXT | AS number (enrichment) |
| as_org | TEXT | AS organization name |
| first_seen | TEXT | |

### `dns_records`

Raw DNS records per domain.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| domain_id | INTEGER FK | References `domains(id)` |
| record_type | TEXT | A, AAAA, MX, NS, TXT, CNAME |
| value | TEXT | Record value |
| ttl | INTEGER | Time to live (nullable) |
| recorded_at | TEXT | |

Unique constraint: `(domain_id, record_type, value)`

### `domain_ips`

Many-to-many join between domains and IP addresses, with temporal tracking.

| Column | Type | Notes |
|--------|------|-------|
| domain_id | INTEGER FK | |
| ip_id | INTEGER FK | |
| first_seen | TEXT | |
| last_seen | TEXT | Updated on re-discovery |

Primary key: `(domain_id, ip_id)`

### `analytics_ids`

Tracking IDs found in domain HTML.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| domain_id | INTEGER FK | |
| id_type | TEXT | `google_analytics`, `gtm`, `fb_pixel` |
| id_value | TEXT | e.g. `UA-12345-1`, `GTM-ABC123` |
| first_seen | TEXT | |

Unique constraint: `(domain_id, id_type, id_value)`

### `http_headers`

Captured HTTP response headers.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| domain_id | INTEGER FK | |
| header_name | TEXT | e.g. `Server`, `X-Powered-By` |
| header_value | TEXT | |
| recorded_at | TEXT | |

### `technologies`

Detected web technologies.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| domain_id | INTEGER FK | |
| category | TEXT | `server`, `cms`, `framework`, `cdn` |
| name | TEXT | e.g. `nginx`, `WordPress` |
| version | TEXT | Nullable |
| detected_at | TEXT | |

Unique constraint: `(domain_id, category, name)`

### `companies`

Czech business entities from ARES/Hlidac statu.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| ico | TEXT UNIQUE | Czech business ID (8 digits) |
| name | TEXT | |
| legal_form | TEXT | |
| address | TEXT | |
| date_created | TEXT | |
| date_dissolved | TEXT | |
| source | TEXT | `ares`, `hlidac`, `manual` |
| raw_json | TEXT | Full API response |
| updated_at | TEXT | |

### `persons`

People associated with companies.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| name | TEXT | |
| role | TEXT | `owner`, `director`, `contact` |
| company_id | INTEGER FK | Nullable |
| source | TEXT | |
| updated_at | TEXT | |

### `political_parties`

Registered political parties.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| name | TEXT UNIQUE | |
| abbreviation | TEXT | e.g. `ODS` |
| ico | TEXT | Business ID |
| website | TEXT | |
| updated_at | TEXT | |

### `relationships`

Polymorphic edge table linking any entity to any other.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| source_type | TEXT | `domain`, `ip`, `company`, `person`, `party` |
| source_id | INTEGER | ID in the source table |
| target_type | TEXT | Same enum as source_type |
| target_id | INTEGER | ID in the target table |
| relationship_type | TEXT | `hosts`, `owns`, `registered`, `shares_analytics`, `shares_ip`, `contracted`, `donated` |
| metadata | TEXT | JSON blob for extra context |
| discovered_at | TEXT | |

Unique constraint: `(source_type, source_id, target_type, target_id, relationship_type)`

### `contracts`

Government contracts from Hlidac statu.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| hlidac_id | TEXT UNIQUE | Hlidac statu contract ID |
| subject | TEXT | Contract subject |
| amount | REAL | Contract value |
| currency | TEXT | Default `CZK` |
| date_signed | TEXT | |
| party_ico | TEXT | Contracting authority ICO |
| supplier_ico | TEXT | Supplier ICO |
| raw_json | TEXT | Full API response |
| updated_at | TEXT | |

### `donations`

Political donations.

| Column | Type | Notes |
|--------|------|-------|
| id | INTEGER PK | |
| donor_name | TEXT | |
| donor_ico | TEXT | Nullable |
| party_id | INTEGER FK | References `political_parties(id)` |
| amount | REAL | |
| currency | TEXT | Default `CZK` |
| year | INTEGER | |
| source | TEXT | |
| updated_at | TEXT | |

## Indexes

Indexes on frequently queried columns:

- `domains(name)`, `domains(is_seed)`
- `dns_records(domain_id)`
- `domain_ips(domain_id)`, `domain_ips(ip_id)`
- `analytics_ids(domain_id)`, `analytics_ids(id_value)`
- `relationships(source_type, source_id)`, `relationships(target_type, target_id)`
- `companies(ico)`
- `contracts(party_ico)`, `contracts(supplier_ico)`
- `donations(party_id)`
