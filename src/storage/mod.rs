pub mod schema;

use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use sqlx::Row;
use std::path::Path;
use std::str::FromStr;
use tracing::info;

use crate::models::Domain;

pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn connect(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create database directory: {}", parent.display()))?;
        }

        let db_url = format!("sqlite:{}", db_path.display());
        let options = SqliteConnectOptions::from_str(&db_url)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .with_context(|| format!("Failed to connect to database: {}", db_path.display()))?;

        info!("Connected to database at {}", db_path.display());

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .context("Failed to run database migrations")?;

        info!("Database migrations applied");

        Ok(Self { pool })
    }

    // --- Seed / Domain CRUD ---

    pub async fn insert_seed_domain(&self, name: &str) -> Result<Domain> {
        let row = sqlx::query(
            r#"INSERT INTO domains (name, is_seed, discovered_via)
            VALUES (?, TRUE, 'seed')
            ON CONFLICT(name) DO UPDATE SET is_seed = TRUE
            RETURNING id, name, is_seed, discovered_via, first_seen, last_checked"#,
        )
        .bind(name)
        .fetch_one(&self.pool)
        .await
        .with_context(|| format!("Failed to insert seed domain: {name}"))?;

        Ok(domain_from_row(&row))
    }

    pub async fn list_seed_domains(&self) -> Result<Vec<Domain>> {
        let rows = sqlx::query(
            "SELECT id, name, is_seed, discovered_via, first_seen, last_checked FROM domains WHERE is_seed = TRUE ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to list seed domains")?;

        Ok(rows.iter().map(domain_from_row).collect())
    }

    pub async fn remove_seed_domain(&self, name: &str) -> Result<bool> {
        let result = sqlx::query("UPDATE domains SET is_seed = FALSE WHERE name = ? AND is_seed = TRUE")
            .bind(name)
            .execute(&self.pool)
            .await
            .with_context(|| format!("Failed to remove seed domain: {name}"))?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn insert_domain(&self, name: &str, discovered_via: &str) -> Result<i64> {
        let row: Option<(i64,)> = sqlx::query_as(
            "INSERT INTO domains (name, is_seed, discovered_via) VALUES (?, FALSE, ?) ON CONFLICT(name) DO NOTHING RETURNING id",
        )
        .bind(name)
        .bind(discovered_via)
        .fetch_optional(&self.pool)
        .await
        .with_context(|| format!("Failed to insert domain: {name}"))?;

        match row {
            Some((id,)) => Ok(id),
            None => {
                let (id,): (i64,) = sqlx::query_as("SELECT id FROM domains WHERE name = ?")
                    .bind(name)
                    .fetch_one(&self.pool)
                    .await?;
                Ok(id)
            }
        }
    }

    pub async fn list_all_domains(&self) -> Result<Vec<Domain>> {
        let rows = sqlx::query(
            "SELECT id, name, is_seed, discovered_via, first_seen, last_checked FROM domains ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await
        .context("Failed to list domains")?;

        Ok(rows.iter().map(domain_from_row).collect())
    }

    pub async fn get_seed_domain_names(&self) -> Result<Vec<String>> {
        let rows: Vec<(String,)> =
            sqlx::query_as("SELECT name FROM domains WHERE is_seed = TRUE ORDER BY name")
                .fetch_all(&self.pool)
                .await
                .context("Failed to get seed domain names")?;

        Ok(rows.into_iter().map(|(n,)| n).collect())
    }

    // --- IP Addresses ---

    pub async fn insert_ip_address(&self, address: &str, version: i32) -> Result<i64> {
        let row: Option<(i64,)> = sqlx::query_as(
            "INSERT INTO ip_addresses (address, version) VALUES (?, ?) ON CONFLICT(address) DO NOTHING RETURNING id",
        )
        .bind(address)
        .bind(version)
        .fetch_optional(&self.pool)
        .await
        .with_context(|| format!("Failed to insert IP: {address}"))?;

        match row {
            Some((id,)) => Ok(id),
            None => {
                let (id,): (i64,) = sqlx::query_as("SELECT id FROM ip_addresses WHERE address = ?")
                    .bind(address)
                    .fetch_one(&self.pool)
                    .await?;
                Ok(id)
            }
        }
    }

    // --- DNS Records ---

    pub async fn insert_dns_record(
        &self,
        domain_id: i64,
        record_type: &str,
        value: &str,
        ttl: Option<i32>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO dns_records (domain_id, record_type, value, ttl) VALUES (?, ?, ?, ?) ON CONFLICT(domain_id, record_type, value) DO NOTHING",
        )
        .bind(domain_id)
        .bind(record_type)
        .bind(value)
        .bind(ttl)
        .execute(&self.pool)
        .await
        .with_context(|| format!("Failed to insert DNS record: {record_type} {value}"))?;

        Ok(())
    }

    // --- Domain-IP links ---

    pub async fn link_domain_ip(&self, domain_id: i64, ip_id: i64) -> Result<()> {
        sqlx::query(
            "INSERT INTO domain_ips (domain_id, ip_id) VALUES (?, ?) ON CONFLICT(domain_id, ip_id) DO UPDATE SET last_seen = datetime('now')",
        )
        .bind(domain_id)
        .bind(ip_id)
        .execute(&self.pool)
        .await
        .with_context(|| format!("Failed to link domain {domain_id} to IP {ip_id}"))?;

        Ok(())
    }

    // --- Update last_checked ---

    pub async fn mark_domain_checked(&self, domain_id: i64) -> Result<()> {
        sqlx::query("UPDATE domains SET last_checked = datetime('now') WHERE id = ?")
            .bind(domain_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    // --- Stats ---

    pub async fn count_domains(&self) -> Result<i32> {
        let (count,): (i32,) = sqlx::query_as("SELECT COUNT(*) FROM domains")
            .fetch_one(&self.pool)
            .await?;
        Ok(count)
    }

    pub async fn count_ips(&self) -> Result<i32> {
        let (count,): (i32,) = sqlx::query_as("SELECT COUNT(*) FROM ip_addresses")
            .fetch_one(&self.pool)
            .await?;
        Ok(count)
    }

    pub async fn count_dns_records(&self) -> Result<i32> {
        let (count,): (i32,) = sqlx::query_as("SELECT COUNT(*) FROM dns_records")
            .fetch_one(&self.pool)
            .await?;
        Ok(count)
    }

    // --- HTTP Headers ---

    pub async fn insert_http_header(
        &self,
        domain_id: i64,
        header_name: &str,
        header_value: &str,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO http_headers (domain_id, header_name, header_value) VALUES (?, ?, ?)",
        )
        .bind(domain_id)
        .bind(header_name)
        .bind(header_value)
        .execute(&self.pool)
        .await
        .with_context(|| format!("Failed to insert HTTP header: {header_name}"))?;
        Ok(())
    }

    // --- Technologies ---

    pub async fn insert_technology(
        &self,
        domain_id: i64,
        category: &str,
        name: &str,
        version: Option<&str>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO technologies (domain_id, category, name, version) VALUES (?, ?, ?, ?) ON CONFLICT(domain_id, category, name) DO NOTHING",
        )
        .bind(domain_id)
        .bind(category)
        .bind(name)
        .bind(version)
        .execute(&self.pool)
        .await
        .with_context(|| format!("Failed to insert technology: {category}/{name}"))?;
        Ok(())
    }

    // --- Analytics IDs ---

    pub async fn insert_analytics_id(
        &self,
        domain_id: i64,
        id_type: &str,
        id_value: &str,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO analytics_ids (domain_id, id_type, id_value) VALUES (?, ?, ?) ON CONFLICT(domain_id, id_type, id_value) DO NOTHING",
        )
        .bind(domain_id)
        .bind(id_type)
        .bind(id_value)
        .execute(&self.pool)
        .await
        .with_context(|| format!("Failed to insert analytics ID: {id_type}/{id_value}"))?;
        Ok(())
    }

    // --- Companies ---

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_company(
        &self,
        ico: &str,
        name: &str,
        legal_form: Option<&str>,
        address: Option<&str>,
        date_created: Option<&str>,
        source: &str,
        raw_json: Option<&str>,
    ) -> Result<i64> {
        let row: Option<(i64,)> = sqlx::query_as(
            "INSERT INTO companies (ico, name, legal_form, address, date_created, source, raw_json) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(ico) DO UPDATE SET name = excluded.name, legal_form = excluded.legal_form, address = excluded.address, updated_at = datetime('now') RETURNING id",
        )
        .bind(ico)
        .bind(name)
        .bind(legal_form)
        .bind(address)
        .bind(date_created)
        .bind(source)
        .bind(raw_json)
        .fetch_optional(&self.pool)
        .await
        .with_context(|| format!("Failed to insert company: {ico}"))?;

        match row {
            Some((id,)) => Ok(id),
            None => {
                let (id,): (i64,) = sqlx::query_as("SELECT id FROM companies WHERE ico = ?")
                    .bind(ico)
                    .fetch_one(&self.pool)
                    .await?;
                Ok(id)
            }
        }
    }

    // --- Contracts ---

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_contract(
        &self,
        hlidac_id: &str,
        subject: Option<&str>,
        amount: Option<f64>,
        currency: Option<&str>,
        date_signed: Option<&str>,
        party_ico: Option<&str>,
        supplier_ico: Option<&str>,
        raw_json: Option<&str>,
    ) -> Result<i64> {
        let row: Option<(i64,)> = sqlx::query_as(
            "INSERT INTO contracts (hlidac_id, subject, amount, currency, date_signed, party_ico, supplier_ico, raw_json) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(hlidac_id) DO NOTHING RETURNING id",
        )
        .bind(hlidac_id)
        .bind(subject)
        .bind(amount)
        .bind(currency)
        .bind(date_signed)
        .bind(party_ico)
        .bind(supplier_ico)
        .bind(raw_json)
        .fetch_optional(&self.pool)
        .await
        .with_context(|| format!("Failed to insert contract: {hlidac_id}"))?;

        match row {
            Some((id,)) => Ok(id),
            None => {
                let (id,): (i64,) = sqlx::query_as("SELECT id FROM contracts WHERE hlidac_id = ?")
                    .bind(hlidac_id)
                    .fetch_one(&self.pool)
                    .await?;
                Ok(id)
            }
        }
    }

    // --- Relationships ---

    #[allow(dead_code)]
    pub async fn insert_relationship(
        &self,
        source_type: &str,
        source_id: i64,
        target_type: &str,
        target_id: i64,
        relationship_type: &str,
        metadata: Option<&str>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO relationships (source_type, source_id, target_type, target_id, relationship_type, metadata) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(source_type, source_id, target_type, target_id, relationship_type) DO NOTHING",
        )
        .bind(source_type)
        .bind(source_id)
        .bind(target_type)
        .bind(target_id)
        .bind(relationship_type)
        .bind(metadata)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // --- Query helpers ---

    #[allow(dead_code)]
    pub async fn get_domain_id_by_name(&self, name: &str) -> Result<Option<i64>> {
        let row: Option<(i64,)> = sqlx::query_as("SELECT id FROM domains WHERE name = ?")
            .bind(name)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|(id,)| id))
    }

    pub async fn get_domains_without_headers(&self) -> Result<Vec<Domain>> {
        let rows = sqlx::query(
            "SELECT d.id, d.name, d.is_seed, d.discovered_via, d.first_seen, d.last_checked FROM domains d WHERE d.id NOT IN (SELECT DISTINCT domain_id FROM http_headers) ORDER BY d.name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(domain_from_row).collect())
    }

    pub async fn get_domains_without_analytics(&self) -> Result<Vec<Domain>> {
        let rows = sqlx::query(
            "SELECT d.id, d.name, d.is_seed, d.discovered_via, d.first_seen, d.last_checked FROM domains d WHERE d.id NOT IN (SELECT DISTINCT domain_id FROM analytics_ids) ORDER BY d.name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.iter().map(domain_from_row).collect())
    }

    pub async fn get_domains_sharing_ip(&self, ip: &str) -> Result<Vec<String>> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT DISTINCT d.name FROM domains d JOIN domain_ips di ON d.id = di.domain_id JOIN ip_addresses ip ON di.ip_id = ip.id WHERE ip.address = ? ORDER BY d.name",
        )
        .bind(ip)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|(n,)| n).collect())
    }

    pub async fn get_domains_sharing_analytics(&self, id_value: &str) -> Result<Vec<String>> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT DISTINCT d.name FROM domains d JOIN analytics_ids a ON d.id = a.domain_id WHERE a.id_value = ? ORDER BY d.name",
        )
        .bind(id_value)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|(n,)| n).collect())
    }

    pub async fn get_all_shared_ips(&self) -> Result<Vec<(String, Vec<String>)>> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT ip.address FROM ip_addresses ip JOIN domain_ips di ON ip.id = di.ip_id GROUP BY ip.id HAVING COUNT(DISTINCT di.domain_id) > 1",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut results = Vec::new();
        for (ip,) in rows {
            let domains = self.get_domains_sharing_ip(&ip).await?;
            results.push((ip, domains));
        }
        Ok(results)
    }

    pub async fn get_all_shared_analytics(&self) -> Result<Vec<(String, String, Vec<String>)>> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT a.id_type, a.id_value FROM analytics_ids a GROUP BY a.id_type, a.id_value HAVING COUNT(DISTINCT a.domain_id) > 1",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut results = Vec::new();
        for (id_type, id_value) in rows {
            let domains = self.get_domains_sharing_analytics(&id_value).await?;
            results.push((id_type, id_value, domains));
        }
        Ok(results)
    }

    #[allow(clippy::type_complexity)]
    pub async fn get_all_relationships(&self) -> Result<Vec<(i64, String, i64, String, i64, String, Option<String>)>> {
        let rows: Vec<(i64, String, i64, String, i64, String, Option<String>)> = sqlx::query_as(
            "SELECT id, source_type, source_id, target_type, target_id, relationship_type, metadata FROM relationships ORDER BY id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_all_domain_names(&self) -> Result<Vec<(i64, String)>> {
        let rows: Vec<(i64, String)> = sqlx::query_as("SELECT id, name FROM domains ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    pub async fn get_all_ip_addresses(&self) -> Result<Vec<(i64, String)>> {
        let rows: Vec<(i64, String)> = sqlx::query_as("SELECT id, address FROM ip_addresses ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    pub async fn get_all_company_names(&self) -> Result<Vec<(i64, String)>> {
        let rows: Vec<(i64, String)> = sqlx::query_as("SELECT id, name FROM companies ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }
}

fn domain_from_row(row: &sqlx::sqlite::SqliteRow) -> Domain {
    Domain {
        id: row.get("id"),
        name: row.get("name"),
        is_seed: row.get("is_seed"),
        discovered_via: row.get("discovered_via"),
        first_seen: row.get("first_seen"),
        last_checked: row.get("last_checked"),
    }
}
