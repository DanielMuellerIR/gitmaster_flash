//! Nicht interaktive Git-Aufrufe. Nur der isolierte Transport darf ein Protokoll freigeben.
use super::Config;
use std::io::{self, Read};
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
}

pub(crate) struct Git<'a> {
    pub path: &'a Path,
    pub config: &'a Config,
    pub cancelled: &'a AtomicBool,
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

    /// Für den Ergebnisbericht nur den Arbeitsschritt und den Ausgang übernehmen.
    /// Die Originalausgabe (auch im Fehlerfall) darf keine URL ins Protokoll tragen.
    pub fn run_git_logged(
        &self,
        args: &[&str],
        transport: Option<&Transport<'_>>,
    ) -> Result<Vec<u8>, &'static str> {
        let (code, out) = self.execute(args, None, transport)?;
        if code == 0 { Ok(out) } else { Err("git") }
    }

    fn execute(
        &self,
        args: &[&str],
        file: Option<&std::ffi::OsStr>,
        transport: Option<&Transport<'_>>,
    ) -> Result<(i32, Vec<u8>), &'static str> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("git");
        }
        let limit = if file.is_some() { 512 * 1024 } else { LIMIT };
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
        cmd.env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("LC_ALL", "C");
        if let Some(t) = transport {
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
            if !t.helper.is_empty() {
                cmd.arg("-c").arg(format!("credential.helper={}", t.helper));
            }
        }
        cmd.args(args);
        if let Some(path) = file {
            cmd.arg(path);
        }

        #[cfg(unix)]
        if transport.is_some() {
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
        let timeout = Duration::from_secs(self.config.git_timeout.clamp(1, 120));
        let started = Instant::now();
        let status = loop {
            match child.wait_timeout(Duration::from_millis(100)) {
                Ok(Some(status)) => break status,
                Ok(None)
                    if started.elapsed() < timeout && !self.cancelled.load(Ordering::Relaxed) =>
                {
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
        let out: io::Result<Vec<u8>> =
            rx.recv_timeout(Duration::from_secs(1)).map_err(|_| "git")?;
        let out = out.map_err(|_| "git")?;
        if out.len() as u64 > limit {
            return Err("large");
        }
        Ok((status.code().ok_or("git")?, out))
    }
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
