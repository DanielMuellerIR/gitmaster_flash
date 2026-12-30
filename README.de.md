<p align="center">
  <img src="docs/gitmaster-flash.png" width="88" alt="Projekt-Icon von Gitmaster Flash">
</p>

<h1 align="center">Gitmaster Flash</h1>

**🌐 Sprache / Language:** [English](README.md) · [Deutsch](README.de.md)

Gitmaster Flash zeigt die Git-Repositories eines Ordners in einem Fenster
auf **macOS, Windows und Linux**. Du siehst, wo noch Änderungen offen sind,
welche Branches voraus sind und in welchen Projekten Stashes liegen.
Wähle ein Repo aus, um seine Dateien direkt in der Übersicht zu prüfen.

[Releases](https://github.com/DanielMuellerIR/gitmaster_flash/releases) ·
[Installation](docs/installation.de.md) · [Desktop-Leitfaden](docs/desktop.de.md)

![macOS-Übersicht mit drei Ordner-Tabs, Branches und Remote-Status für 16 Repositories sowie den Änderungen in atlas-shop](docs/screenshots/macos.de.png)

## Erste Schritte

Installiere Git und wähle bei den Releases das Paket für dein System.
Die Desktop-App läuft ohne Python.

| Plattform | Paket | Start |
| --- | --- | --- |
| macOS · Apple Silicon | DMG | Ziehe **Gitmaster Flash.app** nach **Programme**. |
| Windows · x64 oder ARM64 | Setup-EXE oder portables ZIP | Starte den Installer oder entpacke das ZIP und öffne `gitmaster-flash.exe`. Die App braucht WebView2. |
| Linux · x64 | DEB oder AppImage | Installiere das DEB oder mache das AppImage ausführbar und starte es. Die App verwendet GTK 3, WebKitGTK 4.1 und Zenity. |

Du kannst die App auch [aus dem Quellcode bauen](docs/desktop.de.md#rust-version-starten).
Um die Oberfläche mit Beispieldaten auszuprobieren, öffne [desktop/index.html](desktop/index.html)
lokal im Browser. Die Vorschau kann keine Git-Befehle ausführen.

## Repositories mit offenen Änderungen finden

Öffne einen Ordner mit mehreren Repositories. Im **macOS**-Bild oben
grenzt **Änderungen** die Liste von 16 Repos auf sieben mit lokalen
Änderungen oder Stashes ein. Wählst du **atlas-shop** aus, siehst du
rechts drei geänderte Dateien, zwei Stashes und die ausstehenden Commits.

Mit **+** öffnest du einen weiteren Ordner. Jeder Tab merkt sich
Arbeitsbereich, Suche und Scrollposition. Beim Zurückwechseln siehst du
sofort den letzten Stand. Liegt das Einlesen mindestens fünf Minuten
zurück, prüft die App den Ordner im Hintergrund erneut.

- **N** liest die lokalen Dateien und gespeicherten Git-Referenzen neu ein. Mit **U** rufst du Daten von einem Remote ab.
- **⌘K** auf dem Mac oder **Strg+K** unter Windows und Linux öffnet die Aktionen.
- **Rechnervergleich** vergleicht den aktuellen Ordner mit einem gespeicherten Stand oder per SSH mit einem anderen Rechner.

## Änderungen prüfen und Dateien für den Commit auswählen

Drücke **C** oder klicke auf eine Datei, um **Änderungen & Commit** zu
öffnen. Im **Windows**-Beispiel entfallen ab einem Bestellwert von 50 die
Versandkosten. **Nebeneinander** zeigt den alten und den neuen Code.
Nur die Testdatei ist für den Commit vorgemerkt und angekreuzt.
Die Änderung an `checkout.js` liegt noch im Arbeitsverzeichnis.

![Windows zeigt zwei Fassungen von checkout.js nebeneinander und checkout.test.js als Auswahl für den Commit](docs/screenshots/windows.de.png)

Mit **↑** und **↓** wechselst du die Datei. Die **Leertaste** zeigt die
Arbeitsdatei. Merke die gewünschten Dateien vor, prüfe die Auswahl unter
**Vorgemerkt**, gib eine Nachricht ein und bestätige den lokalen Commit.

## Einen Stash vor dem Wiederherstellen prüfen

Mit **Z** öffnest du **Stashes verwalten**. Im **Linux**-Beispiel liegen
zwei Stashes auf demselben Branch. Klicke auf eine Datei, um ihre Änderungen
anzusehen. Das Häkchen wählt den gesamten Stash aus. **Anwenden & behalten**
stellt die Änderungen wieder her und lässt den Stash in der Liste.

![Linux im dunklen Design mit der Änderung der Versandkosten in einem von zwei Stashes auf feature/shipping](docs/screenshots/linux.de.png)

## Veröffentlichen und aktualisieren

Unter **GitHub → Ausstehend** wählst du Repos aus und öffnest die **Vorschau**.
Prüfe für jeden Branch die Commits und Pfade, bevor du die Ziele auf GitHub
abgleichst und die Veröffentlichung bestätigst. Details stehen im
[Leitfaden zu Übertragungen und Schutzregeln](docs/security.de.md).

Unter **App-Updates** kannst du manuell nach Updates suchen, die tägliche
Suche abschalten und bei [unterstützten Installationen](docs/desktop.de.md#app-updates)
signierte Updates installieren.

## Terminal

Das Rust-Terminal `gmf-rs` nutzt auf allen drei Plattformen denselben
Scanner wie die Desktop-App. Du kannst es interaktiv oder in Skripten verwenden.

```sh
gmf-rs .
gmf-rs --list --view publish .
gmf-rs --json . > scan.json
```

[Desktop und Rust-CLI](docs/desktop.de.md) · [Python-CLI](docs/cli.de.md)

<details>
<summary>Python-Terminal für macOS und Linux · Installation, Tasten und Beispiele</summary>

![Kompakte Python-Terminalansicht mit dem Befehlsprotokoll darunter](docs/compact.de.svg)

### Schnellstart mit Python

Vorausgesetzt sind Python 3.9+, Git 2.36+ und ein UTF-8-Terminal mit curses
unter macOS oder Linux. Die Demo läuft aus einem Checkout oder entpackten
Quellarchiv.

```sh
python3 gitmaster_flash.py --demo
```

Die Demo arbeitet mit temporären Beispiel-Repositories. Die Abbildung oben
stammt aus einem echten Demo-Lauf in einem Pseudoterminal.

Die Shell-Funktion aus dem Projektordner mit dem eigenen Benutzer installieren.

```sh
./install.sh          # macOS, Zsh
./install-linux.sh    # Linux, Bash, Fish oder Zsh
```

Danach in einer neuen Shell `gmf ~/projekte` oder `gmf` für den aktuellen
Ordner ausführen. Mit geladener Shell-Funktion beendet Enter die Übersicht und
wechselt in das ausgewählte Repository. Der Direktaufruf lautet
`python3 gitmaster_flash.py ~/projekte`. Die [Installationsanleitung](docs/installation.de.md)
beschreibt die Shell-Auswahl, vorhandene Registrierungen und die Startdateien.

### Repo-Übersicht

Repositories mit Handlungsbedarf stehen zuerst. Die Detailansicht zeigt
Dateizahlen, Branch und Remotes. Bei mehr als 20 Repositories startet eine
kompakte Spaltenansicht. `M` wechselt die Darstellung, `/` filtert nach
Repo-Pfad und `B` wählt eine Arbeitsansicht für lokale Änderungen, eingehende
Commits oder ausstehende Veröffentlichungen.

![Detailansicht mit Dateizahlen, Branches und Remotes](docs/overview.de.svg)

Mit `A` lassen sich Dateiänderungen im Arbeitsbaum, Index oder zusammen prüfen,
mit `C` ein Commit aus ausgewählten Pfaden vorbereiten. `S` gliedert Stashes
nach Dateien. `W` und `O` zeigen verwandte Worktrees und den Zustand der
Submodule. `R` aktualisiert den Remote-Status im Hintergrund. Die Liste bleibt
dabei bedienbar. Das Befehlsprotokoll hält die Git-Aktionen der Sitzung fest.
Der [Leitfaden zur Oberfläche](docs/interface.de.md) beschreibt die Ansichten.

Pull, Push und GitHub-Veröffentlichung verwenden Vorschauen oder Rückfragen,
die an den geprüften Repo-Zustand gebunden sind. Der [Leitfaden zu Übertragungen
und Schutzregeln](docs/security.de.md) erläutert die Bedingungen und die
Auswirkungen eines Fetchs.

### Bedienung

Die Fußzeile zeigt häufige Kürzel. `H` öffnet die Hilfe zu Git-Aktionen und
das Befehlsprotokoll. Buchstabentasten funktionieren in Groß- und Kleinschreibung.

| Taste | Aktion |
|---|---|
| ↑ / ↓ | Repo auswählen |
| → / ← | auf-/zuklappen (Dateien mit M/D/U/C, Stashes) |
| / | nach Repo-Pfad filtern |
| , | Einstellungen ansehen und bearbeiten |
| B | Arbeitsansicht wählen, unabhängig von der Pfadsuche |
| M | zwischen Kompakt- und Detailansicht umschalten |
| Tab | Fokus ins Befehlsprotokoll und zurück |
| ⏎ | beenden und in den Repo-Ordner wechseln (braucht den `gmf`-Wrapper) |
| E | Repo in einer konfigurierten App öffnen (eigene in `config.json` eintragen) |
| A | Änderungen Datei für Datei in einem rein lesenden Diff-Betrachter prüfen |
| C | Commit-Hilfe mit Auswahl-Vorschlägen |
| L | Pull-Remote wählen (oder erst alle fetchen), Vorschau und bestätigter Fast-Forward |
| P | aktuellen Branch sicher zum privaten Sync-Remote pushen |
| G | ausgehende GitHub-Commits und Dateien prüfen, dann mit J ⏎ bestätigen |
| H | Befehlsprotokoll dieser Sitzung und Git-Sicherheitsregeln anzeigen |
| W | Worktree-Familie samt registrierten Pfaden außerhalb der Scan-Wurzel ansehen |
| O | Submodul-Verweise, Inhalt und Initialisierung ansehen |
| I | Repo-, Remote- und Branch-Details, dort `T` Remote prüfen, `X` Remote entfernen (nicht rückgängig machbar) |
| S | Stashes nach Dateien ansehen oder einzeln/alle anwenden, poppen oder löschen |
| R | sichere Remotes im Hintergrund fetchen, während die Liste bedienbar bleibt |
| N | ausgewähltes Repo nur lokal neu lesen |
| U | ein Remote des ausgewählten Repos abrufen |
| X | Hintergrund-Fetch stoppen und fertige Ergebnisse behalten |
| Q | beenden |

### Kommandozeile

```sh
gmf ~/projekte --list --view changes
gmf ~/projekte --json > snapshot.json
gmf ~/projekte --diff buildbox:~/projekte
gmf --compare before.json after.json
```

Lokale Scans und Berichte können ohne curses-Oberfläche laufen. Ein
SSH-Vergleich überträgt den Programmcode an den anderen Rechner, der dafür
Python und Git braucht, und liest den Repo-Zustand von dort zurück. Snapshots
können lokale Pfade sowie Namen von Branches und Remotes enthalten. Der [CLI-Leitfaden](docs/cli.de.md) beschreibt
Schalter, Exit-Codes, Datei-Diffs und Stashes.
Das [JSON-Format](docs/json-format.de.md) dokumentiert Snapshots und Befunde.

</details>

## Einstellungen und Entwicklung

- [Desktop und Rust-CLI](docs/desktop.de.md) erklärt den Start, die aktuelle Funktionsauswahl und den Entwicklungsplan. Die Offline-Demo öffnet sich über `desktop/index.html`.
- Die [Konfiguration](docs/configuration.de.md) führt alle Einstellungen auf und erklärt die Auswahl von Remotes und Apps.
- Die [Laufzeitprüfungen](docs/runtime-support.de.md) nennen geprüfte Python- und Git-Kombinationen und zeigen, wie sich die Prüfungen wiederholen lassen.
- [Architektur und Entwicklung](docs/architecture.de.md) beschreibt Tests, Demo-Bilder und Quellarchive.
- Das [Änderungsprotokoll](CHANGELOG.de.md) führt die Änderungen der Releases auf.

## Name

Eine Anspielung auf Grandmaster Flash und seine schnellen Wechsel zwischen Schallplatten.

## Lizenz

Gitmaster Flash steht unter der [WTFPL](LICENSE). Das Quellarchiv enthält
eigenen Code, Tests und Dokumentation. Git, Python und curses kommen vom
System. Die Schriften Geist und Geist Mono in der Desktop-App stehen unter
der [SIL Open Font License 1.1](desktop/fonts/Geist-OFL.txt).
