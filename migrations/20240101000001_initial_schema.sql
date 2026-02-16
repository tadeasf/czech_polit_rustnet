-- CzechPolitiNet initial schema

CREATE TABLE IF NOT EXISTS domains (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    is_seed BOOLEAN NOT NULL DEFAULT FALSE,
    discovered_via TEXT, -- 'seed', 'crtsh', 'dns', 'link'
    first_seen TEXT NOT NULL DEFAULT (datetime('now')),
    last_checked TEXT
);

CREATE TABLE IF NOT EXISTS ip_addresses (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    address TEXT NOT NULL UNIQUE,
    version INTEGER NOT NULL DEFAULT 4, -- 4 or 6
    asn TEXT,
    as_org TEXT,
    first_seen TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS dns_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    domain_id INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    record_type TEXT NOT NULL, -- A, AAAA, MX, NS, TXT, CNAME
    value TEXT NOT NULL,
    ttl INTEGER,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(domain_id, record_type, value)
);

CREATE TABLE IF NOT EXISTS domain_ips (
    domain_id INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    ip_id INTEGER NOT NULL REFERENCES ip_addresses(id) ON DELETE CASCADE,
    first_seen TEXT NOT NULL DEFAULT (datetime('now')),
    last_seen TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (domain_id, ip_id)
);

CREATE TABLE IF NOT EXISTS analytics_ids (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    domain_id INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    id_type TEXT NOT NULL, -- 'google_analytics', 'gtm', 'fb_pixel'
    id_value TEXT NOT NULL,
    first_seen TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(domain_id, id_type, id_value)
);

CREATE TABLE IF NOT EXISTS http_headers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    domain_id INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    header_name TEXT NOT NULL,
    header_value TEXT NOT NULL,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS technologies (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    domain_id INTEGER NOT NULL REFERENCES domains(id) ON DELETE CASCADE,
    category TEXT NOT NULL, -- 'server', 'cms', 'framework', 'cdn'
    name TEXT NOT NULL,
    version TEXT,
    detected_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(domain_id, category, name)
);

CREATE TABLE IF NOT EXISTS companies (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ico TEXT UNIQUE, -- Czech business ID
    name TEXT NOT NULL,
    legal_form TEXT,
    address TEXT,
    date_created TEXT,
    date_dissolved TEXT,
    source TEXT, -- 'ares', 'hlidac', 'manual'
    raw_json TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS persons (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    role TEXT, -- 'owner', 'director', 'contact'
    company_id INTEGER REFERENCES companies(id) ON DELETE SET NULL,
    source TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS political_parties (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    abbreviation TEXT,
    ico TEXT,
    website TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS relationships (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_type TEXT NOT NULL, -- 'domain', 'ip', 'company', 'person', 'party'
    source_id INTEGER NOT NULL,
    target_type TEXT NOT NULL,
    target_id INTEGER NOT NULL,
    relationship_type TEXT NOT NULL, -- 'hosts', 'owns', 'registered', 'shares_analytics', 'shares_ip', 'contracted', 'donated'
    metadata TEXT, -- JSON
    discovered_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(source_type, source_id, target_type, target_id, relationship_type)
);

CREATE TABLE IF NOT EXISTS contracts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hlidac_id TEXT UNIQUE,
    subject TEXT,
    amount REAL,
    currency TEXT DEFAULT 'CZK',
    date_signed TEXT,
    party_ico TEXT,
    supplier_ico TEXT,
    raw_json TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS donations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    donor_name TEXT NOT NULL,
    donor_ico TEXT,
    party_id INTEGER REFERENCES political_parties(id) ON DELETE SET NULL,
    amount REAL NOT NULL,
    currency TEXT DEFAULT 'CZK',
    year INTEGER,
    source TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Indexes for common lookups
CREATE INDEX IF NOT EXISTS idx_domains_name ON domains(name);
CREATE INDEX IF NOT EXISTS idx_domains_seed ON domains(is_seed);
CREATE INDEX IF NOT EXISTS idx_dns_records_domain ON dns_records(domain_id);
CREATE INDEX IF NOT EXISTS idx_domain_ips_domain ON domain_ips(domain_id);
CREATE INDEX IF NOT EXISTS idx_domain_ips_ip ON domain_ips(ip_id);
CREATE INDEX IF NOT EXISTS idx_analytics_domain ON analytics_ids(domain_id);
CREATE INDEX IF NOT EXISTS idx_analytics_value ON analytics_ids(id_value);
CREATE INDEX IF NOT EXISTS idx_relationships_source ON relationships(source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_relationships_target ON relationships(target_type, target_id);
CREATE INDEX IF NOT EXISTS idx_companies_ico ON companies(ico);
CREATE INDEX IF NOT EXISTS idx_contracts_party ON contracts(party_ico);
CREATE INDEX IF NOT EXISTS idx_contracts_supplier ON contracts(supplier_ico);
CREATE INDEX IF NOT EXISTS idx_donations_party ON donations(party_id);
