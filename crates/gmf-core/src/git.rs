//! Nicht interaktive Git-Aufrufe. Nur der isolierte Transport darf ein Protokoll freigeben.
use super::Config;
use std::io::{self, Read, Seek, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use wait_timeout::ChildExt;

const LIMIT: u64 = 32 * 1024 * 1024;
pub(crate) struct Transport<'a> {
    pub protocol: &'a str,
    pub helper: &'a str,
    pub hooks: &'a Path,
    pub objects: Option<&'a Path>,
}
pub(crate) enum WriteTarget<'a> {
    Transport(&'a Transport<'a>),
    Local {
        index: Option<&'a Path>,
        input: &'a [u8],
    },
}

pub(crate) struct Git<'a> {
    pub path: &'a Path,
    pub config: &'a Config,
    pub cancelled: &'a AtomicBool,
}

pub(crate) fn clear_git_context(cmd: &mut Command) {
    // Insbesondere bei einem Start aus einem Git-Hook darf kein fremder Index wirken.
    for (key, _) in std::env::vars_os() {
        if key
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("GIT_")
            && !matches!(
                key.to_str(),
                Some("GIT_CONFIG_NOSYSTEM" | "GIT_CONFIG_GLOBAL" | "GIT_CONFIG_SYSTEM")
            )
        {
            cmd.env_remove(key);
        }
    }
}

impl Git<'_> {
    pub fn run_git(&self, args: &[&str]) -> Result<Vec<u8>, ()> {
        let (code, out) = self.run(args)?;
        if code == 0 { Ok(out) } else { Err(()) }
    }

    pub fn run(&self, args: &[&str]) -> Result<(i32, Vec<u8>), ()> {
        self.command(args, None).map_err(|_| ())
    }

    pub fn command(
        &self,
        args: &[&str],
        file: Option<&std::ffi::OsStr>,
    ) -> Result<(i32, Vec<u8>), &'static str> {
        self.execute(args, file, None)
    }

    /// Der Ausschluss mit abschließendem Slash lässt genau die Datei stehen.
    /// Auch ein literaler Git-Pfad allein würde bei x zusätzlich x/y auswählen.
    pub fn path_diff(
        &self,
        args: &[&str],
        path: &std::ffi::OsStr,
    ) -> Result<(i32, Vec<u8>), &'static str> {
        let mut cmd = self.build_command(args, None, None)?;
        let mut exact = std::ffi::OsString::from(":(top,literal)");
        exact.push(path);
        let mut children = std::ffi::OsString::from(":(top,exclude,literal)");
        children.push(path);
        children.push("/");
        cmd.arg(exact).arg(children);
        run_bounded(cmd, 512 * 1024, self.timeout(), self.cancelled, false)
    }

    pub fn local_directory(&self) -> bool {
        let Ok(raw) = self.run_git(&["rev-parse", "--absolute-git-dir"]) else {
            return false;
        };
        let Some(raw) = raw.strip_suffix(b"\n") else {
            return false;
        };
        let Ok(name) = crate::changes::os_path(raw) else {
            return false;
        };
        Path::new(name)
            .canonicalize()
            .is_ok_and(|dir| dir == self.path.join(".git"))
    }

    /// Lehnt wirksame Repo- und Worktree-Einstellungen ab, die zum Muster passen
    /// und nicht ausdrücklich freigegeben sind. System- und Benutzereinstellungen
    /// bleiben unberührt; unbekannte Scopes oder Lesefehler sperren konservativ.
    pub fn reject_repo_config(&self, pattern: &str, allowed: &[&[u8]]) -> Result<(), &'static str> {
        let (code, out) = self
            .run(&[
                "config",
                "--includes",
                "--show-scope",
                "--null",
                "--name-only",
                "--get-regexp",
                "--",
                pattern,
            ])
            .map_err(|_| "unsupported")?;
        if code == 1 {
            return Ok(());
        }
        if code != 0 {
            return Err("unsupported");
        }
        let body = out.strip_suffix(b"\0").ok_or("unsupported")?;
        if body.is_empty() {
            return Err("unsupported");
        }
        let mut fields = body.split(|&b| b == 0);
        while let Some(scope) = fields.next() {
            let key = fields.next().ok_or("unsupported")?;
            if key.is_empty() {
                return Err("unsupported");
            }
            match scope {
                b"system" | b"global" => {}
                b"local" | b"worktree" | b"command" => {
                    if !allowed.contains(&key) {
                        return Err("unsupported");
                    }
                }
                _ => return Err("unsupported"),
            }
        }
        Ok(())
    }

    /// Für den Ergebnisbericht nur den Arbeitsschritt und den Ausgang übernehmen.
    /// Die Originalausgabe (auch im Fehlerfall) darf keine URL ins Protokoll tragen.
    pub fn run_git_logged(
        &self,
        args: &[&str],
        target: WriteTarget<'_>,
    ) -> Result<Vec<u8>, &'static str> {
        let (code, out) = self.execute(args, None, Some(target))?;
        if code == 0 { Ok(out) } else { Err("git") }
    }

    fn execute(
        &self,
        args: &[&str],
        file: Option<&std::ffi::OsStr>,
        target: Option<WriteTarget<'_>>,
    ) -> Result<(i32, Vec<u8>), &'static str> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("git");
        }
        let limit = if file.is_some() { 512 * 1024 } else { LIMIT };
        let cmd = self.build_command(args, file, target.as_ref())?;
        run_bounded(cmd, limit, self.timeout(), self.cancelled, target.is_some())
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(self.config.git_timeout.clamp(1, 120))
    }

    fn build_command(
        &self,
        args: &[&str],
        file: Option<&std::ffi::OsStr>,
        target: Option<&WriteTarget<'_>>,
    ) -> Result<Command, &'static str> {
        let mut cmd = Command::new("git");
        cmd.arg("-C")
            .arg(self.path)
            .args([
                "--no-optional-locks",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.untrackedCache=false",
                "-c",
                "log.showSignature=false",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        clear_git_context(&mut cmd);
        cmd.env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("LC_ALL", "C");
        if let Some(WriteTarget::Local { index, input }) = target {
            // Nie auf ein übergeordnetes Repo ausweichen, auch wenn .git seit
            // der Freigabe verschwunden ist. Lokale Aktionen binden beide Pfade.
            cmd.env("GIT_DIR", ".git").env("GIT_WORK_TREE", ".");
            if let Some(path) = *index {
                #[cfg(windows)]
                let path = windows_git_path(path.to_str().ok_or("path")?);
                cmd.env("GIT_INDEX_FILE", path);
            }
            if !input.is_empty() {
                // Keine Commit-Texte in der Prozessliste. Auch große Pfadlisten
                // dürfen die Timeout-Schleife nicht beim Schreiben blockieren.
                let mut stream = tempfile::tempfile().map_err(|_| "scratch")?;
                stream
                    .write_all(input)
                    .and_then(|_| stream.rewind())
                    .map_err(|_| "scratch")?;
                cmd.stdin(stream);
            }
            cmd.env("GIT_LITERAL_PATHSPECS", "1")
                .env("GIT_ASKPASS", "")
                .env("SSH_ASKPASS", "")
                .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"]);
        }
        if let Some(WriteTarget::Transport(t)) = target {
            // Keine Repo-Konfiguration, keine URL-Umschreibung und kein Anmeldedialog.
            cmd.env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", t.hooks.join("empty.conf"))
                .env("GIT_ALLOW_PROTOCOL", t.protocol)
                .env("GIT_ASKPASS", "")
                .env("SSH_ASKPASS", "")
                .env(
                    "GIT_SSH_COMMAND",
                    "ssh -o BatchMode=yes -o StrictHostKeyChecking=yes",
                )
                .env("GCM_INTERACTIVE", "never")
                .env("GIT_CONFIG_COUNT", "1")
                .env("GIT_CONFIG_KEY_0", "core.hooksPath")
                .env("GIT_CONFIG_VALUE_0", t.hooks)
                .args([
                    "-c",
                    "http.followRedirects=false",
                    "-c",
                    "credential.interactive=false",
                    "-c",
                    "maintenance.auto=false",
                    "-c",
                    "gc.auto=0",
                ]);
            if let Some(path) = t.objects {
                #[cfg(windows)]
                let path = windows_git_path(path.to_str().ok_or("path")?);
                cmd.env("GIT_OBJECT_DIRECTORY", path);
            }
            if !t.helper.is_empty() {
                cmd.arg("-c").arg(format!("credential.helper={}", t.helper));
            }
        }
        cmd.args(args);
        if let Some(path) = file {
            cmd.arg(path);
        }

        Ok(cmd)
    }

    /// Die Transaktion hält HEAD und den aktuellen Branch vom Abgleich bis
    /// zum Abschluss des Checkouts gesperrt. Kein Rollback fremder Dateien.
    pub fn update_head_logged(
        &self,
        hooks: &str,
        old: &str,
        new: &str,
        checkout: impl FnOnce() -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        use std::io::{BufRead, BufReader};
        let mut cmd = self.build_command(
            &[
                "-c",
                hooks,
                "update-ref",
                "-m",
                "pull: fast-forward",
                "--stdin",
            ],
            None,
            Some(&WriteTarget::Local {
                index: None,
                input: &[],
            }),
        )?;
        cmd.stdin(Stdio::piped());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x08000000);
        let mut child = cmd.spawn().map_err(|_| "git")?;
        #[cfg(windows)]
        let _job = own_job(&mut child).map_err(|_| "git")?;
        let mut input = child.stdin.take().unwrap();
        let pipe = child.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe.take(1024))
                .lines()
                .map_while(Result::ok)
            {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let ack = |expected: &str| rx.recv_timeout(self.timeout()).is_ok_and(|s| s == expected);
        let result = (|| {
            // HEAD bewusst dereferenzieren. Erst nach prepare erneut prüfen,
            // dass wir wirklich den zuvor freigegebenen Branch gesperrt haben.
            writeln!(input, "start\nupdate HEAD {new} {old}\nprepare").map_err(|_| "git")?;
            if !ack("start: ok") || !ack("prepare: ok") {
                return Err("locked");
            }
            checkout()?;
            writeln!(input, "commit").map_err(|_| "uncertain")?;
            if !ack("commit: ok") {
                return Err("uncertain");
            }
            Ok(())
        })();
        // Ohne commit verwirft Git die vorbereitete Transaktion bei EOF.
        drop(input);
        let status = match child.wait_timeout(self.timeout()) {
            Ok(Some(s)) => s,
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("uncertain");
            }
        };
        result?;
        if status.success() {
            Ok(())
        } else {
            Err("uncertain")
        }
    }

    /// Löscht eine Referenz nur, wenn `verify` unter der von `update-ref`
    /// gehaltenen Referenzsperre bestätigt, dass der Reflog unverändert ist.
    pub fn delete_ref_logged(
        &self,
        hooks: &str,
        reference: &str,
        old: &str,
        verify: impl FnOnce() -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        use std::io::{BufRead, BufReader};
        let mut cmd = self.build_command(
            &["-c", hooks, "update-ref", "--no-deref", "--stdin"],
            None,
            Some(&WriteTarget::Local {
                index: None,
                input: &[],
            }),
        )?;
        cmd.stdin(Stdio::piped());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x08000000);
        let mut child = cmd.spawn().map_err(|_| "git")?;
        #[cfg(windows)]
        let _job = own_job(&mut child).map_err(|_| "git")?;
        let mut input = child.stdin.take().unwrap();
        let pipe = child.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe.take(1024))
                .lines()
                .map_while(Result::ok)
            {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let ack = |expected: &str| rx.recv_timeout(self.timeout()).is_ok_and(|s| s == expected);
        let result = (|| {
            writeln!(input, "start\ndelete {reference} {old}\nprepare").map_err(|_| "git")?;
            if !ack("start: ok") || !ack("prepare: ok") {
                return Err("changed");
            }
            verify()?;
            writeln!(input, "commit").map_err(|_| "uncertain")?;
            if !ack("commit: ok") {
                return Err("uncertain");
            }
            Ok(())
        })();
        // Ohne commit verwirft Git die vorbereitete Löschung bei EOF.
        drop(input);
        let status = match child.wait_timeout(self.timeout()) {
            Ok(Some(s)) => s,
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("uncertain");
            }
        };
        result?;
        if status.success() {
            Ok(())
        } else {
            Err("uncertain")
        }
    }
}

#[cfg(any(windows, test))]
pub(crate) fn windows_git_path(raw: &str) -> String {
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!("//{unc}").replace('\\', "/")
    } else {
        raw.trim_start_matches(r"\\?\").replace('\\', "/")
    }
}

#[test]
fn paths_for_git_keep_absolute_network_roots() {
    assert_eq!(
        windows_git_path(r"\\?\UNC\server\share\a"),
        "//server/share/a"
    );
    assert_eq!(windows_git_path(r"\\?\C:\src\a"), "C:/src/a");
}

pub(crate) fn run_bounded(
    mut cmd: Command,
    limit: u64,
    timeout: Duration,
    cancelled: &AtomicBool,
    _detach: bool,
) -> Result<(i32, Vec<u8>), &'static str> {
    #[cfg(unix)]
    if _detach {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid ist async-signal-sicher. Keine Passwortabfrage über /dev/tty.
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() == -1 {
                    Err(io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
    } else {
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    }
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x08000000); // CREATE_NO_WINDOW

    let mut child = cmd.spawn().map_err(|_| "git")?;
    #[cfg(windows)]
    let job = own_job(&mut child).map_err(|_| "git")?;
    let pipe = child.stdout.take().ok_or("git")?;
    // Parallel leeren, sonst blockiert Git bei langen Dateilisten vor dem Timeout.
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let result = pipe.take(limit + 1).read_to_end(&mut out);
        let _ = tx.send(result.map(|_| out));
    });
    let started = Instant::now();
    let status = loop {
        match child.wait_timeout(Duration::from_millis(100)) {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < timeout && !cancelled.load(Ordering::Relaxed) => {
                continue;
            }
            _ => {
                #[cfg(unix)]
                // SAFETY: eigene Prozessgruppe, Kind noch nicht eingesammelt.
                unsafe {
                    libc::kill(-(child.id() as i32), libc::SIGKILL);
                }
                #[cfg(windows)]
                {
                    use std::os::windows::io::AsRawHandle;
                    // SAFETY: der Job gehört diesem Aufruf und bleibt bis zum Ende gültig.
                    unsafe {
                        windows_sys::Win32::System::JobObjects::TerminateJobObject(
                            job.as_raw_handle(),
                            1,
                        );
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err("git");
            }
        }
    };
    let out: io::Result<Vec<u8>> = rx.recv_timeout(Duration::from_secs(1)).map_err(|_| "git")?;
    let out = out.map_err(|_| "git")?;
    if out.len() as u64 > limit {
        return Err("large");
    }
    Ok((status.code().ok_or("git")?, out))
}

// Unter Windows fasst ein eigener Job Git und seine Hilfsprozesse zusammen.
// Der Job wird direkt nach spawn zugeordnet. Bereits vorher gestartete Kinder
// lassen sich damit nicht rückwirkend erfassen.
#[cfg(windows)]
fn own_job(child: &mut std::process::Child) -> Result<std::os::windows::io::OwnedHandle, ()> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW};
    // SAFETY: unbenannter Job ohne vererbbaren Handle. Der erzeugte Handle gehört
    // ausschließlich diesem Aufruf, der Prozess-Handle bleibt bei Child.
    unsafe {
        let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if !handle.is_null() {
            let job = OwnedHandle::from_raw_handle(handle);
            if AssignProcessToJobObject(handle, child.as_raw_handle()) != 0 {
                return Ok(job);
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(())
}
