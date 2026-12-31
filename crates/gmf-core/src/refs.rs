//! Nur lokal gespeicherte Tracking-Refs. URLs bleiben in diesem Modul.
use super::{Config, Git, Remote, Repo, display, status};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Target {
    fetch: Vec<String>,
    push: Vec<String>,
    specs: Vec<String>,
    unusual: bool,
}

pub(crate) fn github_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "github.com" || host.ends_with(".github.com")
}

fn remote_url(raw: &str) -> Option<url::Url> {
    // SCP-Schreibweise nur bei einem Host vor dem ersten Schrägstrich.
    let parsed = if raw.contains("://") {
        url::Url::parse(raw)
    } else if let Some((host, path)) = raw.split_once(':')
        && host.len() > 1
        && !host.contains(['/', '\\'])
    {
        url::Url::parse(&format!("ssh://{host}/{path}"))
    } else {
        return None;
    };
    parsed
        .ok()
        .filter(|url| matches!(url.scheme(), "ssh" | "git" | "https" | "http"))
}

// Keine Zugangsdaten, Suchparameter oder Adressen in den Bericht übernehmen.
fn endpoint_id(raw: &str) -> String {
    use sha2::{Digest, Sha256};
    let Some(url) = remote_url(raw) else {
        return String::new();
    };
    let host = url
        .host_str()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let path = url.path().trim_end_matches('/');
    let github = github_host(&host);
    // Auf privaten Hosts können relative SCP-Pfade und absolute SSH-Pfade,
    // Großschreibung, .git-Endungen und Protokolle verschiedene Repos bezeichnen.
    let path = if github {
        path.strip_suffix(".git")
            .unwrap_or(path)
            .to_ascii_lowercase()
    } else {
        path.to_owned()
    };
    let kind = if github {
        "github"
    } else if !raw.contains("://") {
        "scp"
    } else {
        url.scheme()
    };
    let port = url.port().map_or_else(String::new, |v| v.to_string());
    // Auf privaten SSH-/SCP-Zielen können relative Pfade je Benutzerkonto auf
    // unterschiedliche Heimatverzeichnisse zeigen; das Konto fließt nur gehasht ein.
    let authority = if !github && matches!(kind, "scp" | "ssh") && !url.username().is_empty() {
        format!("{}@{host}", url.username())
    } else {
        host
    };
    crate::topology::path_key(&Sha256::digest(format!("{kind}:{authority}:{port}/{path}")))
}

pub(crate) fn endpoint(raw: &str) -> (String, String) {
    let Some(url) = remote_url(raw) else {
        return Default::default();
    };
    let host = url
        .host_str()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let path = url.path().trim_matches('/');
    let path = path
        .strip_suffix(".git")
        .unwrap_or(path)
        .to_ascii_lowercase();
    (host, path)
}

pub(crate) fn settings(git: &Git) -> Result<Vec<u8>, ()> {
    let (code, output) = git.run(&["config", "--null", "--get-regexp", r"^(remote\..*\.(url|pushurl|fetch|mirror|uploadpack|receivepack)|url\..*\.(insteadof|pushinsteadof))$"])?;
    match code {
        0 | 1 => Ok(output),
        _ => Err(()),
    }
}

fn targets(raw: &[u8]) -> Result<BTreeMap<String, Target>, ()> {
    let mut entries = BTreeMap::<String, Target>::new();
    let mut rewrites = false;
    for record in std::str::from_utf8(raw)
        .map_err(|_| ())?
        .split_terminator('\0')
    {
        let (key, value) = record.split_once('\n').ok_or(())?;
        if key.starts_with("url.") {
            rewrites = true;
            continue;
        }
        let (name, field) = key
            .strip_prefix("remote.")
            .and_then(|s| s.rsplit_once('.'))
            .ok_or(())?;
        let target = entries.entry(name.into()).or_default();
        match field {
            "url" => target.fetch.push(value.into()),
            "pushurl" => target.push.push(value.into()),
            "fetch" => target.specs.push(value.into()),
            _ => target.unusual = true,
        }
    }
    // Bei URL-Umschreibungen ist die tatsächliche Zuordnung nicht gesichert.
    if rewrites {
        for target in entries.values_mut() {
            target.unusual = true;
        }
    }
    Ok(entries)
}

fn matches_host(target: &Target, cfg: &Config) -> bool {
    target.fetch.iter().chain(&target.push).any(|s| {
        let host = endpoint(s).0;
        !host.is_empty()
            && cfg
                .sync_remote_hosts
                .iter()
                .any(|h| h.trim().trim_end_matches('.').eq_ignore_ascii_case(&host))
    })
}

const REFS: &[&str] = &[
    "for-each-ref",
    "--format=%(refname)%00%(objectname)%00%(symref)%00%(committerdate:short)%00%(HEAD)",
    "refs/heads/",
    "refs/remotes/",
];

pub fn inspect(git: &Git, repo: &mut Repo) -> Result<(), ()> {
    if repo.grafts {
        return Err(());
    }
    let config = settings(git)?;
    let entries = targets(&config)?;
    let sync = git
        .config
        .sync_remote_names
        .iter()
        .find(|k| entries.contains_key(*k))
        .or_else(|| {
            entries
                .iter()
                .find(|(_, v)| matches_host(v, git.config))
                .map(|(k, _)| k)
        });
    let raw = git.run_git(REFS)?;
    let mut refs = BTreeMap::new();
    let mut local_ids = BTreeMap::new();
    let mut head_matches = !repo.named_branch;
    for line in raw.split(|&b| b == b'\n').filter(|s| !s.is_empty()) {
        let values = line.split(|&b| b == 0).collect::<Vec<_>>();
        let [name, id, symbolic, date, current] = values.as_slice() else {
            return Err(());
        };
        let id = std::str::from_utf8(id).map_err(|_| ())?;
        if !status::oid(id) {
            return Err(());
        }
        if let Some(local) = name.strip_prefix(b"refs/heads/") {
            let branch = display(local);
            local_ids.insert(branch.clone(), id);
            repo.branch_ids.insert(branch.clone(), id.into());
            if *current == b"*" {
                head_matches = branch == repo.branch && id == repo.oid;
            }
            repo.branches
                .push((branch, id[..8].into(), display(date), "unknown"));
        } else {
            refs.insert(display(name), (id, !symbolic.is_empty()));
        }
    }
    if !head_matches {
        return Err(());
    }
    repo.branches.sort_by_key(|b| b.0 != repo.branch);
    for (name, target) in &entries {
        let public = target
            .fetch
            .iter()
            .chain(&target.push)
            .any(|s| github_host(&endpoint(s).0));
        let mut r = Remote {
            name: display(name.as_bytes()),
            endpoint_identity_version: 2,
            endpoint_id: target
                .fetch
                .first()
                .map_or_else(String::new, |raw| endpoint_id(raw)),
            sync: sync == Some(name),
            public,
            ..Remote::default()
        };
        let spec = format!("refs/heads/*:refs/remotes/{name}/*");
        if target.unusual
            || target.fetch.len() != 1
            || (!target.push.is_empty() && target.push != target.fetch)
            || target.specs.len() != 1
            || target.specs[0]
                .strip_prefix('+')
                .unwrap_or(&target.specs[0])
                != spec
        {
            r.error = true;
        } else if repo.named_branch {
            match refs.get(&format!("refs/remotes/{}/{}", r.name, repo.branch)) {
                None => r.missing = true,
                Some((_, true)) => r.error = true,
                Some((id, false)) => {
                    let key = endpoint(&target.fetch[0]).1;
                    // Bei einem Teilfehler keine scheinbar gültigen Abstände ausgeben.
                    let mut measured = r.clone();
                    if compare(git, &repo.oid, id, &key, &mut measured).is_ok() {
                        measured.checked = true;
                        measured.tip = id.to_string();
                        if public {
                            repo.destination = super::publication::Destination::parse(
                                &target.fetch[0],
                                name,
                                id,
                                &target.specs[0],
                                !target.push.is_empty(),
                            );
                        }
                        measured.destination = if public {
                            repo.destination.clone()
                        } else {
                            super::publication::Destination::server(
                                &target.fetch[0],
                                name,
                                id,
                                &target.specs[0],
                                !target.push.is_empty(),
                            )
                        };
                        r = measured;
                    } else {
                        r.error = true;
                    }
                }
            }
        }
        repo.remotes.push(r);
    }
    coverage(git, repo, &local_ids, &refs)?;
    // Kein Ergebnis für eine inzwischen gewechselte Zuordnung ausliefern.
    if git.run_git(REFS)? != raw || settings(git)? != config {
        return Err(());
    }
    Ok(())
}

fn compare(git: &Git, head: &str, remote: &str, key: &str, result: &mut Remote) -> Result<(), ()> {
    if head == remote {
        result.equal = result.public;
        return Ok(());
    }
    if git
        .run_git(&["rev-parse", "--is-shallow-repository"])?
        .trim_ascii()
        != b"false"
    {
        return Err(());
    }
    let range = format!("{head}...{remote}");
    let out = git.run_git(&["rev-list", "--left-right", "--count", &range])?;
    let (a, b) = std::str::from_utf8(&out)
        .map_err(|_| ())?
        .trim()
        .split_once('\t')
        .ok_or(())?;
    result.ahead = a.parse().map_err(|_| ())?;
    result.behind = b.parse().map_err(|_| ())?;
    result.history = result.public;
    if result.public {
        let mut rules = git
            .config
            .publication_excludes
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(key));
        let paths = rules.next().map(|(_, v)| v.as_slice()).unwrap_or_default();
        if rules.next().is_some()
            || paths
                .iter()
                .any(|p| p.split('/').any(|s| matches!(s, "" | "." | "..")))
        {
            return Err(());
        }
        result.exclusions = paths.len();
        let excludes: Vec<_> = paths
            .iter()
            .map(|p| format!(":(top,exclude,literal){p}"))
            .collect();
        let mut args = vec![
            "diff",
            "--quiet",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=none",
            head,
            remote,
            "--",
            ".",
        ];
        args.extend(excludes.iter().map(String::as_str));
        match git.run(&args)?.0 {
            0 => result.equal = true,
            1 => result.different = true,
            _ => return Err(()),
        }
    }
    Ok(())
}

// Nur direkte Tracking-Refs zählen. Die Sammelabfrage ist bei vielen
// lokalen Zweigen günstiger als ein rev-list pro unterschiedlicher Spitze.
fn coverage(
    git: &Git,
    repo: &mut Repo,
    local: &BTreeMap<String, &str>,
    refs: &BTreeMap<String, (&str, bool)>,
) -> Result<(), ()> {
    let remote: BTreeSet<_> = refs
        .values()
        .filter_map(|(id, symbolic)| (!symbolic).then_some(*id))
        .collect();
    let mut covered = remote.clone();
    let missing = local
        .values()
        .copied()
        .filter(|id| !covered.contains(id))
        .collect::<BTreeSet<_>>();
    if missing.len() > remote.len() {
        for id in &remote {
            let out = git.run_git(&[
                "for-each-ref",
                "--format=%(objectname)",
                "--merged",
                id,
                "refs/heads/",
            ])?;
            for line in out.split(|b| *b == b'\n') {
                if let Some((_, oid)) = local.iter().find(|(_, oid)| oid.as_bytes() == line) {
                    covered.insert(*oid);
                }
            }
            if missing.is_subset(&covered) {
                break;
            }
        }
    }
    let mut counts = BTreeMap::new();
    let mut shallow = None;
    for (name, _, _, coverage) in &mut repo.branches {
        let id = local[name];
        if covered.contains(id) {
            *coverage = "covered";
            repo.uncovered_commits.insert(name.clone(), 0);
            continue;
        }
        let count = if let Some(value) = counts.get(id) {
            *value
        } else {
            let mut args = vec!["rev-list", "--count", id];
            if !remote.is_empty() {
                args.push("--not");
                args.extend(remote.iter().copied())
            }
            let raw = git.run_git(&args)?;
            let n = std::str::from_utf8(raw.trim_ascii())
                .map_err(|_| ())?
                .parse::<usize>()
                .map_err(|_| ())?;
            counts.insert(id, n);
            n
        };
        if count > 0 && shallow.is_none() {
            shallow = Some(
                match git
                    .run_git(&["rev-parse", "--is-shallow-repository"])?
                    .trim_ascii()
                {
                    b"false" => false,
                    b"true" => true,
                    _ => return Err(()),
                },
            );
        }
        *coverage = if count == 0 {
            "covered"
        } else if shallow == Some(true) {
            "unknown"
        } else {
            "uncovered"
        };
        if *coverage != "unknown" {
            repo.uncovered_commits.insert(name.clone(), count);
        }
        if *coverage != "covered" && name != &repo.branch {
            repo.other_branches += 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_scp_endpoint_ids_distinguish_user_accounts() {
        assert_eq!(
            endpoint_id("alice@server:repo.git"),
            endpoint_id("alice@server:repo.git")
        );
        assert_ne!(
            endpoint_id("alice@server:repo.git"),
            endpoint_id("bob@server:repo.git")
        );
        assert_ne!(
            endpoint_id("ssh://alice@server/repo.git"),
            endpoint_id("ssh://bob@server/repo.git")
        );
        assert_eq!(
            endpoint_id("git@github.com:Example/Repo.git"),
            endpoint_id("https://github.com/example/repo")
        );
    }
}
