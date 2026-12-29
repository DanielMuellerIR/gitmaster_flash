//! Netzwerkkommandos laufen im eigenen Bare-Repo. Nur die Objektdatenbank
//! der Arbeitskopie ist als lesbare Alternative eingebunden.
use super::{Config, Git, Purpose, Result, Ticket};
use crate::git::{Transport, WriteTarget};
use std::fs;
use std::sync::atomic::AtomicBool;

struct Session<'a> {
    cancelled: &'a AtomicBool,
    work: tempfile::TempDir,
    helper: String,
    protocol: &'static str,
    url: String,
    objects: Option<std::path::PathBuf>,
    config: Config,
}

impl<'a> Session<'a> {
    fn open(ticket: &Ticket, config: Config, cancelled: &'a AtomicBool) -> Result<Self> {
        ticket.validate(&config)?;
        let work = tempfile::tempdir().map_err(|_| "scratch")?;
        let root = work.path();
        fs::create_dir(root.join("disabled")).map_err(|_| "scratch")?;
        fs::write(root.join("disabled/empty.conf"), b"").map_err(|_| "scratch")?;
        let mut session = Self {
            cancelled,
            work,
            helper: String::new(),
            protocol: "",
            url: ticket.destination.url.clone(),
            objects: None,
            config,
        };
        let format = match ticket.head.len() {
            40 => "--object-format=sha1",
            64 => "--object-format=sha256",
            _ => return Err("unsupported"),
        };
        session
            .execute(&["init", "--bare", "--quiet", "--template=", format])
            .map_err(|_| "scratch")?;
        let objects = ticket.path.join(".git/objects");
        // Beim expliziten Fetch die Objektdateien sofort im Ziel ablegen.
        // Der isolierte Git-Prozess sieht keine Schreibrechte für dessen Refs.
        if ticket.purpose == Purpose::Fetch {
            session.objects = Some(objects.clone());
        }
        #[cfg(unix)]
        let objects = objects.as_os_str().as_encoded_bytes();
        #[cfg(windows)]
        let normalized = objects
            .to_str()
            .ok_or("unsupported")?
            .trim_start_matches(r"\\?\")
            .replace('\\', "/");
        #[cfg(windows)]
        let objects = normalized.as_bytes();
        if objects.iter().any(|b| matches!(*b, b'\n' | b'\r')) {
            return Err("unsupported");
        }
        let info = session.work.path().join("objects/info");
        fs::create_dir_all(&info).map_err(|_| "scratch")?;
        if session.objects.is_none() {
            fs::write(info.join("alternates"), objects).map_err(|_| "scratch")?;
        }

        #[cfg(test)]
        if let Some(test_repo) = &ticket.test_remote {
            session.protocol = "file";
            session.url = test_repo.to_str().unwrap().into();
            Ok(session)
        } else {
            Err("target")
        }
        #[cfg(not(test))]
        {
            if session.url.starts_with("https://") {
                session.protocol = "https";
                session.helper = session.credential_helper();
            } else {
                session.protocol = "ssh";
            }
            Ok(session)
        }
    }

    #[cfg(not(test))]
    fn credential_helper(&self) -> String {
        // Keine Shell-Fragmente, Passwörter oder Argumente aus Config-Werten
        // übernehmen. Die Abfrage erfolgt außerhalb der Arbeitskopie.
        let git = Git {
            path: self.work.path(),
            config: &self.config,
            cancelled: self.cancelled,
        };
        for level in ["--global", "--system"] {
            if let Ok(result) = git.run_git(&[
                "config",
                level,
                "--includes",
                "--get-urlmatch",
                "credential.helper",
                &self.url,
            ]) {
                return match result.trim_ascii() {
                    b"osxkeychain" | b"manager" | b"manager-core" | b"wincred" | b"libsecret"
                    | b"cache" | b"store" => {
                        String::from_utf8_lossy(result.trim_ascii()).into_owned()
                    }
                    _ => String::new(),
                };
            }
        }
        String::new()
    }

    fn execute(&self, args: &[&str]) -> Result<Vec<u8>> {
        let git = Git {
            path: self.work.path(),
            config: &self.config,
            cancelled: self.cancelled,
        };
        let hooks = self.work.path().join("disabled");
        git.run_git_logged(
            args,
            WriteTarget::Transport(&Transport {
                protocol: self.protocol,
                helper: &self.helper,
                hooks: &hooks,
                objects: self.objects.as_deref(),
            }),
        )
    }

    fn read_tip(&self, ticket: &Ticket) -> Result<String> {
        // Ohne eigene Refs könnte Git beim Abruf trotz der verfügbaren
        // Objektdatenbank die gesamte Historie nochmals herunterladen.
        self.execute(&["update-ref", "refs/gmf/base", &ticket.destination.base])?;
        self.execute(&["update-ref", "refs/gmf/head", &ticket.head])?;
        let spec = format!("{}:refs/gmf/current", ticket.reference());
        self.execute(&[
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-recurse-submodules",
            "--no-write-fetch-head",
            "--no-auto-maintenance",
            "--refmap=",
            "--",
            &self.url,
            &spec,
        ])
        .map_err(|_| "fetch")?;
        let remote = self
            .execute(&["rev-parse", "--verify", "refs/gmf/current"])
            .map_err(|_| "fetch")?;
        let oid = std::str::from_utf8(remote.trim_ascii()).map_err(|_| "fetch")?;
        if !crate::status::oid(oid) {
            return Err("fetch");
        }
        Ok(oid.to_owned())
    }
    fn fetch(&self, ticket: &Ticket) -> Result<()> {
        if self.read_tip(ticket)? != ticket.destination.base {
            return Err("changed");
        }
        // Die Lease alleine würde auch eine Umschreibung der Historie erlauben.
        self.execute(&[
            "merge-base",
            "--is-ancestor",
            &ticket.destination.base,
            &ticket.head,
        ])
        .map_err(|_| "behind")?;
        Ok(())
    }
}

pub(super) fn verify(ticket: &Ticket, cancelled: &AtomicBool) -> Result<()> {
    let session = Session::open(ticket, Config::load()?, cancelled)?;
    session.fetch(ticket)?;
    ticket.validate(&Config::load()?)
}

pub(super) fn publish(ticket: &Ticket) -> Result<&'static str> {
    // Nach der Bestätigung würde ein Abbruch einen unklaren Serverstand hinterlassen.
    let uninterrupted = AtomicBool::new(false);
    let session = Session::open(ticket, Config::load()?, &uninterrupted)?;
    session.fetch(ticket)?;
    ticket.validate(&Config::load()?)?;
    let reference = ticket.reference();
    let lease = format!("--force-with-lease={reference}:{}", ticket.destination.base);
    let refspec = format!("{}:{reference}", ticket.head);
    let output = session
        .execute(&[
            "push",
            "--porcelain",
            "--no-follow-tags",
            "--no-signed",
            "--recurse-submodules=no",
            &lease,
            "--",
            &session.url,
            &refspec,
        ])
        .map_err(|_| "uncertain")?;
    let prefix = format!(" \t{refspec}\t");
    if !output
        .split(|&b| b == b'\n')
        .any(|line| line.starts_with(prefix.as_bytes()))
    {
        return Err("uncertain");
    }

    // Nach belegtem Erfolg nur den unveränderten direkten Tracking-Ref nachziehen.
    // Eine fehlgeschlagene Nachführung ist kein Anlass, erneut zu pushen.
    if update_tracking(ticket, &session, &ticket.head).is_err() {
        return Ok("sentStale");
    }
    Ok("sent")
}

fn update_tracking(ticket: &Ticket, session: &Session, tip: &str) -> Result<()> {
    let git = Git {
        path: &ticket.path,
        config: &session.config,
        cancelled: &AtomicBool::new(false),
    };
    let tracking = ticket.tracking();
    let hooks = session.work.path().join("disabled");
    let local = Transport {
        protocol: "",
        helper: "",
        hooks: &hooks,
        objects: None,
    };
    let update = |new: &str, old: &str| {
        git.run_git_logged(
            &["update-ref", "--no-deref", &tracking, new, old],
            WriteTarget::Transport(&local),
        )
    };
    let before = crate::refs::settings(&git).map_err(|_| "changed")?;
    ticket.validate(&session.config)?;
    if crate::refs::settings(&git).as_ref() != Ok(&before) {
        return Err("changed");
    }
    update(tip, &ticket.destination.base)?;
    if crate::refs::settings(&git).as_ref() != Ok(&before) {
        let _ = update(&ticket.destination.base, tip);
        return Err("changed");
    }
    Ok(())
}

pub(super) fn refresh(ticket: &Ticket) -> Result<&'static str> {
    let flag = AtomicBool::new(false);
    let session = Session::open(ticket, Config::load()?, &flag)?;
    let next = session.read_tip(ticket)?;
    ticket.validate(&Config::load()?)?;
    if next == ticket.destination.base {
        return Ok("current");
    }
    // Eine umgeschriebene entfernte Historie nicht still übernehmen.
    session
        .execute(&[
            "merge-base",
            "--is-ancestor",
            &ticket.destination.base,
            &next,
        ])
        .map_err(|_| "behind")?;
    update_tracking(ticket, &session, &next).map_err(|_| "uncertain")?;
    Ok("fetched")
}

pub(super) fn pull(ticket: &Ticket) -> Result<&'static str> {
    let flag = AtomicBool::new(false);
    let session = Session::open(ticket, Config::load()?, &flag)?;
    if session.read_tip(ticket)? != ticket.destination.base {
        return Err("changed");
    }
    let cfg = Config::load()?;
    let git = Git {
        path: &ticket.path,
        config: &cfg,
        cancelled: &flag,
    };
    // Den aktuellen Branch gegen Wechsel sperren. read-tree führt nur
    // den Zwei-Baum-Abgleich für den bereits geprüften Fast-Forward aus.
    // Es folgt keinem HEAD und schützt kollidierende unversionierte Dateien.
    let hooks = session.work.path().join("disabled");
    let option = format!("core.hooksPath={}", hooks.to_str().ok_or("unsupported")?);
    let lock = ticket.path.join(".git/HEAD.lock");
    let guard = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock)
        .map_err(|_| "locked")?;
    let local = |args: &[&str]| {
        git.run_git_logged(
            args,
            WriteTarget::Local {
                index: None,
                input: &[],
            },
        )
    };
    let checkout: Result<()> = (|| {
        ticket.validate(&cfg)?;
        git.run_git(&[
            "merge-base",
            "--is-ancestor",
            &ticket.head,
            &ticket.destination.base,
        ])
        .map_err(|_| "changed")?;
        local(&[
            "-c",
            &option,
            "-c",
            "submodule.recurse=false",
            "read-tree",
            "-u",
            "-m",
            &ticket.head,
            &ticket.destination.base,
        ])
        .map_err(|_| "uncertain")?;
        git.run_git(&[
            "diff-index",
            "--quiet",
            "--cached",
            "--no-ext-diff",
            "--no-textconv",
            &ticket.destination.base,
            "--",
        ])
        .map_err(|_| "uncertain")?;
        Ok(())
    })();
    drop(guard);
    fs::remove_file(lock).map_err(|_| "uncertain")?;
    checkout?;
    // Git benötigt HEAD.lock für das Reflog. Auch während dieser Übergabe
    // niemals einen inzwischen ausgecheckten anderen Branch bewegen.
    local(&[
        "-c",
        &option,
        "update-ref",
        "--no-deref",
        "-m",
        "pull: fast-forward",
        &ticket.reference(),
        &ticket.destination.base,
        &ticket.head,
    ])
    .map_err(|_| "uncertain")?;
    if git
        .run_git(&["symbolic-ref", "-q", "HEAD"])
        .map_err(|_| "uncertain")?
        .trim_ascii()
        != ticket.reference().as_bytes()
        || git
            .run_git(&["rev-parse", "HEAD"])
            .map_err(|_| "uncertain")?
            .trim_ascii()
            != ticket.destination.base.as_bytes()
    {
        return Err("uncertain");
    }
    Ok("pulled")
}
