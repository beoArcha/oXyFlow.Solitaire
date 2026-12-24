//! Strongly connected components of the crate and module graphs.

use std::collections::{BTreeMap, BTreeSet};

use crate::cycles::ModuleEdge;

/// An edge between package names.
pub type NamedEdge = (String, String);

fn adjacency(
    edges: &BTreeSet<NamedEdge>,
) -> (
    BTreeMap<String, BTreeSet<String>>,
    BTreeMap<String, BTreeSet<String>>,
) {
    let mut forward: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut reverse: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (from, to) in edges {
        forward.entry(from.clone()).or_default().insert(to.clone());
        reverse.entry(to.clone()).or_default().insert(from.clone());
    }
    (forward, reverse)
}

fn dfs_order(graph: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut order = Vec::new();
    for start in graph.keys() {
        if !visited.insert(start.clone()) {
            continue;
        }
        let mut stack: Vec<(String, usize)> = vec![(start.clone(), 0)];
        while !stack.is_empty() {
            let top = stack.len() - 1;
            let (node, next) = stack[top].clone();
            let neighbours: Vec<String> = graph
                .get(&node)
                .map(|set| set.iter().cloned().collect())
                .unwrap_or_default();
            if next < neighbours.len() {
                let neighbour = neighbours[next].clone();
                stack[top].1 += 1;
                if visited.insert(neighbour.clone()) {
                    stack.push((neighbour, 0));
                }
            } else {
                order.push(node);
                stack.pop();
            }
        }
    }
    order
}

fn collect_components(
    reverse: &BTreeMap<String, BTreeSet<String>>,
    order: &[String],
) -> Vec<BTreeSet<String>> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut components = Vec::new();
    for node in order.iter().rev() {
        if !seen.insert(node.clone()) {
            continue;
        }
        let mut component: BTreeSet<String> = BTreeSet::from([node.clone()]);
        let mut stack = vec![node.clone()];
        while let Some(current) = stack.pop() {
            if let Some(neighbours) = reverse.get(&current) {
                for neighbour in neighbours {
                    if seen.insert(neighbour.clone()) {
                        component.insert(neighbour.clone());
                        stack.push(neighbour.clone());
                    }
                }
            }
        }
        components.push(component);
    }
    components
}

/// The strongly connected components of size above one, members and list sorted.
pub fn sccs(edges: &BTreeSet<NamedEdge>) -> Vec<BTreeSet<String>> {
    let (forward, reverse) = adjacency(edges);
    let order = dfs_order(&forward);
    let mut components: Vec<BTreeSet<String>> = collect_components(&reverse, &order)
        .into_iter()
        .filter(|component| component.len() > 1)
        .collect();
    components.sort_by_key(|component| component.iter().cloned().collect::<Vec<String>>());
    components
}

/// Cycles between packages.
pub fn crate_sccs(edges: &BTreeSet<NamedEdge>) -> Vec<BTreeSet<String>> {
    sccs(edges)
}

fn joined(module: &[String]) -> String {
    module.join("::")
}

/// Cycles between full module paths, members written with `::`.
pub fn full_sccs(edges: &BTreeSet<ModuleEdge>) -> Vec<BTreeSet<String>> {
    let named: BTreeSet<NamedEdge> = edges
        .iter()
        .map(|(from, to)| (joined(from), joined(to)))
        .collect();
    sccs(&named)
}

/// Cycles between the top-level modules of a crate.
pub fn top_level_sccs(edges: &BTreeSet<ModuleEdge>) -> Vec<BTreeSet<String>> {
    let named: BTreeSet<NamedEdge> = edges
        .iter()
        .filter_map(|(from, to)| match (from.first(), to.first()) {
            (Some(a), Some(b)) if a != b => Some((a.clone(), b.clone())),
            _ => None,
        })
        .collect();
    sccs(&named)
}

/// One error per cycle between the top-level modules of `package`.
pub fn cycle_errors(package: &str, edges: &BTreeSet<ModuleEdge>) -> Vec<String> {
    top_level_sccs(edges)
        .iter()
        .map(|component| {
            let members: Vec<&str> = component.iter().map(String::as_str).collect();
            format!(
                "cycle between top-level modules in {package}: {{{}}}",
                members.join(", ")
            )
        })
        .collect()
}

/// True when every member sits under one top-level module (an info cycle).
pub fn single_top(component: &BTreeSet<String>) -> bool {
    let tops: BTreeSet<&str> = component
        .iter()
        .map(|member| member.split("::").next().unwrap_or_default())
        .collect();
    tops.len() == 1
}
