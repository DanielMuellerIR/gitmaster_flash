# Desktop und Rust-CLI

[English](desktop.md) · [Deutsch](desktop.de.md) · [Übersicht](../README.de.md)

Desktop und Terminal verwenden denselben Rust-Kern. Der Scan bleibt lokal.
Git-Übertragungen starten nur auf Anforderung. Die mitgelieferten
Python-Module bleiben für den bisherigen SSH- und Skriptbetrieb verfügbar.

## Rust-Version starten

Die Tauri-App und `gmf-rs` verwenden den gemeinsamen Scanner aus
[`gmf-core`](../crates/gmf-core/src/lib.rs). Beide laufen unabhängig von
Python. Für die Entwicklung braucht man Git, Rust mit Cargo und für das
Fenster zusätzlich die [Tauri-Systempakete](https://v2.tauri.app/start/prerequisites/).
Unter Linux benötigen die Systemdialoge `zenity`. Ohne Bestätigung bricht
die App den Commit, die Veröffentlichung oder die Änderung einer
Teilvormerkung ab.
Die Oberfläche lädt alle Ressourcen lokal. Es gibt keinen Node-Buildschritt.

Im Projektverzeichnis ausführen und `.` bei Bedarf durch den Projektordner ersetzen.

```sh
cargo run --locked -p gitmaster-flash -- .
cargo run --locked -p gmf-cli -- .
cargo run --locked -p gmf-cli -- --list --view publish .
cargo run --locked -p gmf-cli -- --json --filter example .
```

**Desktop.** Beim ersten Start wählst du einen Projektordner. Danach öffnet
die App den ersten erreichbaren Ordner in der Tableiste. Ein beim Start
übergebener Pfad hat Vorrang. Zuerst erscheinen die Namen, dann der lokale
Arbeitsstand und schließlich die gespeicherten Remote-Stände. Mit **N**
liest du den Ordner neu ein. Dabei bleiben Suche, Favoriten und das
ausgewählte Repo nach Möglichkeit erhalten. Die GitHub-Mehrfachauswahl
wird zurückgesetzt. Abbrechen verwirft den begonnenen Scan. Sprache und
Farbschema bleiben lokal gespeichert. Die Paletten
stehen in [theme.css](../desktop/theme.css). Das [Original-Icon](gitmaster-flash.png)
liefert die Motive für die App- und Fenstericons.

Unter Windows und Linux liegen Ordner-Tabs, Suche und Fensterknöpfe in
einer gemeinsamen Titelleiste. Ziehe das Fenster am App-Symbol oder an
einer freien Stelle der Leiste. Ein Doppelklick dort maximiert das Fenster
oder stellt seine vorherige Größe wieder her.

### App-Updates

Öffne **App-Updates** links unten oder über die Aktionssuche. Die installierte
App fragt beim Start und im laufenden Betrieb frühestens nach 24 Stunden
wieder bei GitHub Releases nach einer neuen Version. GitHub erhält dabei
keine Repo-Namen, Ordnerlisten oder Git-Zugangsdaten. Entferne den Haken bei
**Täglich nach Updates suchen**, um die Automatik abzuschalten. **Jetzt prüfen**
bleibt verfügbar. Ohne Verbindung kannst du lokal weiterarbeiten.

Bei **Update verfügbar** siehst du die Version. Erst **Update installieren**
und deine Bestätigung im Systemdialog starten den Download. Die App prüft
Signatur und Version und startet nach der Installation neu. Unter Linux kann
die Paketverwaltung beim DEB nach einer Berechtigung fragen. Unterstützt sind
die Mac-App auf Apple Silicon, Windows-Installationen per NSIS für x64 und ARM64
sowie AppImage und DEB unter Linux x64. Portable Archive, Terminal und
HTML-Vorschau aktualisierst du separat. Ein App-Update verändert keine Repos.

### Ordner-Tabs

- Öffne weitere Ordner mit **+**, ⌘O bzw. Strg+O oder ziehe einen Ordner ins
  Fenster. Nach dem Einlesen erscheint rechts ein neuer Tab. Ein bereits
  vorhandener Tab wird aktiviert und behält seinen Platz.
- Ziehe einen Tab an die gewünschte Position. Der erste Tab bestimmt den
  Startordner. Bei Platzmangel scrollst du mit dem Trackpad, dem Mausrad
  oder den Pfeilen neben der Leiste. Der vollständige Pfad erscheint beim
  Zeigen auf einen Tab und im Kontextmenü.
- Rechtsklick oder Umschalt+F10 öffnet das Menü. **Tab entfernen** entfernt
  nur den Eintrag aus der Liste. Nach dem letzten Tab erscheint die
  Ordnerwahl. Mit Tastaturfokus auf einem Tab wechselt ← oder → den Ordner,
  Alt+← oder Alt+→ verschiebt den Tab.

Die App speichert die vollständigen Ordnerpfade in ihrer lokalen
`folders.json`. Vorübergehend nicht erreichbare Ordner bleiben eingetragen.
Beim Wechsel zeigt die App sofort den zuletzt gewählten Arbeitsbereich
und den letzten vollständigen Stand des Tabs. Liegt das Einlesen mindestens
fünf Minuten zurück, prüft sie den Ordner im Hintergrund erneut. Mit **N**
kannst du jederzeit lokal neu einlesen. Suchtext, aktuelle Repo-Zeile und
Scrollposition werden während der Sitzung pro Tab gemerkt.
Die GitHub-Auswahl und Freigaben werden beim Wechsel zurückgesetzt.

### Übersicht anpassen

**Aktionen** öffnet sich mit ⌘K, Strg+K, Leertaste oder per Rechtsklick
auf ein Repo. Suche darin nach der gewünschten Wirkung. „Speichern“ findet **Änderungen & Commit**,
„GitHub hochladen“ die ausstehenden Veröffentlichungen und „alle holen“
die Abrufauswahl für den Ordner. Diese Suchbegriffe funktionieren auch
im Terminal nach Drücken der Leertaste. **]** springt zum nächsten sichtbaren Repo mit
Prüfbedarf. Die Fußzeile nennt die Zahl der ausgeblendeten offenen Repos.

Das Reglersymbol neben der Aktualisierung öffnet **Ansicht anpassen**.
Dort kannst du Spalten wählen, ihre Reihenfolge ändern, nach Dringlichkeit,
Datum oder ausgehenden Commits sortieren und das erneute Einlesen beim
Fensterwechsel einschalten. **Ausgehend** ist der größte gemessene Vorsprung
gegenüber einem einzelnen Remote. Ziehe die Trennlinien oder fokussiere sie
und verwende ← und →. Doppelklick stellt die Standardbreite wieder her.

Fensterlage, Dichte, Spalten, Seitenbreiten und Darstellung bleiben lokal
erhalten. Auswahl und Freigaben werden nicht gespeichert. Favoriten,
Sortierung und Arbeitsansicht gehören zum gewählten Ordner. **Seit Start**
vergleicht die aktuell vorhandenen Repos mit der ersten Messung des Ordners.
Der Vergleich berücksichtigt Git-Zustände und Pfadlisten. Weitere Änderungen
innerhalb einer bereits geänderten Datei sind so nicht erkennbar. ⌘J bzw.
Strg+J öffnet das Sitzungsprotokoll.

### Dateien vergleichen und lokal committen

Öffne **Änderungen & Commit**, klicke im Detailbereich auf eine Datei oder
drücke **C**. Der Vergleich ersetzt die Tabelle. Rechts stehen Arbeitsdateien
und vorgemerkte Fassungen. Eine Datei mit späteren Änderungen steht in
beiden Gruppen. Klicke rechts auf eine Zeile oder wechsle mit ↑ und ↓.
Im Nachrichtentext bleiben die Pfeiltasten beim Schreiben verfügbar.
Mit **Esc** oder **Übersicht** kommst du zur bisherigen Liste zurück.

Die Leiste über dem Diff bezieht sich auf die aktuelle **Arbeitsdatei**.
Zeige sie im Finder, Explorer oder Linux-Dateimanager oder öffne sie in
Fastra bzw. VSCodium. Über die Regler rechts lassen sich beide Programme
auswählen und zurücksetzen. Die Leertaste im Vergleich oder **Schnellansicht**
wechselt zwischen Diff und Arbeitsdatei. Die Ansicht zeigt die ersten 512 KiB
UTF-8-Text oder PNG, JPEG, GIF und WebP bis 8 MiB. Gelöschte Dateien und
symbolische Links werden nicht extern geöffnet.

1. Wähle eine Datei. **Gesamt** vergleicht den letzten Commit mit dem
   Arbeitsverzeichnis. **Vorgemerkt** zeigt den Stand für den Commit.
   **Nicht vorgemerkt** vergleicht diesen Stand mit der Arbeitsdatei.
   **Nebeneinander** wechselt zwischen Spalten und einer gemeinsamen Liste.
2. Unter **Nicht vorgemerkt** übernimmt **Vormerken** die gesamte Datei.
   Unter **Vorgemerkt** entfernt **Vormerkung aufheben** die Vormerkung.
   Die Arbeitsdatei bleibt dabei erhalten. Bei einer Teilvormerkung fragt
   die App nach, bevor sie die bisher vorgemerkte Fassung ersetzt oder entfernt.
3. Kreuze unter **Vorgemerkt** die Dateien für diesen Commit an. Bereits
   vorhandene Vormerkungen sind anfangs abgewählt. Neu vorgemerkte Dateien
   sind angekreuzt. Das Häkchen bestimmt nur die Commit-Auswahl. Bei einer
   Umbenennung beide Pfade prüfen und für den vollständigen Umzug auswählen.
4. Gib eine Nachricht ein und wähle **Commit erstellen…** oder drücke im
   Textfeld ⌘Enter bzw. Strg+Enter. Prüfe Repo, Branch, Pfade und Nachricht
   im Systemdialog. Nach der Bestätigung zeigt die App die Commit-ID.
   Andere Vormerkungen und spätere Bearbeitungen bleiben erhalten.
   Der Commit ist lokal. Für GitHub gibt es einen getrennten Ablauf.

Ein Wechsel der Datei oder Ansicht behält Auswahl und Nachricht bei.
Neu einlesen verwirft die Auswahl. Schließen verwirft den Entwurf,
vorgenommene Änderungen am Git-Index bleiben bestehen. Die Vorschau
zeigt auch neue Dateien. Für Binärdateien erscheint ein Hinweis. Je
Vergleich gelten 512 KiB und 4.000 Zeilen als Obergrenzen. Bei Sperren
helfen die [Schutzregeln für lokale Änderungen](security.de.md#lokale-änderungen-in-der-desktop-app).

### Terminal

Ab 21 Repos erscheint automatisch die Kompaktansicht.
`compact_from` legt fest, bis zu welcher Anzahl die Tabelle startet.
Mit **M** jederzeit wechseln. `-m` oder `--compact` startet direkt mit
Spalten, `--table` mit der Tabelle. Im kompakten Modus erklärt die Zeile
über der Fußleiste das gewählte Repo. **⑂1** weist auf einen weiteren Branch
hin. **?** zeigt die Legende.

| Taste | Funktion |
|---|---|
| ↑ ↓, ← → | Repo wählen, im kompakten Modus die Spalte wechseln |
| Bild ↑ ↓, Pos1, Ende | Blättern, zum ersten oder letzten Repo springen |
| Enter, Esc | Details öffnen, zurückgehen oder Filter aufheben |
| Leertaste, `/` | Aktion mit Erklärung suchen, nach Repo oder Branch filtern |
| `A` | Dateivergleich öffnen, mit ← → die Datei wechseln |
| `1`, `2`, `3` | Gesamt, vorgemerkt und nicht vorgemerkt vergleichen |
| `h`, `l` | Im Vergleich nach links oder rechts scrollen |
| `G`, `V` | Ausstehende GitHub-Repos zeigen, lokale Vorschau des gewählten Repos öffnen |
| `C` | Lokale Änderungen bearbeiten. ← und → wechseln Dateien, 1 bis 3 die Ebene |
| `+`, `-` | Ganze Datei vormerken bzw. Vormerkung entfernen, Zeichen nach Prüfung wiederholen und Enter drücken |
| Leertaste, `C` im Bearbeitungsmodus | Vorgemerkte Fassung auswählen, Nachricht eingeben und mit `commit` bestätigen |
| `S`, `Z` | Repos mit Stashes filtern, Stashes des gewählten Repos öffnen |
| `X`, `B` | GitHub-Repo markieren, alle Markierungen einschließlich ausgeblendeter prüfen |
| `N`, `U`, `R` | Lokal neu einlesen, Remote wählen, alle geeigneten Ziele des Ordners prüfen |
| `L`, `P` | Fast-Forward oder Push zum privaten Sync-Ziel prüfen |
| Tab, `Q` | Protokoll öffnen, beenden |

Die Leertaste in der Übersicht sucht Befehle mit kurzer Erklärung.
Im Vergleich blättern Bild ↑ und Bild ↓ durch längere Änderungen.
Für den optionalen Verzeichniswechsel `gmf-rs.zsh` laden und `gmfr` aufrufen.
Enter wechselt dann beim Beenden ins gewählte Repo, **I** öffnet die Details.
Die bestehende Funktion `gmf` bleibt erhalten.

`--interactive` verlangt ein Terminal. `--list` oder eine Umleitung gibt
eine Tabelle aus, `--list --compact` eine Spaltenliste. In der Tabelle stehen
M, D, U und C für geändert, gelöscht, unversioniert und Konflikt. Ein
Ausrufezeichen kennzeichnet eine unvollständige Prüfung. Die Pfeile zählen
ausgehende und eingehende Commits.

### Stashes ansehen und wiederherstellen

**S** filtert die Repo-Liste. **Z** oder **Stashes verwalten** öffnet die
gesicherten Änderungen des aktuellen Repos. Wechsle mit ↑ und ↓ zwischen
Dateien. Im Terminal blättern Bild ↑ und Bild ↓ durch den Vergleich. In
der App kannst du eine Datei rechts anklicken. Die Vorschau unterscheidet
Arbeitsdateien, Vormerkungen und neue Dateien, soweit im Stash vorhanden.

Ein Häkchen oder die Leertaste im Terminal wählt **den ganzen Stash**.
Beim Öffnen ist die Auswahl leer. Prüfe vor dem Bestätigen Branch, Stashes
und Pfade. Im Terminal das angezeigte Wort eingeben und Enter drücken.

| Aktion | Im Terminal | Wirkung |
|---|---|---|
| Anwenden & behalten | **A**, `apply` | Dateien und Vormerkungen wiederherstellen. Der Stash bleibt erhalten. |
| Anwenden & löschen | **P**, `pop` | Erst nach erfolgreichem Anwenden den geprüften Stash löschen. |
| Nur löschen | **D**, `drop` | Den Stash ohne Wiederherstellung endgültig entfernen. |

Zum Anwenden einen sauberen lokalen Branch verwenden. Die älteste Auswahl
kommt zuerst. Fehler und wiederhergestellte Vormerkungen beenden die Serie.
Bereits abgeschlossene Schritte bleiben bestehen. Nach Konflikten erst
Arbeitsdateien, Index und Stash-Liste prüfen. [Schutzregeln](security.de.md#rust-version).

### Mehrere Repos auf GitHub veröffentlichen

In der Desktop-App unter
**GitHub → Ausstehend** Repos markieren und **Vorschau** öffnen. Die erste
Prüfung bleibt lokal. Klappe je Repo die Commits und Pfade auf. Auch
ausgeblendete Auswahlen bleiben sichtbar. Entferne Häkchen bei Bedarf.

1. **Bei GitHub prüfen** ruft nur markierte, geeignete Zielbranches ab.
   **Prüfung abbrechen** verwirft die gesamte Prüfung. Es wird nichts gesendet.
2. Prüfe die Ergebnisse und wähle **Veröffentlichung bestätigen…**. Der
   Systemdialog nennt die freigegebenen Ziele, Branches und Commit-IDs.
   Nur eine Zustimmung startet die Übertragung.
3. Der Bericht zeigt das Ergebnis je Repo. Einzelne Übertragungen können
   gelingen, während andere ausfallen. Bei unklarem Ausgang zuerst den
   Serverstand prüfen. [Voraussetzungen und Grenzen](security.de.md#rust-version).

Im Terminal zeigt `gmf-rs --github-preview .` alle ausstehenden Repos lokal.
Mit `--json` liefert es `gmf.publication.v1`. Jeder Eintrag in `entries`
enthält den Prüfgrund `reason` oder `null`, Ziel, Branch, gespeicherte und
lokale Commit-ID sowie die ermittelten Commits und Pfade. `checked` ist
offline immer `false`. Eine Sperre ergibt Exit-Code 1.
Im interaktiven Terminal markiert **X** einzelne Repos. **B** zeigt sämtliche
Markierungen. Erst `fetch` und Enter prüfen die geeigneten Ziele online.
Prüfe die zweite Liste einschließlich ausgelassener Ziele. `push` und Enter
senden ausschließlich die erneut geprüften Branches. Esc bricht vorher ab.

### Remote-Stände und privater Sync

**N** liest nur lokal. **U** zeigt die Remotes des Repos. In der App öffnet
auch der Pfeil am Remote dessen Vorschau. **R** umfasst den ganzen Ordner
einschließlich ausgeblendeter Repos. In der App die gewünschten Ziele
ankreuzen, im Terminal vor der Freigabe die gesamte Liste prüfen.
Der Abruf aktualisiert nur vorhandene direkte Tracking-Branches. Der
Arbeitsbaum bleibt dabei erhalten.

**L** übernimmt den geprüften Stand des privaten Sync-Branches als
Fast-Forward. **P** sendet ausgehende Commits an das konfigurierte private
Ziel. Für beide Aktionen muss der Server oder SSH-Alias in
`sync_remote_hosts` stehen. Der Remote-Name allein genügt nicht.
Prüfe zuvor Commits, Pfade und bei SSH den Benutzer sowie den absoluten oder
relativen Zielpfad. Ein Pull sperrt HEAD und den Zielbranch vor dem Übernehmen.
Bei einem Sammelabruf brichst du mit Esc oder Strg+C zwischen zwei Repos ab.
Das Terminal erwartet `fetch`, `pull`
oder `push` und Enter. Die Desktop-App zeigt einen Systemdialog.
Ändert sich der Serverstand, zuerst mit **U** abrufen und neu prüfen.
Bei unklarem Ausgang die tatsächlichen Git-Stände klären, bevor du
einen weiteren Versuch startest.

### Rechnervergleich

Speichere unter **Rechnervergleich** eine vollständige JSON-Datei oder nutze
`gmf-rs --json . > stand.json`. Im zweiten Ordner mit **Mit Datei vergleichen**
öffnen oder `gmf-rs --against stand.json .` aufrufen. `--json` liefert
`gmf.compare.v1`. Exit 0 bedeutet keine Hinweise, 1 meldet Befunde und 2
steht für einen Fehler. Nur vollständige `gmf.local.v1`-Stände bis 32 MiB
verwenden. Der Export enthält vertrauliche relative Namen und Git-Stände.

Die aktuelle Messung vergleicht HEAD, vollständige lokale Branch-IDs,
Tracking-Stände, Merkmale der Remote-Ziele, registrierte Worktrees und
direkte Submodule. Lokale Änderungen, vorhandene Stashes und unvollständige
Prüfungen bleiben Hinweise. Das gilt auch für ältere Exporte ohne vollständige
Branch-IDs oder Worktree- und Submoduldaten, nicht identifizierbare Remote-Ziele
und Worktrees außerhalb der erfassten Repos. Dateiinhalt und die Erreichbarkeit von
Git-Servern werden beim Vergleich nicht geprüft.

Unter **Rechnervergleich** ein SSH-Ziel angeben und die Systemabfrage prüfen.
Ohne Pfad wird ein Ordner unter dem eigenen Benutzerverzeichnis relativ zum
dortigen Benutzerverzeichnis gesucht. Sonst wird der absolute Pfad verwendet.
Auf der Gegenseite müssen Git und `gmf-rs` für die nicht interaktive Anmeldung
im Suchpfad liegen. Die SSH-Verbindung braucht einen bekannten Hostschlüssel
und eine Anmeldung ohne Rückfrage. Auf Windows können SSH-Aliase benutzt werden.

```sh
gmf-rs --compare hier.json dort.json --json
gmf-rs ~/projekte --diff example-host
gmf-rs ~/projekte --diff example-host:~/code --json
gmf-rs --topology .
gmf-rs --stashes .
gmf-rs --file-diff src/main.rs --diff-mode staged --json
```

Für `--stashes` und `--file-diff` die Repo-Wurzel angeben. Der Dateipfad ist
relativ dazu. `--diff-mode` wählt `combined`, `staged` oder `unstaged`.
Beide Befehle lesen lokal und unterstützen `--json`. Eine Dateidifferenz
ergibt Exit-Code 1, ein erfolgreicher Stash-Bericht 0, ein Fehler 2.

Für bestehende Skripte mit Schema 1 und SSH-Ziele mit Python und Git
gibt es unter macOS und Linux weiterhin den bisherigen Einstieg.

```sh
gmf-rs --classic --json .
gmf-rs --classic --diff example-host .
gmf-rs --classic --compare hier.json dort.json --json
```

### Skripte und Prüfungen

`--json` liefert das eigene Format `gmf.local.v1` mit relativen
Anzeigenamen, lokalen Messwerten, Branches und Remote-Vergleichen.
`localMs` und `elapsedMs` messen ab Scanbeginn. `--filter` sucht im relativen
Pfad. Mögliche Ansichten sind `all`, `changes`, `access`, `github`, `publish`
und `stash`. `--lang de` oder `--lang en` wählt die Ausgabesprache. Bei
Listen und JSON bedeutet Exit-Code 0 eine erfolgreiche Prüfung der
angezeigten Repos, 1 mindestens ein Prüfproblem und 2 einen Aufruf-,
Konfigurations-, Ordner- oder Ausgabefehler. Das bisherige
[JSON-Schema](json-format.de.md) und die Shell-Funktion bleiben bei Python.

**Grenzen.** Nur vertrauenswürdige Arbeitskopien öffnen. Das installierte
Git kann z. B. konfigurierte Dateifilter ausführen. Scan und Vorschau lesen
lokal. Der Dateivergleich nutzt keine externen Diff- oder Textconv-Treiber.
Der Vergleich nutzt gleichnamige lokale Tracking-Refs mit Standardzuordnung.
Fehlende lokale Daten sagen nichts über die Erreichbarkeit des Servers aus.
Die Abdeckung verwendet direkte lokal bekannte Remote-Refs. Symbolische
Refs zählen nicht als Beleg. Bei flachen Klonen kann das Ergebnis unbekannt
bleiben. Details laden die letzten sechs Commits, bis zu 80 Stashes, die
Worktrees und eingetragene Submodule. Der Startscan spart diese Detailabfragen aus.
Unter Windows wird ein Git-Prozess
direkt nach dem Start einem Job zugeordnet. Bereits vorher gestartete Kinder
können sich einem Abbruch entziehen.

Aus `~/.config/gitmaster_flash/config.json` liest der Kern `compact_from`,
`skip_dirs`, `sync_remote_names`, `sync_remote_hosts`, `publication_excludes` und
`git_timeout` (1–120 Sekunden). Ohne Datei gelten die Standardwerte.
Die Rust-Version schreibt diese Datei nicht.

**Prüfen.** `cargo test --locked` prüft den Scan und die CLI mit temporären
Git-Repos. `cargo test --workspace --locked` und `cargo build --workspace --locked`
beziehen Tauri ein. Auf macOS und Linux vergleicht
`cargo test --locked -p gmf-cli --test scan classic_reference_matches_local_changes -- --ignored`
mit Python und curses die beiden JSON-Ausgaben bei teilweise vorgemerkten
Änderungen. In einer grafischen Sitzung prüft
`cargo run --locked -p gitmaster-flash -- --smoke-test .` die eingebettete
Oberfläche mit mindestens einem lesbaren Repo in einem unsichtbaren Fenster.
Ein einzelnes Test-Repo mit Änderungen und einem Stash prüft zusätzlich den
Datei- und den Stash-Vergleich. Schreibaktionen bleiben im Test deaktiviert.
Auf jeder Zielplattform prüfen. Für einen WebView2-Erststart unter Windows
`WEBVIEW2_USER_DATA_FOLDER` nur für den Testprozess auf ein neues, leeres
Verzeichnis setzen. Ein lokaler Entwicklungsbuild enthält keinen Installer
und ist für lokale Tests vorgesehen. Weitere Schritte stehen in der
[Installationsanleitung](installation.de.md).

## Den Entwurf ausprobieren

`desktop/index.html` aus dem Checkout oder Quellarchiv in einem Browser öffnen.
Der Entwurf arbeitet offline. Er verwendet HTML, CSS, JavaScript und lokale
Schriften. Die Beispiele verändern weder Repositories noch Einstellungen.
Zum Ausprobieren sind keine weiteren Pakete nötig.

1. Bei **atlas-web** im Detailbereich auf eine Datei klicken. Drei Beispieldiffs
   zeigen geänderte und neue Zeilen. Unter **Branches** stehen die lokalen Zweige.
2. **Aktionen** mit der Maus, der Leertaste in der Liste oder ⌘K bzw. Strg+K
   öffnen. Nach „hochladen“, „holen“ oder „zwischen“ suchen. Einträge mit
   „Erklärung“ beschreiben Befehle der Terminalversion und deren Wirkung.
3. **GitHub → Ausstehend** wählen, mehrere Repos markieren und **Vorschau**
   öffnen. Zeilenwahl und Mehrfachauswahl sind unabhängig. Der Filter kann
   markierte Repos ausblenden. Die Vorschau zeigt die gesamte Auswahl.
4. Über den Stern Favoriten setzen, Spaltenüberschriften zum Sortieren anklicken
   und Zeilenhöhe, Hell-/Dunkelmodus, Sprache und Seitenbereiche ausprobieren.
   Bei wenig Platz öffnet sich die Detailansicht über der Liste. Mit `?`
   erscheinen die Tastenkürzel. Neuladen setzt die Ansicht zurück.

Für eine **private, eigenständige HTML-Datei** mit einem eigenen Datenstand
das vorhandene Python-Programm unter macOS oder Linux verwenden. Der zweite
Pfad muss neu sein und außerhalb des Projekts liegen.

```sh
python3 -B desktop/preview.py ~/projekte ~/gmf-vorschau.html
```

Der Export verwendet den vollständigen lokalen Scan mit vorhandener Konfiguration
ohne Fetch. Er lässt sich mit einem neuen Dateinamen wiederholen. Über das
Ordnermenü oder den Zeitstempel wechselt man zwischen diesem Stand und der Demo.
Die Datei enthält relative Projekt- und Dateinamen, Branches, gekürzte
Commit-IDs, Daten, Remote-Namen und Zähler. Sie ist vertraulich. Sie enthält
keine lokalen Dateiinhalte, Commit-Texte, Remote-URLs oder rohen Git-Fehler.
Pro Repo werden höchstens 80 geänderte Dateipfade eingebettet. Echte Diffs
bleiben der laufenden Anwendung vorbehalten.

**Die Vorschau führt keine Git-Aktion aus.** Alle Angaben zu Remotes beruhen
auf lokal bekannten Daten. Ein ungeprüftes Ziel erhält keine Push-Freigabe.
Die Demo enthält keine Systemaktionen. Der native Einstieg nutzt dieselben
Schriften, Farben und Steuerelemente.

## Architektur und Umstieg

| Teil | Ziel |
|---|---|
| Rust-Kern | GUI-freie Bibliothek für Scan, Vergleiche, Aufträge, Abbruch, Aktionsplan, Freigaben und Git-Aufrufe |
| Desktop | Tauri 2 mit gemeinsamem JavaScript, HTML und CSS. Plattformabhängige Integration an den Rändern |
| Terminal | Ratatui und Crossterm für die interaktive Ansicht, Clap für die CLI, Serde für JSON |
| Git | Installiertes Git über einen nicht interaktiven Adapter mit Zeitgrenzen, Prozessbesitz und redigiertem Protokoll |
| Übergang | Python als Testreferenz und optionaler SSH-Helfer für `--classic` |

Die Desktop-App und das Terminal verwenden denselben Kern. Die Oberfläche
erhält Anzeigetexte und stabile Identitäten. Sie baut keine Git-Befehle aus
Pfadtexten. Originalbytes unter Unix, Unicode-Normalformen, Windows-Pfade
und Ausgaben mit Steuerzeichen getrennt prüfen. Unter Windows müssen auch
Kindprozesse zuverlässig abbrechen. Zugangsdaten bleiben außerhalb der GUI.

Tauri nutzt [unterschiedliche System-WebViews](https://v2.tauri.app/reference/webview-versions/).
Große Listen und Diffs daher früh mit Tastatur, Skalierung, Screenreader und
nativen Dateidialogen auf allen drei Systemen prüfen. Wenn eine Plattform die
Kriterien verfehlt, zuerst die konkrete Hürde untersuchen. Die Trennung hält
alternative Oberflächen für denselben Kern offen.

### Start und Messung

- Sofort Fenster und Repo-Namen anzeigen. Zuerst pro Repo lokalen Status und
  Branch abfragen. Unbekannte Abstände wie `+? -?` bleiben unbekannt.
  Das gewählte Repo bevorzugen. Weitere Branches, Stashes, Remotes,
  Worktrees, Submodule und Inhaltsvergleiche im Hintergrund vervollständigen.
- Gemeinsam erreichbare Branches mit `git for-each-ref --merged` für die
  direkten Remote-Commit-IDs derselben Messung prüfen. Rest einzeln zählen.
  Identische Commit-IDs nur innerhalb einer Messung gemeinsam auswerten.
  Vorher-/Nachher-Prüfungen, Sonderfälle flacher Klone, symbolische Refs und
  Konkurrenztests erhalten. Den Schnellweg mit dem Referenzverfahren vergleichen.
- Liste bei laufendem Scan stabil halten. Ältere Ergebnisse dürfen neue lokale
  Aktionen nicht überschreiben. Eine abgebrochene oder fehlerhafte Messung
  bleibt erkennbar. Lokalen Gesamtscan ohne Fetch, selektiven Fetch und später
  die Aktualisierung nach externen Änderungen anbieten.
- Auf einer lokalen Referenzsammlung mit rund 60 Repos getrennt messen.
  Zielwerte sind unter 0,5 s bis zum Fenster, unter 1 s bis zur lokalen
  Übersicht, unter 3 s bis zur vollständigen lokalen Messung und unter 50 ms
  für Suche und Ansichtswechsel. Das sind Entwicklungsziele. In einer
  Voruntersuchung mit 63 Repos und 795 Branches brauchte die isolierte lokale
  Statusabfrage 0,56–0,63 s. Die experimentelle Bündelung verkürzte zwei
  vollständige Scans von 13,23–13,26 s auf 7,98–8,72 s bei identischen
  Branch-Abdeckungen und Restzählern. Die Zeiten sind keine Rust-Messung.

### Abnahme und Verteilung

- Rust-Tests und die echten Einstiegspunkte mit Sonderzeichen, Teilvormerkungen,
  abweichenden Branch-Ständen und lokalen Bare-Repos prüfen. Die Tests
  kontaktieren kein öffentliches Ziel. Für einen echten GitHub-Test bleibt
  ein eigens freigegebenes Testprojekt erforderlich.
- Im eingebetteten Fenster Ordnerwahl, Tastatur, Zoom, Fokus, Schnellansicht,
  Systemdialoge und externes Öffnen auf jedem Zielsystem prüfen. Unter Windows
  x64 und ARM64 sowie Linux x64 und macOS auf Apple Silicon testen.
- Mit `cargo build --release --workspace --locked` entstehen beide Programme.
  Mit der Tauri-CLI über `cargo tauri build` die plattformeigenen Pakete
  erzeugen. Vor einer Verteilung Signatur, Installation, Update und Entfernung
  prüfen. Für macOS zusätzlich Notarisierung und Gatekeeper testen.
  Portable Entwicklungsbuilds sind keine signierten Releases.
- Die Python-Version bleibt für vorhandene Skripte, SSH und Aktionen
  verfügbar, die noch nicht vollständig in Rust übertragen sind. Der
  [Oberflächenleitfaden](interface.de.md) erklärt deren Tastaturbedienung.

Optionale Erweiterungen sind eigene Gruppen, Menüleistenintegration,
zusätzliche Kontrastpaletten und die Prüfung von Releases oder Tags.

### Updatepakete prüfen

Die Versionsnummer des Workspaces muss zu den gebauten Programmen passen.
Die Updatequelle ist die Datei `latest.json` am jeweils neuesten GitHub-Release.
Das Tag lautet `v<Version>`. Für das lokale Paketverzeichnis gelten diese Namen.

| Paket | Dateiname |
|---|---|
| Notarisierte Mac-App, als einzelne .app im Archiv | `Gitmaster-Flash-macos-arm64.app.tar.gz` |
| Windows-Installer für x64 und ARM64 | `Gitmaster-Flash-windows-x64-setup.exe` und `Gitmaster-Flash-windows-arm64-setup.exe` |
| Linux x64 | `Gitmaster-Flash-linux-x64.AppImage` und `Gitmaster-Flash-linux-x64.deb` |

Windows mit `tauri build --bundles nsis` und Linux mit
`tauri build --bundles deb,appimage` paketieren. Auf neueren Distributionen
hilft `NO_STRIP=1`, falls das mitgelieferte strip die Systembibliotheken
nicht lesen kann. Der Installer trägt das Paketformat in die Anwendung ein.
Das DMG selbst ist kein Updatearchiv. Erst nach der Notarisierung die App
mit ihrem angehefteten Ticket archivieren und nach dem Entpacken erneut prüfen.

Auf jedem Bausystem nach dem letzten Paketierungsschritt den Nachweis
für jedes dort gebaute Paket erzeugen. Das Werkzeug benötigt Python 3.11
oder neuer und liest die Version aus dem ausgecheckten Workspace.
Die passende Zeile je Paket im frischen Paketverzeichnis ausführen.

```sh
export GMF_UPDATE_DIR="$PWD/dist/native"
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" darwin-aarch64-app
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" linux-x86_64-appimage
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" linux-x86_64-deb
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" windows-aarch64-nsis
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" windows-x86_64-nsis
```

Die fünf JSON-Belege aus den jeweiligen Builds über einen vertrauenswürdigen
Weg zusammen mit den Paketen in ein frisches Signierverzeichnis übertragen.
Dort prüft der Schritt `merge` die Pakete gegen die Belege. Bei einer Abweichung
den Bau überprüfen und den betroffenen Beleg am Bauort neu erzeugen.

Das separate Werkzeug in `tools/sign-update` liest beim Signieren
`TAURI_SIGNING_PRIVATE_KEY` und `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` aus der
geschützten Prozessumgebung. Es prüft alle fünf Pakete vor der ersten Signatur
gegen `build-manifest.json` (Version, Zielarchitektur, Format, Größe und
SHA-256) und legt zu jeder Datei eine Signatur sowie `latest.json` an. Nur
endgültige Pakete im gleichen Verzeichnis verwenden.
Die Signatur bindet die Versionsnummer. Windows-Code-Signierung ist davon
unabhängig. Die folgenden Schritte veröffentlichen nichts.

```sh
export GMF_UPDATE_DIR="$PWD/dist/native"
python3 tools/update_manifest.py "$GMF_UPDATE_DIR" merge
cargo run --locked --release --manifest-path tools/sign-update/Cargo.toml -- sign "$GMF_UPDATE_DIR"
cargo run --locked --release --manifest-path tools/sign-update/Cargo.toml -- verify "$GMF_UPDATE_DIR"
cargo test --locked --release -p gitmaster-flash verify_release_packages -- --ignored
node --test tests/desktop-updates.mjs
```

Der letzte Rust-Test prüft mit Tauri alle fünf Pakete offline und verwirft
geänderte Dateien und falsche Versionsangaben. Für die interaktive Abnahme
`cargo run --release -p gitmaster-flash --features system-test -- --system-test`
aufrufen. Erst Nein, dann Ja wählen, beide Auswahldialoge abbrechen und die
Testdatei in Fastra und VSCodium kontrollieren. Testtabs anschließend schließen.
