//! Lesende Aufrufe mit eigenen JSON-Typen und Exit-Codes.
use super::{Args, Write};
use serde_json::{Value, json};
type Result<T> = std::result::Result<T, &'static str>;

fn emit(out: &mut impl Write, value: &Value) -> Result<()> {
    serde_json::to_writer(&mut *out, value).map_err(|_| "output")?;
    writeln!(out).map_err(|_| "output")
}

pub fn findings(
    rows: Vec<gmf_core::inventory::Finding>,
    json: bool,
    out: &mut impl Write,
) -> Result<bool> {
    if json {
        emit(out, &json!({"format":"gmf.compare.v1","findings":rows}))?;
    } else {
        for f in &rows {
            writeln!(out, "{}  {}", f.name, f.reasons.join(", ")).map_err(|_| "output")?;
        }
    }
    Ok(!rows.is_empty())
}

pub fn local(args: &Args, de: bool, out: &mut impl Write) -> Result<bool> {
    let version = env!("CARGO_PKG_VERSION");
    if let Some(file) = &args.file_diff {
        let mode = args.diff_mode.as_deref().unwrap_or("combined");
        let (path, key, diff) = gmf_core::changes::file_report(&args.root, file, mode)?;
        if args.json {
            emit(
                out,
                &json!({"kind":"file_diff","schema_version":1,"version":version,"root":args.root.to_string_lossy(),"path":path,"path_key":key,"mode":mode,"ok":true,"diff":diff,"error":""}),
            )?;
        } else {
            write!(out, "{diff}").map_err(|_| "output")?;
        }
        return Ok(!diff.is_empty());
    }
    let shelf = gmf_core::stash::Shelf::report(&args.root)?;
    let mut entries = serde_json::to_value(&shelf.entries).map_err(|_| "output")?;
    let mut size = 0;
    for (i, e) in shelf.entries.iter().enumerate() {
        if !args.json {
            writeln!(out, "{}  {}  {}", e.selector, e.oid, e.subject).map_err(|_| "output")?;
        }
        for (j, f) in e.files.iter().enumerate() {
            let lines = shelf.diff(i, j, de)?;
            size += lines.iter().map(|l| l.len() + 1).sum::<usize>();
            if size > 32 * 1024 * 1024 {
                return Err("large");
            }
            if args.json {
                entries[i]["files"][j]["diff"] = json!(lines);
            } else {
                writeln!(out, "  {}\n{}", f.path, lines.join("\n")).map_err(|_| "output")?;
            }
        }
    }
    if args.json {
        emit(
            out,
            &json!({"kind":"stashes","schema_version":1,"version":version,"root":args.root.to_string_lossy(),"stashes":entries}),
        )?;
    } else if shelf.entries.is_empty() {
        writeln!(out, "{}", if de { "Keine Stashes." } else { "No stashes." })
            .map_err(|_| "output")?;
    }
    Ok(false)
}
