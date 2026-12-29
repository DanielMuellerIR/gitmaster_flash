//! Expliziter Übergangsweg für Schema 1, SSH und die bisherigen curses-Aktionen.
//! Keine Suche nach Skripten in der zu untersuchenden Arbeitskopie.
use std::ffi::OsString;
use std::process::{Command, ExitCode};

pub fn run(args: impl Iterator<Item = OsString>) -> ExitCode {
    match start(args) {
        Ok(code) => ExitCode::from(code),
        Err(_) => {
            eprintln!("Python 3 mit curses erforderlich / Python 3 with curses required");
            ExitCode::from(2)
        }
    }
}

fn start(args: impl Iterator<Item = OsString>) -> std::io::Result<u8> {
    let dir = tempfile::tempdir()?;
    macro_rules! copy {
        ($name:literal) => {
            std::fs::write(
                dir.path().join($name),
                include_bytes!(concat!("../../../", $name)),
            )?
        };
    }
    copy!("gitmaster_flash.py");
    copy!("gmf_comparison.py");
    copy!("gmf_text.py");
    copy!("gmf_translations.py");
    let status = Command::new("python3")
        .args(["-I", "-B"])
        .arg(dir.path().join("gitmaster_flash.py"))
        .args(args)
        .status()?;
    Ok(status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or(2))
}
