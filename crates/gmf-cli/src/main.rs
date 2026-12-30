use clap::{Parser, ValueEnum};
use gmf_core::{Config, Remote, Repo};
use std::io::{self, IsTerminal, Write};
mod compact;
mod confirm;
mod diff;
mod legacy;
mod publication;
mod reports;
mod stashes;
mod terminal;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum View {
    All,
    Changes,
    Access,
    Publish,
    Github,
    Stash,
}

#[derive(Clone, Copy, ValueEnum)]
enum Language {
    De,
    En,
}

#[derive(Parser)]
#[command(
    name = "gmf-rs",
    group=clap::ArgGroup::new("report").args(["file_diff","stashes","inventory_stdin","diff","against","compare","topology"]).conflicts_with_all(["interactive","table","compact","github_preview","filter","view","list"]),
    version,
    after_help = "gmf-rs --classic [args] · Python compatibility / Python-Kompatibilität",
    about = "Gitmaster Flash · Local scan / Lokaler Scan · Interactive actions / Interaktive Aktionen"
)]
struct Args {
    /// Repository or parent directory / Repo oder übergeordneter Ordner
    #[arg(default_value = ".")]
    root: PathBuf,
    /// Compare a complete gmf.local.v1 file / Vollständigen Stand vergleichen
    #[arg(long,conflicts_with_all=["github_preview","interactive","compact","table","filter","view"])]
    against: Option<PathBuf>,
    /// Compare two complete local JSON files / Zwei vollständige JSON-Dateien vergleichen
    #[arg(long,num_args=2,value_names=["LEFT","RIGHT"])]
    compare: Option<Vec<PathBuf>>,
    /// Read remote scan using SSH / Per SSH lesen, gmf-rs auf der Gegenseite erforderlich
    #[arg(long, value_name = "HOST[:PATH]")]
    diff: Option<String>,
    /// Read a JSON path from stdin (SSH peer protocol)
    #[arg(long, hide = true)]
    inventory_stdin: bool,
    /// Worktrees and submodules / Arbeitskopien und Submodule
    #[arg(long)]
    topology: bool,
    /// List stashes with patches / Stashes und Dateivergleiche anzeigen
    #[arg(long)]
    stashes: bool,
    /// Preview a repository-relative path / Einzelne Datei vergleichen
    #[arg(long)]
    file_diff: Option<PathBuf>,
    #[arg(long,requires="file_diff",value_parser=["combined","staged","unstaged"])]
    diff_mode: Option<String>,
    /// Return directory to the interactive shell wrapper
    #[arg(long, hide = true)]
    cd_file: Option<PathBuf>,
    /// Machine-readable gmf.local.v1 / Maschinenlesbare Ausgabe
    #[arg(long)]
    json: bool,
    /// Print table / Tabelle anzeigen
    #[arg(long)]
    list: bool,
    /// Interactive view (default in a terminal) / Interaktive Ansicht im Terminal
    #[arg(long, short='i', conflicts_with_all=["list","json"])]
    interactive: bool,
    /// Multi-column overview / Kompakte Spaltenansicht
    #[arg(long, short='m', conflicts_with_all=["table","json"])]
    compact: bool,
    /// One row per repository / Ein Repo pro Zeile
    #[arg(long, conflicts_with = "json")]
    table: bool,
    /// Local GitHub preview, never sends / Lokale GitHub-Vorschau ohne Versand
    #[arg(long,conflicts_with_all=["interactive","table","compact"])]
    github_preview: bool,
    /// Filter by relative path / Nach relativem Pfad filtern
    #[arg(long, default_value = "")]
    filter: String,
    /// Select a view / Ansicht wählen
    #[arg(long, value_enum, default_value = "all")]
    view: View,
    /// Display language / Anzeigesprache
    #[arg(long, value_enum)]
    lang: Option<Language>,
}

fn matches_view(repo: &Repo, view: View) -> bool {
    match view {
        View::All => true,
        View::Changes => repo.changed(),
        View::Access => repo.access,
        View::Publish => repo.publish,
        View::Github => repo.remotes.iter().any(|r| r.public),
        View::Stash => repo.stashes > 0,
    }
}

fn comparison(repo: &Repo, test: impl Fn(&Remote) -> bool, public: bool, de: bool) -> String {
    let mut list = repo.remotes.iter().filter(|r| test(r));
    if repo.unknown || (repo.access && repo.remotes.is_empty()) {
        return "?".into();
    }
    let Some(remote) = list.next() else {
        return "—".into();
    };
    if list.next().is_some() || remote.error || !repo.named_branch {
        return "?".into();
    }
    if remote.missing {
        return if de { "fehlt" } else { "missing" }.into();
    }
    if public && remote.equal {
        return if de { "gleich" } else { "same" }.into();
    }
    if remote.ahead == 0 && remote.behind == 0 {
        return "=".into();
    }
    format!("↑{} ↓{}", remote.ahead, remote.behind)
}

fn state(repo: &Repo, de: bool) -> String {
    if repo.unknown {
        return "?".into();
    }
    let mut parts = Vec::new();
    if !repo.operation.is_empty() {
        parts.push(repo.operation.clone());
    }
    for (count, name) in [
        (repo.conflicts, "C"),
        (repo.modified, "M"),
        (repo.deleted, "D"),
        (repo.untracked, "U"),
        (repo.stashes, "Stash"),
    ] {
        if count > 0 {
            parts.push(format!("{name} {count}"));
        }
    }
    if parts.is_empty() {
        return if de { "sauber" } else { "clean" }.into();
    }
    parts.join(" ")
}

fn run(args: Args, de: bool, out: &mut impl Write) -> Result<bool, &'static str> {
    if let Some(files) = &args.compare {
        return reports::findings(
            gmf_core::inventory::compare_files(&files[0], &files[1])?,
            args.json,
            out,
        );
    }
    if args.stashes || args.file_diff.is_some() {
        return reports::local(&args, de, out);
    }
    let config = Config::load()?;
    let root = if args.inventory_stdin {
        gmf_core::ssh::requested_root(io::stdin().lock())?
    } else {
        args.root.clone()
    };
    let peer = args
        .diff
        .as_ref()
        .map(|t| gmf_core::ssh::Peer::parse(t, &root))
        .transpose()?;
    let mut data = gmf_core::scan(&root, &config, |_| {})?;
    if (args.json && !args.github_preview)
        || args.inventory_stdin
        || args.topology
        || args.against.is_some()
        || peer.is_some()
    {
        data.inspect_topology(&config);
    }
    if let Some(peer) = peer {
        return reports::findings(peer.compare(&data)?, args.json, out);
    }
    if let Some(file) = &args.against {
        return reports::findings(data.compare(file)?, args.json, out);
    }
    let tty = io::stdin().is_terminal() && io::stdout().is_terminal();
    if args.interactive && !tty {
        return Err("terminal");
    }
    if tty
        && !args.list
        && !args.json
        && !args.github_preview
        && !args.topology
        && !args.inventory_stdin
    {
        let compact = args.compact || (!args.table && data.repos.len() > config.compact_from);
        return terminal::run(args, data, de, compact)
            .map(|_| false)
            .map_err(|_| "terminal");
    }
    let needle = args.filter.to_lowercase();
    data.repos
        .retain(|r| matches_view(r, args.view) && r.name.to_lowercase().contains(&needle));
    if args.github_preview {
        return publication::print(&data, de, args.json, out);
    } else if args.json || args.inventory_stdin {
        if args.filter.is_empty() && args.view == View::All {
            serde_json::to_writer(&mut *out, &data).map_err(|_| "output")?;
        } else {
            let mut value = serde_json::to_value(&data).map_err(|_| "output")?;
            value["filtered"] = true.into();
            serde_json::to_writer(&mut *out, &value).map_err(|_| "output")?;
        }
        writeln!(out).map_err(|_| "output")?;
    } else if args.topology {
        for row in &data.repos {
            writeln!(out, "{}", row.name).map_err(|_| "output")?;
            if let Some(t) = &row.topology {
                let (trees, modules) = t.summary(de);
                for (title, rows) in [
                    ("Worktree", trees),
                    (if de { "Submodul" } else { "Submodule" }, modules),
                ] {
                    for (path, detail) in rows {
                        writeln!(out, "  {title}  {path}  {detail}").map_err(|_| "output")?;
                    }
                }
            } else {
                writeln!(out, "  ?").map_err(|_| "output")?;
            }
        }
    } else if args.compact {
        let width = if tty {
            crossterm::terminal::size().map_or(80, |size| usize::from(size.0))
        } else {
            80
        };
        compact::print(&data.repos, width, out).map_err(|_| "output")?;
    } else {
        let local = if de { "Lokal" } else { "Local" };
        let mut rows = vec![[
            "Repository".into(),
            "Branch".into(),
            local.into(),
            "Sync".into(),
            "GitHub".into(),
        ]];
        for r in &data.repos {
            rows.push([
                format!("{}{}", if r.access { "! " } else { "" }, r.name),
                r.branch.clone(),
                state(r, de),
                comparison(r, |m| m.sync, false, de),
                comparison(r, |m| m.public, true, de),
            ]);
        }
        let widths: [usize; 5] = std::array::from_fn(|i| {
            rows.iter()
                .map(|r| r[i].chars().count())
                .max()
                .unwrap_or_default()
        });
        for row in rows {
            for (index, cell) in row.iter().enumerate() {
                if index == 4 {
                    writeln!(out, "{cell}")
                } else {
                    write!(out, "{cell:<width$}  ", width = widths[index])
                }
                .map_err(|_| "output")?;
            }
        }
        writeln!(
            out,
            "\n{} Repos · {local} {} ms · {} {} ms",
            data.repos.len(),
            data.local_ms,
            if de { "Gesamt" } else { "Total" },
            data.elapsed_ms
        )
        .map_err(|_| "output")?;
        if data.repos.iter().any(|r| r.access) {
            writeln!(
                out,
                "{}",
                if de {
                    "! Prüfung unvollständig"
                } else {
                    "! Inspection incomplete"
                }
            )
            .map_err(|_| "output")?;
        }
    }
    // Das SSH-Protokoll kennt nur einen erfolgreichen Transport. Messfehler
    // bleiben pro Repo im JSON und werden vom Vergleich als Hinweis gemeldet.
    Ok(!args.inventory_stdin && data.repos.iter().any(|r| r.access))
}

fn main() -> ExitCode {
    let mut raw = std::env::args_os().skip(1);
    if raw.next().as_deref() == Some(std::ffi::OsStr::new("--classic")) {
        return legacy::run(raw);
    }
    let args = Args::parse();
    let de = args.lang.map_or_else(
        || std::env::var("LANG").is_ok_and(|s| s.starts_with("de")),
        |l| matches!(l, Language::De),
    );
    match run(args, de, &mut io::stdout()) {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::FAILURE,
        Err(kind) => {
            let error = match (kind, de) {
                ("ssh", true) => {
                    "SSH-Vergleich fehlgeschlagen. Hostschlüssel, Anmeldung und gmf-rs im entfernten Suchpfad prüfen."
                }
                ("ssh", false) => {
                    "SSH comparison failed. Check host key, login and gmf-rs on the remote PATH."
                }
                ("target", true) => "SSH-Ziel als [Benutzer@]Host[:Ordner] angeben.",
                ("target", false) => "Specify SSH target as [user@]host[:folder].",
                ("path" | "selection" | "diff" | "large", true) => {
                    "Dateipfad ungültig oder Vorschau nicht verfügbar."
                }
                ("path" | "selection" | "diff" | "large", false) => {
                    "Invalid file path or preview unavailable."
                }
                ("snapshot", true) => "Kein lesbarer, vollständiger gmf.local.v1-Stand.",
                ("snapshot", false) => "Expected a complete gmf.local.v1 snapshot.",
                ("terminal", true) => "Interaktives Terminal nicht verfügbar.",
                ("terminal", false) => "Interactive terminal unavailable.",
                ("config", true) => "Konfiguration nicht lesbar oder ungültig.",
                ("config", false) => "Cannot read configuration or invalid configuration.",
                ("output", true) => "Ausgabe fehlgeschlagen.",
                ("output", false) => "Cannot write output.",
                (_, true) => "Ordner nicht vollständig lesbar.",
                (_, false) => "Cannot read the directory tree.",
            };
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
