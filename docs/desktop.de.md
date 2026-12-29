# Desktop und Rust-CLI

[English](desktop.md) · [Deutsch](desktop.de.md) · [Übersicht](../README.de.md)

Stand 2026-12-29. Ziel ist eine gemeinsame Desktop-App für macOS, Linux und
Windows. Die grafische Übersicht wird der wichtigste Einstieg für die tägliche
Arbeit. Die interaktive Terminalansicht, die Shell-Funktion und die skriptfähige
CLI bleiben erhalten. Im Mittelpunkt stehen die schnelle Orientierung, leicht
auffindbare Aktionen und die Prüfung mehrerer GitHub-Veröffentlichungen.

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

**Desktop.** Ohne Pfad startet die App mit der Ordnerwahl. Ein Klick auf
den Ordnernamen oder ⌘O bzw. Strg+O wechselt den Ordner. Zuerst erscheinen
die Namen, dann der lokale Arbeitsstand und schließlich die gespeicherten
Remote-Stände. Mit **N** neu einlesen. Dabei bleiben Suche, Favoriten und
das ausgewählte Repo nach Möglichkeit erhalten. Die GitHub-Mehrfachauswahl
wird zurückgesetzt. Abbrechen verwirft den begonnenen Scan. Sprache und
Farbschema bleiben lokal gespeichert. Die Paletten
stehen in [theme.css](../desktop/theme.css). Das [Original-Icon](gitmaster-flash.png)
liefert die Motive für die App- und Fenstericons.

### Dateien vergleichen und lokal committen

Öffne **Änderungen & Commit** im Detailbereich, klicke auf einen Dateinamen
oder drücke **C**. Links siehst du die Dateien im Arbeitsverzeichnis und
die bereits für einen Commit vorgemerkten Fassungen. Eine Datei mit
weiteren Bearbeitungen erscheint in beiden Gruppen.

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
über der Fußleiste das gewählte Repo. **?** zeigt die Legende.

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
| `N`, `Q` | Lokal neu einlesen, beenden |

`--interactive` verlangt ein Terminal. `--list` oder eine Umleitung gibt
eine Tabelle aus, `--list --compact` eine Spaltenliste. In der Tabelle stehen
M, D, U und C für geändert, gelöscht, unversioniert und Konflikt. Ein
Ausrufezeichen kennzeichnet eine unvollständige Prüfung. Die Pfeile zählen
ausgehende und eingehende Commits.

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
offline immer `false`. Eine Sperre ergibt Exit-Code 1. Die Rust-CLI sendet
nichts. Die Offline-Demo im Browser arbeitet weiterhin ohne Netzwerkzugriff.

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
Vollständige Branch-Abdeckung, Worktree- und Submodulanalyse sowie der
Rechnervergleich bleiben vorerst in Python. Unter Windows wird ein Git-Prozess
direkt nach dem Start einem Job zugeordnet. Bereits vorher gestartete Kinder
können sich einem Abbruch entziehen.

Aus `~/.config/gitmaster_flash/config.json` liest der Kern `compact_from`,
`skip_dirs`, `sync_remote_names`, `sync_remote_hosts`, `publication_excludes` und
`git_timeout` (1–120 Sekunden). Ohne Datei gelten die Standardwerte.
Die Rust-Version schreibt diese Datei nicht.

**Prüfen.** `cargo test --locked` prüft den Scan und die CLI mit temporären
Git-Repos. `cargo test --workspace --locked` und `cargo build --workspace --locked`
beziehen Tauri ein. In einer grafischen Sitzung prüft
`cargo run --locked -p gitmaster-flash -- --smoke-test .` die eingebettete
Oberfläche mit mindestens einem lesbaren Repo in einem unsichtbaren Fenster.
Mit einem einzelnen geänderten Test-Repo wird zusätzlich der Dateivergleich
geprüft. Schreibaktionen bleiben im Test deaktiviert. Diesen Test auf jeder
Zielplattform ausführen. Ein lokaler Entwicklungsbuild
enthält keinen Installer und ist für lokale Tests vorgesehen.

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
Die Oberfläche ist ein Entwurf. Die folgenden Punkte beschreiben die weitere
Entwicklung, keine bereits ausgelieferte Desktop-Version.

## Bedienung und Gestaltung

- **Navigation.** Seitlich stehen Arbeitsansichten mit Trefferzahlen, Favoriten
  und später eigene Gruppen. Die Ansichten dürfen sich überschneiden. Filter
  für Pfad oder Branch sollen direkt beim Tippen wirken. Die heutige
  CLI-Pfadsuche behält ihren Vertrag. Ausgeblendete offene Punkte kenntlich machen.
- **Tabelle.** Ausgerichtete Spalten für Repo, Branch, lokalen Stand, Sync und
  GitHub. Sortierung auch nach Dringlichkeit, letztem Commit und offenen Commits.
  Konflikte und laufende Vorgänge vor gewöhnlichen Änderungen zeigen. Spalten
  verschiebbar, ein- und ausblendbar machen. Auswahl bei Aktualisierungen am
  tatsächlichen Repo halten und auf Wunsch zum nächsten offenen Punkt springen.
- **Details.** Dateien, Stashes, Branches, letzter Commit, Remotes, Messalter,
  Worktrees und Submodule. Unterschiede untereinander oder nebeneinander
  anzeigen. Direkt in der Commit-Auswahl einen Diff öffnen und die Auswahl
  erhalten. Zwischen Gesamtansicht, vorgemerkten und übrigen Änderungen wechseln.
- **Aktionen.** Ein gemeinsamer Katalog liefert Namen, Suchbegriffe, Wirkung,
  Voraussetzungen, Sperrgründe, Vorschau, Tastenkürzel und Bestätigung auf
  Deutsch und Englisch. Ihn für Menüs, Kontextmenüs, Hinweise, Hilfe und beide
  Befehlspaletten verwenden. Für unbekannte Begriffe die Folgen in einem Satz
  erklären. Rein lesende, lokale und veröffentlichende Aktionen unterscheiden.
- **Typografie.** Geist für Texte, Geist Mono für Branches, Commit-IDs, Diffs
  und Befehle. Ausgangswerte sind 16–20 px für Titel, 13–14 px für Tabellen und
  12–13 px für Zusatzinformationen. Zahlen bündig setzen. Zustand mit Text und
  Symbol ausdrücken. Kontrast, Fokus, Zoom und Bedienungshilfen je Plattform prüfen.
- **Platz.** Seitenbereiche einklappbar und in der Breite verstellbar machen.
  Fensterlage, Spalten, Dichte und Ansichten lokal merken. Protokoll und lange
  Vorgänge bei Bedarf unten öffnen. Ordner per Drag-and-drop hinzufügen.

## GitHub und Sicherheit

Die Arbeitsansicht `publish` bildet den Ausgangspunkt. GitHub-Dateistand,
Commit-Historie und privater Sync bleiben unabhängig. Gleicher Inhalt bei
anderer Historie ist möglich. Ausnahmen im Inhaltsvergleich müssen sichtbar
bleiben. Ein Inhaltsvergleich belegt kein veröffentlichtes Release.

1. Nur die gewünschten GitHub-Ziele aktualisieren. Vorher betroffene Repos
   und Umfang nennen. Fehlende, mehrdeutige oder nicht prüfbare Ziele,
   Änderungen und divergente Branches getrennt erklären.
2. Je Repo die ausgehenden Commits und Dateien, das Ziel und den Branch
   anzeigen. Wechselnde oder versteckte Auswahlen vor der Freigabe offenlegen.
3. Ausschließlich die gezeigten und ausdrücklich bestätigten Einträge
   verarbeiten. Unmittelbar vor jedem Push erneut abrufen und den geprüften
   Zustand abgleichen. Bei Abweichung die Freigabe verwerfen. Keine neuen
   Branches, Tags oder erzwungenen Historienänderungen.
4. Erfolg, übersprungene Einträge, Fehler und unklaren Ausgang getrennt
   zusammenfassen. Kein automatischer Wiederholungsversuch bei unklarem
   Ergebnis. Eine Gruppe ist keine atomare Transaktion.

Die [Git-Schutzregeln](security.de.md) gelten auch für Einzelaktionen,
Pull, Stashes und Commits. Fremde Vormerkungen erhalten. Dateivorschauen
starten keine externen Diff- oder Textconv-Treiber. Stapelaktionen für
lokales Einlesen und gezielten Fetch getrennt anbieten. Releases und Tags
sind ein möglicher späterer, eigener Prüfbereich.

## Architektur und Umstieg

| Teil | Ziel |
|---|---|
| Rust-Kern | GUI-freie Bibliothek für Scan, Vergleiche, Aufträge, Abbruch, Aktionsplan, Freigaben und Git-Aufrufe |
| Desktop | Tauri 2 mit gemeinsamem JavaScript, HTML und CSS. Plattformabhängige Integration an den Rändern |
| Terminal | Ratatui und Crossterm für die interaktive Ansicht, Clap für die CLI, Serde für JSON |
| Git | Installiertes Git über einen nicht interaktiven Adapter mit Zeitgrenzen, Prozessbesitz und redigiertem Protokoll |
| Übergang | Python als Referenz für Tests und zunächst als übertragbarer SSH-Helfer |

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

### Terminal und Dokumentation

Leertaste für Aktionen, `/` für Repos, `?` für Tastenhilfe. Direkte Kürzel und
Enter für den Ordnerwechsel erhalten. Home, Ende und Seitenwechsel ergänzen.
Die Fußzeile auf Navigation und passende Aktionen kürzen. Namen in der Mitte
kürzen, damit Treffer und Fortschritt sichtbar bleiben. Kompaktansicht nach
Platz und Repo-Anzahl wählen. Das Protokoll klein halten und mit Tab öffnen.
Keinen Fokus in unsichtbaren Bereichen erlauben. Fehler sichtbar halten.
Listenbreiten und Statusmarken einmal pro Änderung berechnen. Große Diffs erst
bei geänderter Breite oder geändertem Inhalt erneut umbrechen.

In beiden Sprachen den Einstieg mit kurzen Arbeitsabläufen, Symbollegende und
den wichtigsten Tasten vereinfachen. Die vollständige Tabelle in den
Oberflächenleitfaden übernehmen. Pfeiltasten je Layout, die Tasten 1/2/3 für
Diff-Ebenen sowie N, U und R nebeneinander erklären. Technische Details im
Sicherheitsleitfaden pflegen.

### Reihenfolge und Abnahme

Der gemeinsame Scan, Kompaktansicht, Dateivergleich, lokale Commits und der erste
GitHub-Ablauf in der Desktop-App sind umgesetzt. Die automatisierten
Übertragungstests verwenden lokale Testziele. Noch ausstehend sind unter
anderem die Prüfung mit einem echten GitHub-Testprojekt und die weiteren
Git-Aktionen im Terminal. Die folgenden Punkte bleiben der Maßstab für
den vollständigen Umstieg.

1. Python-Verhalten, [JSON](json-format.de.md), Exit-Codes, Pfadidentität und
   Sicherheitsfälle als sprachunabhängige Vergleichstests sichern.
2. Auf allen drei Systemen den ersten Rust-Scan gleichzeitig über CLI und
   Desktop-Tabelle prüfen. Lokales Test-Remote, Pfade mit Sonderzeichen,
   Diff, Auswahl nach erneutem Scan und Abbruch einbeziehen.
3. Vollständige Analyse, progressive Ergebnisse, Inspektor, Aktionen und
   Rechnervergleich gemeinsam ausbauen. Auch Unterschiede seit dem Start
   sichtbar machen. Große Tabellen nur im sichtbaren Bereich zeichnen.
4. Schreibende Aktionen erst nach Referenzvergleich übernehmen. Im lokalen
   Test muss eine Änderung nach der Vorschau den Push verhindern. Bei
   unverändertem Stand darf nur der geprüfte Branch übertragen werden.
5. Interaktive Terminaloberfläche migrieren. SSH ohne zusätzliche Installation
   auf dem Ziel sowie bestehende Konfiguration und Shell-Funktionen bewahren.
6. Installationspakete, Signaturen, Updates und Bedienung auf macOS, Linux und
   Windows prüfen. Zielarchitekturen sind zunächst Apple Silicon, Linux x64
   und Windows x64/ARM64. Intel-Macs und Linux ARM64 nach Bedarf prüfen.

Optionale Ergänzungen sind eine Menüleistenanzeige, eigene Gruppen,
kontrastreiche Farbschemata sowie die Prüfung von Releases. Die Terminalversion
bleibt während der Entwicklung nutzbar.
