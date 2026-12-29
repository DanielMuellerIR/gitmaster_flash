//! Netzwerkkommandos laufen im eigenen Bare-Repo. Nur die Objektdatenbank
//! der Arbeitskopie ist als lesbare Alternative eingebunden.
use super::{Config, Git, Result, Ticket};
use crate::git::{Transport, WriteTarget};
use std::fs;
use std::sync::atomic::AtomicBool;

struct Session<'a> {
    cancelled: &'a AtomicBool,
    work: tempfile::TempDir,
    helper: String,
    protocol: &'static str,
    url: String,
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
        fs::write(info.join("alternates"), objects).map_err(|_| "scratch")?;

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
            if session.url.starts_with("https://github.com/") {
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
                "https://github.com/",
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
            }),
        )
    }

    fn fetch(&self, ticket: &Ticket) -> Result<()> {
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
        if remote.trim_ascii() != ticket.destination.base.as_bytes() {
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
    if update_tracking(ticket, &session).is_err() {
        return Ok("sentStale");
    }
    Ok("sent")
}

fn update_tracking(ticket: &Ticket, session: &Session) -> Result<()> {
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
    update(&ticket.head, &ticket.destination.base)?;
    if crate::refs::settings(&git).as_ref() != Ok(&before) {
        let _ = update(&ticket.destination.base, &ticket.head);
        return Err("changed");
    }
    Ok(())
}
