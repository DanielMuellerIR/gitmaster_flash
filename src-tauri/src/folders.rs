//! Nur der native Teil speichert und öffnet Ordner. Der WebView darf eine
//! bekannte Kennung auswählen, verschieben oder aus der Leiste entfernen.
use crate::Workspace;
use serde_json::{Value, json};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::State;

#[derive(Default)]
pub(super) struct Folders {
    paths: Vec<PathBuf>,
    file: Option<PathBuf>,
    unsaved: bool,
}

// Beibehaltung der bisherigen Schlüssel für Favoriten und Sortierung.
pub(super) fn key(path: &Path) -> String {
    let mut hash = DefaultHasher::new();
    path.hash(&mut hash);
    format!("{:016x}", hash.finish())
}

fn display(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    let text = if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{share}")
    } else {
        text.trim_start_matches(r"\\?\").to_string()
    };
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                '�'
            } else {
                c
            }
        })
        .collect()
}

impl Folders {
    pub(super) fn load(directory: Option<PathBuf>) -> Self {
        let Some(dir) = directory else {
            return Self {
                unsaved: true,
                ..Self::default()
            };
        };
        let file = dir.join("folders.json");
        // Beim Start keine Netzlaufwerke und externen Volumes abfragen.
        // Ein momentan fehlender Ordner bleibt ein wiederverwendbarer Tab.
        let mut paths = Vec::new();
        let unsaved = match fs::read(&file) {
            Ok(raw) => match serde_json::from_slice::<Vec<PathBuf>>(&raw) {
                Ok(list) => {
                    for path in list {
                        if path.is_absolute() && !paths.contains(&path) {
                            paths.push(path);
                        }
                    }
                    false
                }
                Err(_) => true,
            },
            Err(e) => e.kind() != std::io::ErrorKind::NotFound,
        };
        Self {
            paths,
            // Unlesbare Einstellungen nicht mit einer leeren Liste ersetzen.
            file: (!unsaved).then_some(file),
            unsaved,
        }
    }

    pub(super) fn contains(&self, path: &Path) -> bool {
        self.paths.iter().any(|entry| entry == path)
    }

    pub(super) fn summary(&self) -> Value {
        let items: Vec<_> = self
            .paths
            .iter()
            .map(|p| {
                json!({
                    "id":key(p),
                    "path":display(p),
                    "name":display(p.file_name().map(Path::new).unwrap_or(p)),
                })
            })
            .collect();
        json!({"items":items, "unsaved":self.unsaved})
    }

    pub(super) fn resolve(&self, id: &str) -> Result<PathBuf, &'static str> {
        self.paths
            .iter()
            .find(|p| key(p) == id)
            .cloned()
            .ok_or("selection")
    }

    // Die Sperre gilt einer stabilen Nachbardatei, denn persist ersetzt
    // folders.json. Jede Instanz wendet nur ihre Änderung auf den letzten Stand an.
    fn reload_locked(&mut self) -> std::io::Result<Option<fs::File>> {
        let Some(file) = &self.file else {
            return Ok(None);
        };
        let dir = file.parent().unwrap();
        fs::create_dir_all(dir)?;
        let guard = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("folders.lock"))?;
        guard.lock()?;
        let current = Self::load(Some(dir.to_owned()));
        if current.unsaved {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        self.paths = current.paths;
        Ok(Some(guard))
    }

    fn save(&self) -> std::io::Result<()> {
        // Tests arbeiten ausschließlich im Speicher oder in einem eigenen TempDir.
        let Some(file) = &self.file else {
            return Ok(());
        };
        let dir = file.parent().unwrap();
        fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer(&mut tmp, &self.paths)?;
        tmp.flush()?;
        tmp.persist(file)?;
        Ok(())
    }

    pub(super) fn opened(&mut self, root: &Path) {
        if self.paths.iter().any(|p| p == root) {
            return;
        }
        let locked = self.reload_locked();
        if !self.paths.iter().any(|p| p == root) {
            self.paths.push(root.to_owned());
        }
        if self.file.is_some() {
            self.unsaved = locked.is_err() || self.save().is_err();
        }
    }

    fn change(&mut self, id: &str, position: Option<usize>) -> Result<PathBuf, &'static str> {
        let locked = self.reload_locked();
        let i = self
            .paths
            .iter()
            .position(|p| key(p) == id)
            .ok_or("selection")?;
        if position.is_some_and(|j| j >= self.paths.len()) {
            return Err("selection");
        }
        let path = self.paths.remove(i);
        if let Some(j) = position {
            self.paths.insert(j, path.clone());
        }
        if self.file.is_some() {
            self.unsaved = locked.is_err() || self.save().is_err();
        }
        Ok(path)
    }
}

#[tauri::command]
pub(super) fn change_folder_tab(
    state: State<'_, Workspace>,
    id: String,
    remove: bool,
    position: Option<usize>,
) -> Result<Value, &'static str> {
    let _operation = state.begin()?;
    if remove != position.is_none() {
        return Err("selection");
    }
    let mut tabs = state.folders.lock().unwrap();
    let result = tabs.change(&id, position);
    // Auch wenn eine andere Instanz den aktiven Ordner inzwischen entfernt hat,
    // den nativen Aktivzustand konsistent zur neuen Tab-Liste bereinigen.
    {
        let mut active = state.root.lock().unwrap();
        if active
            .as_ref()
            .is_some_and(|current| !tabs.paths.contains(current))
        {
            *active = None;
            state.clear_actions();
            *state.last.lock().unwrap() = None;
        }
    }
    state
        .scans
        .lock()
        .unwrap()
        .retain(|path, _| tabs.paths.contains(path));
    let mut summary = tabs.summary();
    // Nach reload_locked ist auch bei einer überholten Auswahl die neue Liste verbindlich.
    summary["changed"] = json!(result.is_ok());
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_successful_opens_are_remembered_in_explicit_order() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let load = || Folders::load(Some(home.clone()));
        let mut tabs = load();
        assert!(tabs.paths.is_empty());
        assert!(!home.join("folders.json").exists());
        let a = home.join("team one").join("Projekte");
        let b = home.join("team two").join("Projekte");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        fs::write(b.join("keep.txt"), "unverändert").unwrap();
        tabs.opened(&a);
        tabs.opened(&b);
        tabs.opened(&a);
        assert_eq!(load().paths, [a.clone(), b.clone()]);
        assert!(tabs.change("unknown", None).is_err());
        assert!(tabs.change(&key(&b), Some(2)).is_err());
        tabs.change(&key(&b), Some(0)).unwrap();
        let mut tabs = load();
        assert_eq!(tabs.paths.first(), Some(&b));
        assert_eq!(tabs.resolve(&key(&a)), Ok(a.clone()));
        tabs.change(&key(&b), None).unwrap();
        assert_eq!(
            fs::read_to_string(b.join("keep.txt")).unwrap(),
            "unverändert"
        );
        assert_eq!(load().paths, std::slice::from_ref(&a));
        tabs.change(&key(&a), None).unwrap();
        assert!(load().paths.is_empty());
    }

    #[test]
    fn concurrent_instances_merge_open_move_and_remove() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let load = || Folders::load(Some(dir.clone()));
        let mut a = load();
        let mut b = load();
        let one = dir.join("one");
        let two = dir.join("two");
        let three = dir.join("three");
        a.opened(&one);
        b.opened(&two);
        assert_eq!(load().paths, [one.clone(), two.clone()]);
        a.opened(&three);
        b.change(&key(&two), Some(0)).unwrap();
        assert_eq!(load().paths, [two.clone(), one.clone(), three.clone()]);
        a.change(&key(&one), None).unwrap();
        b.opened(&dir);
        assert_eq!(load().paths, [two, three, dir.clone()]);
    }

    #[test]
    fn broken_preferences_are_not_overwritten() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let file = home.join("folders.json");
        fs::write(&file, b"invalid JSON").unwrap();
        let mut tabs = Folders::load(Some(home.clone()));
        tabs.opened(&home);
        assert!(tabs.unsaved);
        assert_eq!(fs::read(file).unwrap(), b"invalid JSON");
    }

    #[test]
    fn missing_folders_remain_and_in_memory_runs_do_not_overwrite_preferences() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let missing = home.join("unavailable");
        Folders::load(Some(home.clone())).opened(&missing);
        let mut preview = Folders::default();
        preview.opened(&home);
        assert_eq!(Folders::load(Some(home)).paths, [missing]);
    }
}
