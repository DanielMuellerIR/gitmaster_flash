//! Rechnervergleich ohne Netzwerk. Eingelesene Namen dienen ausschließlich
//! dem Vergleich. Sie werden weder als Pfade geöffnet noch an Git übergeben.
use super::{Remote, Snapshot};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::Path;

#[derive(Deserialize)]
struct Inventory {
    format: String,
    phase: String,
    repos: Vec<Row>,
    #[serde(default)]
    filtered: bool,
}
#[derive(Deserialize)]
struct Row {
    name: String,
    branch: String,
    oid: String,
    operation: String,
    files: Vec<(char, String)>,
    branches: Vec<(String, String, String, String)>,
    stashes: usize,
    modules: usize,
    remotes: Vec<Remote>,
    access: bool,
    unknown: bool,
}

#[derive(Serialize)]
pub struct Finding {
    pub name: String,
    pub reasons: Vec<&'static str>,
}

impl Snapshot {
    pub fn compare(&self, file: &Path) -> Result<Vec<Finding>, &'static str> {
        const LIMIT: u64 = 32 * 1024 * 1024;
        if !file.is_file() {
            return Err("snapshot");
        }
        let mut bytes = Vec::new();
        std::fs::File::open(file)
            .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
            .map_err(|_| "snapshot")?;
        if bytes.len() as u64 > LIMIT {
            return Err("snapshot");
        }
        let inventory: Inventory = serde_json::from_slice(&bytes).map_err(|_| "snapshot")?;
        if inventory.format != "gmf.local.v1"
            || inventory.phase != "complete"
            || inventory.filtered
            || self.phase != "complete"
        {
            return Err("snapshot");
        }
        let mut other = BTreeMap::new();
        for row in inventory.repos {
            if row.name.is_empty()
                || row.name.chars().any(|c| {
                    c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
                })
                || other.insert(row.name.clone(), row).is_some()
            {
                return Err("snapshot");
            }
        }
        let mut results = Vec::new();
        for local in &self.repos {
            let mut reasons = Vec::new();
            if let Some(row) = other.remove(&local.name) {
                if local.access || row.access || row.unknown || local.unknown {
                    reasons.push("unknown");
                } else {
                    if local.branch != row.branch || local.oid != row.oid {
                        reasons.push("head")
                    }
                    let left = local
                        .branches
                        .iter()
                        .map(|b| (&b.0, &b.1))
                        .collect::<BTreeSet<_>>();
                    let right = row
                        .branches
                        .iter()
                        .map(|b| (&b.0, &b.1))
                        .collect::<BTreeSet<_>>();
                    if left != right {
                        reasons.push("branches")
                    }
                    if local.files != row.files
                        || local.operation != row.operation
                        || !local.files.is_empty()
                        || !local.operation.is_empty()
                    {
                        reasons.push("work")
                    }
                    if local.stashes > 0 || row.stashes > 0 {
                        reasons.push("stashes")
                    }
                    if local.modules > 0 || row.modules > 0 {
                        reasons.push("modules")
                    }
                    if local.remotes.len() != row.remotes.len()
                        || local.remotes.iter().zip(row.remotes).any(|(l, r)| {
                            (
                                l.name.as_str(),
                                l.sync,
                                l.public,
                                l.ahead,
                                l.behind,
                                l.checked,
                                l.missing,
                                l.equal,
                                l.history,
                                l.different,
                                l.exclusions,
                            ) != (
                                r.name.as_str(),
                                r.sync,
                                r.public,
                                r.ahead,
                                r.behind,
                                r.checked,
                                r.missing,
                                r.equal,
                                r.history,
                                r.different,
                                r.exclusions,
                            )
                        })
                    {
                        reasons.push("remotes")
                    } else if local
                        .remotes
                        .iter()
                        .any(|m| m.sync && (m.ahead > 0 || m.behind > 0))
                    {
                        reasons.push("sync")
                    }
                }
            } else {
                reasons.push("here")
            }
            if !reasons.is_empty() {
                results.push(Finding {
                    name: local.name.clone(),
                    reasons,
                })
            }
        }
        results.extend(other.into_keys().map(|name| Finding {
            name,
            reasons: vec!["there"],
        }));
        Ok(results)
    }
}
