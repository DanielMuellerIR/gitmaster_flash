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
    #[serde(default, rename = "branchIds")]
    branch_ids: Option<BTreeMap<String, String>>,
    topology: Option<crate::topology::Topology>,
    stashes: usize,
    #[serde(rename = "modules")]
    _modules: usize,
    remotes: Vec<Remote>,
    access: bool,
    unknown: bool,
}

#[derive(Serialize)]
pub struct Finding {
    pub name: String,
    pub reasons: Vec<&'static str>,
}

pub(crate) const LIMIT: u64 = 32 * 1024 * 1024;
type Result<T> = std::result::Result<T, &'static str>;

impl Inventory {
    fn open(file: &Path) -> Result<Self> {
        if !file.is_file() {
            return Err("snapshot");
        }
        let mut bytes = Vec::new();
        std::fs::File::open(file)
            .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
            .map_err(|_| "snapshot")?;
        Self::parse(&bytes)
    }
    fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() as u64 > LIMIT {
            return Err("snapshot");
        }
        let inventory: Inventory = serde_json::from_slice(bytes).map_err(|_| "snapshot")?;
        if inventory.format != "gmf.local.v1" || inventory.phase != "complete" || inventory.filtered
        {
            return Err("snapshot");
        }
        let mut names = BTreeSet::new();
        for row in &inventory.repos {
            if row.name.is_empty()
                || row.name.chars().any(|c| {
                    c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
                })
                || !names.insert(&row.name)
                || (!row.oid.is_empty() && !crate::status::oid(&row.oid))
                || row.branch_ids.as_ref().is_some_and(|ids| {
                    ids.len() != row.branches.len()
                        || row.branches.iter().any(|b| {
                            !ids.get(&b.0)
                                .is_some_and(|oid| crate::status::oid(oid) && oid.starts_with(&b.1))
                        })
                })
            {
                return Err("snapshot");
            }
        }
        Ok(inventory)
    }
    fn compare(self, right: Self) -> Result<Vec<Finding>> {
        // Keine fremden Arbeitskopien für eine Messung betreten. Ungeprüfte
        // oder gesperrte Einträge bleiben auch bei gleichen HEADs sichtbar.
        let left_paths = self
            .repos
            .iter()
            .map(|r| r.name.clone())
            .collect::<BTreeSet<_>>();
        let right_paths = right
            .repos
            .iter()
            .map(|r| r.name.clone())
            .collect::<BTreeSet<_>>();
        let outside = |t: &crate::topology::Topology, paths: &BTreeSet<String>| {
            t.worktrees.iter().any(|w| {
                w.prunable
                    || w.locked
                    || w.present != Some(true)
                    || (!w.is_current && (!w.in_scan_root || !paths.contains(&w.path)))
            })
        };
        let mut other: BTreeMap<_, _> = right
            .repos
            .into_iter()
            .map(|r| (r.name.clone(), r))
            .collect();
        let mut results = Vec::new();
        for local in &self.repos {
            let mut reasons = Vec::new();
            if let Some(row) = other.remove(&local.name) {
                if local.access
                    || row.access
                    || row.unknown
                    || local.unknown
                    || [local, &row].into_iter().any(|r| {
                        r.branches.iter().any(|b| b.3 == "unknown")
                            || r.remotes.iter().any(|m| {
                                m.error
                                    || m.endpoint_id.is_empty()
                                    || (m.checked && !crate::status::oid(&m.tip))
                            })
                            || r.branch_ids.is_none()
                            || r.topology.as_ref().is_none_or(|t| {
                                t.incomplete()
                                    || t.worktrees.iter().filter(|w| w.is_current).count() != 1
                            })
                    })
                {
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
                    if left != right
                        || matches!((&local.branch_ids,&row.branch_ids),(Some(a),Some(b)) if a!=b)
                    {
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
                    if let (Some(a), Some(b)) = (&local.topology, &row.topology) {
                        if trees(a) != trees(b)
                            || outside(a, &left_paths)
                            || outside(b, &right_paths)
                        {
                            reasons.push("worktrees");
                        }
                        if a.submodules != b.submodules
                            || a.submodules.iter().any(|m| {
                                !m.initialized
                                    || m.conflicted
                                    || m.head_oid != m.index_oid
                                    || m.index_oid.as_ref() != Some(&m.checked_out_oid)
                                    || [m.modified, m.deleted, m.untracked, m.conflicts]
                                        .iter()
                                        .any(|v| *v != 0)
                                    || !m.operation.is_empty()
                            })
                        {
                            reasons.push("modules");
                        }
                    }
                    if local.remotes.iter().zip(&row.remotes).any(|(l, r)| {
                        l.endpoint_identity_version != r.endpoint_identity_version
                            && l.endpoint_id != r.endpoint_id
                    }) {
                        reasons.push("endpoint_incomparable");
                    }
                    if local.remotes.len() != row.remotes.len()
                        || local.remotes.iter().zip(row.remotes).any(|(l, r)| {
                            (l.endpoint_identity_version == r.endpoint_identity_version
                                && l.endpoint_id != r.endpoint_id)
                                || l.tip != r.tip
                                || (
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

fn trees(t: &crate::topology::Topology) -> Vec<impl Ord + '_> {
    let mut keys = t
        .worktrees
        .iter()
        .map(|w| {
            (
                if w.is_current { "" } else { w.path.as_str() },
                &w.head_oid,
                &w.branch,
                w.bare,
                w.detached,
                w.locked,
                w.prunable,
                w.present,
                w.in_scan_root,
                w.is_current,
            )
        })
        .collect::<Vec<_>>();
    keys.sort();
    keys
}
pub fn compare_files(a: &Path, b: &Path) -> Result<Vec<Finding>> {
    Inventory::open(a)?.compare(Inventory::open(b)?)
}
impl Snapshot {
    fn inventory(&self) -> Result<Inventory> {
        Inventory::parse(&serde_json::to_vec(self).map_err(|_| "snapshot")?)
    }
    pub fn compare(&self, file: &Path) -> Result<Vec<Finding>> {
        self.inventory()?.compare(Inventory::open(file)?)
    }
    pub(crate) fn compare_bytes(&self, bytes: &[u8]) -> Result<Vec<Finding>> {
        self.inventory()?.compare(Inventory::parse(bytes)?)
    }
}
