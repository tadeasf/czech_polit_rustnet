use anyhow::Result;
use petgraph::graph::UnGraph;
use petgraph::algo::connected_components;
use std::collections::HashMap;

use crate::storage::Database;

pub async fn find_clusters(db: &Database) -> Result<()> {
    println!("=== Infrastructure Clusters ===\n");

    // Build an undirected graph where nodes are domains and edges connect
    // domains that share an IP or analytics ID
    let mut graph = UnGraph::<String, String>::new_undirected();
    let mut node_map: HashMap<String, petgraph::graph::NodeIndex> = HashMap::new();

    // Helper to get or create a node
    let mut get_node = |graph: &mut UnGraph<String, String>, name: &str| -> petgraph::graph::NodeIndex {
        if let Some(&idx) = node_map.get(name) {
            idx
        } else {
            let idx = graph.add_node(name.to_string());
            node_map.insert(name.to_string(), idx);
            idx
        }
    };

    // Add edges for shared IPs
    let shared_ips = db.get_all_shared_ips().await?;
    for (ip, domains) in &shared_ips {
        for i in 0..domains.len() {
            for j in (i + 1)..domains.len() {
                let a = get_node(&mut graph, &domains[i]);
                let b = get_node(&mut graph, &domains[j]);
                graph.add_edge(a, b, format!("shared_ip:{ip}"));
            }
        }
    }

    // Add edges for shared analytics
    let shared_analytics = db.get_all_shared_analytics().await?;
    for (id_type, id_value, domains) in &shared_analytics {
        for i in 0..domains.len() {
            for j in (i + 1)..domains.len() {
                let a = get_node(&mut graph, &domains[i]);
                let b = get_node(&mut graph, &domains[j]);
                graph.add_edge(a, b, format!("{id_type}:{id_value}"));
            }
        }
    }

    if graph.node_count() == 0 {
        println!("No clusters found. Run discovery and enrichment first.");
        return Ok(());
    }

    let num_components = connected_components(&graph);
    println!("Found {num_components} cluster(s) across {} domain(s)\n", graph.node_count());

    // Find connected components manually to list members
    let mut visited = vec![false; graph.node_count()];
    let mut cluster_id = 0;

    for start in graph.node_indices() {
        if visited[start.index()] {
            continue;
        }

        let mut members = Vec::new();
        let mut stack = vec![start];

        while let Some(node) = stack.pop() {
            if visited[node.index()] {
                continue;
            }
            visited[node.index()] = true;
            members.push(graph[node].clone());

            for neighbor in graph.neighbors(node) {
                if !visited[neighbor.index()] {
                    stack.push(neighbor);
                }
            }
        }

        if members.len() > 1 {
            cluster_id += 1;
            members.sort();
            println!("Cluster {cluster_id} ({} domains):", members.len());
            for m in &members {
                println!("  - {m}");
            }
            println!();
        }
    }

    if cluster_id == 0 {
        println!("No multi-domain clusters found (all domains are isolated).");
    }

    Ok(())
}
