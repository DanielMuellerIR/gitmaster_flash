// Gemeinsame Daten für die WebView, den Offline-Entwurf und das Terminal.
// Die Einträge sind reines JSON. Pro Sprache stehen Name und Wirkung zusammen.
const sharedActions = {
  "edit": {
    "key": "C", "icon": "commit", "terms": "staging stage diff index commit vormerken speichern sichern save",
    "de": ["Änderungen & Commit", "Dateien vergleichen, vormerken und die Auswahl lokal committen."],
    "en": ["Changes & commit", "Compare files, stage changes and commit the selection locally."]
  },
  "shelf": {
    "key": "Z", "icon": "box", "terms": "stash zwischenspeicher apply anwenden pop drop löschen restore wiederherstellen",
    "de": ["Stashes verwalten", "Dateien vergleichen, Stashes anwenden oder nach Bestätigung löschen."],
    "en": ["Manage stashes", "Inspect files, apply stashes or delete them after confirmation."]
  },
  "refresh": {
    "key": "N", "icon": "refresh", "terms": "refresh aktualisieren neu lesen scan rescan prüfen",
    "de": ["Lokal neu einlesen", "Den ganzen Ordner ohne Netzwerkzugriff prüfen."],
    "en": ["Refresh local state", "Scan the entire folder without network access."]
  },
  "fetch": {
    "key": "U", "icon": "cloud", "terms": "holen fetch aktualisieren herunterladen download tracking",
    "de": ["Remote abrufen", "Remote wählen und abrufen. Arbeitsdateien bleiben unverändert."],
    "en": ["Fetch remote", "Choose a remote and fetch it without changing working files."]
  },
  "refresh-all": {
    "key": "R", "icon": "cloud", "terms": "holen fetch aktualisieren herunterladen download alle stapel batch all",
    "de": ["Remotes im Ordner abrufen", "Ziele im ganzen Ordner prüfen, auch außerhalb des Filters."],
    "en": ["Fetch remotes in folder", "Review targets across the folder, including hidden repositories."]
  },
  "pull": {
    "key": "L", "icon": "down", "terms": "pull holen übernehmen fast forward laden download aktualisieren",
    "de": ["Änderungen übernehmen", "Nach Prüfung den lokalen Branch per Fast-Forward aktualisieren."],
    "en": ["Pull changes", "Review incoming commits and fast-forward the local branch."]
  },
  "push": {
    "key": "P", "icon": "up", "terms": "push hochladen senden upload privat sync",
    "de": ["Zum Sync-Remote pushen", "Geprüfte Commits an den privaten Sync-Server senden."],
    "en": ["Push to sync remote", "Send reviewed commits to the private sync server."]
  },
  "publish": {
    "key": "G", "icon": "cloud", "terms": "push hochladen senden upload publish github veröffentlichen auswahl",
    "de": ["GitHub · Ausstehend", "Offene Veröffentlichungen prüfen und Repos auswählen."],
    "en": ["GitHub · Pending", "Review pending publications and select repositories."]
  }
};
