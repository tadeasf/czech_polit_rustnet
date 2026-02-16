use anyhow::Result;

use crate::storage::Database;

pub async fn find_shared_infrastructure(db: &Database) -> Result<()> {
    println!("=== Shared Infrastructure ===\n");

    // Shared IPs
    let shared_ips = db.get_all_shared_ips().await?;
    if shared_ips.is_empty() {
        println!("No shared IP addresses found.");
    } else {
        println!("Shared IP addresses ({}):", shared_ips.len());
        for (ip, domains) in &shared_ips {
            println!("  {ip} ({} domains):", domains.len());
            for d in domains {
                println!("    - {d}");
            }
        }
    }

    println!();

    // Shared analytics IDs
    let shared_analytics = db.get_all_shared_analytics().await?;
    if shared_analytics.is_empty() {
        println!("No shared analytics IDs found.");
    } else {
        println!("Shared analytics IDs ({}):", shared_analytics.len());
        for (id_type, id_value, domains) in &shared_analytics {
            println!("  {id_type} {id_value} ({} domains):", domains.len());
            for d in domains {
                println!("    - {d}");
            }
        }
    }

    Ok(())
}
