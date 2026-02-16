use anyhow::{Context, Result};
use std::collections::HashMap;

use crate::storage::Database;

pub async fn export_graph(db: &Database, format: &str, output: Option<&str>) -> Result<()> {
    match format {
        "dot" => export_dot(db, output).await,
        "json" => export_json(db, output).await,
        "csv" => export_csv(db, output).await,
        _ => anyhow::bail!("Unknown export format: {format}. Supported: dot, json, csv"),
    }
}

async fn build_label_maps(db: &Database) -> Result<HashMap<(String, i64), String>> {
    let mut labels = HashMap::new();

    for (id, name) in db.get_all_domain_names().await? {
        labels.insert(("domain".to_string(), id), name);
    }
    for (id, addr) in db.get_all_ip_addresses().await? {
        labels.insert(("ip".to_string(), id), addr);
    }
    for (id, name) in db.get_all_company_names().await? {
        labels.insert(("company".to_string(), id), name);
    }

    Ok(labels)
}

fn node_id(entity_type: &str, entity_id: i64) -> String {
    format!("{entity_type}_{entity_id}")
}

fn get_label(labels: &HashMap<(String, i64), String>, entity_type: &str, entity_id: i64) -> String {
    labels
        .get(&(entity_type.to_string(), entity_id))
        .cloned()
        .unwrap_or_else(|| format!("{entity_type}:{entity_id}"))
}

async fn export_dot(db: &Database, output: Option<&str>) -> Result<()> {
    let labels = build_label_maps(db).await?;
    let relationships = db.get_all_relationships().await?;

    let mut dot = String::from("digraph CzechPolitiNet {\n");
    dot.push_str("  rankdir=LR;\n");
    dot.push_str("  node [shape=box, fontsize=10];\n\n");

    // Collect all unique nodes
    let mut nodes = HashMap::new();
    for (_id, src_type, src_id, tgt_type, tgt_id, _rel_type, _meta) in &relationships {
        nodes.insert(
            (src_type.clone(), *src_id),
            get_label(&labels, src_type, *src_id),
        );
        nodes.insert(
            (tgt_type.clone(), *tgt_id),
            get_label(&labels, tgt_type, *tgt_id),
        );
    }

    // Add shared-IP edges from domain_ips
    let shared_ips = db.get_all_shared_ips().await?;
    for (ip, domains) in &shared_ips {
        let ip_node = format!("ip_{ip}");
        nodes.insert(("ip_addr".to_string(), 0), ip.clone());
        for domain in domains {
            nodes.insert(("dom".to_string(), 0), domain.clone());
        }
        // We'll handle these in the edge section
        let _ = (ip_node, ip, domains); // suppress unused
    }

    // Write node definitions with shape by type
    for ((etype, eid), label) in &nodes {
        let nid = node_id(etype, *eid);
        let shape = match etype.as_str() {
            "domain" => "box",
            "ip" => "ellipse",
            "company" => "diamond",
            "person" => "oval",
            "party" => "hexagon",
            _ => "box",
        };
        let escaped = label.replace('"', "\\\"");
        dot.push_str(&format!("  \"{nid}\" [label=\"{escaped}\", shape={shape}];\n"));
    }

    dot.push('\n');

    // Write edges
    for (_id, src_type, src_id, tgt_type, tgt_id, rel_type, _meta) in &relationships {
        let src = node_id(src_type, *src_id);
        let tgt = node_id(tgt_type, *tgt_id);
        dot.push_str(&format!("  \"{src}\" -> \"{tgt}\" [label=\"{rel_type}\"];\n"));
    }

    dot.push_str("}\n");

    write_output(&dot, output, "DOT")
}

async fn export_json(db: &Database, output: Option<&str>) -> Result<()> {
    let labels = build_label_maps(db).await?;
    let relationships = db.get_all_relationships().await?;

    let edges: Vec<serde_json::Value> = relationships
        .iter()
        .map(|(_id, src_type, src_id, tgt_type, tgt_id, rel_type, meta)| {
            serde_json::json!({
                "source_type": src_type,
                "source_id": src_id,
                "source_label": get_label(&labels, src_type, *src_id),
                "target_type": tgt_type,
                "target_id": tgt_id,
                "target_label": get_label(&labels, tgt_type, *tgt_id),
                "relationship": rel_type,
                "metadata": meta,
            })
        })
        .collect();

    let json = serde_json::json!({
        "nodes": labels.iter().map(|((t, id), label)| {
            serde_json::json!({"type": t, "id": id, "label": label})
        }).collect::<Vec<_>>(),
        "edges": edges,
    });

    let content = serde_json::to_string_pretty(&json)?;
    write_output(&content, output, "JSON")
}

async fn export_csv(db: &Database, output: Option<&str>) -> Result<()> {
    let labels = build_label_maps(db).await?;
    let relationships = db.get_all_relationships().await?;

    let mut csv = String::from("source_type,source_id,source_label,target_type,target_id,target_label,relationship,metadata\n");

    for (_id, src_type, src_id, tgt_type, tgt_id, rel_type, meta) in &relationships {
        let src_label = get_label(&labels, src_type, *src_id).replace(',', ";");
        let tgt_label = get_label(&labels, tgt_type, *tgt_id).replace(',', ";");
        let meta_str = meta.as_deref().unwrap_or("").replace(',', ";");
        csv.push_str(&format!(
            "{src_type},{src_id},{src_label},{tgt_type},{tgt_id},{tgt_label},{rel_type},{meta_str}\n"
        ));
    }

    write_output(&csv, output, "CSV")
}

fn write_output(content: &str, output: Option<&str>, format_name: &str) -> Result<()> {
    match output {
        Some(path) => {
            std::fs::write(path, content)
                .with_context(|| format!("Failed to write {format_name} to {path}"))?;
            println!("Exported {format_name} to {path}");
        }
        None => {
            print!("{content}");
        }
    }
    Ok(())
}
