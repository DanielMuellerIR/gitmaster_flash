# Änderungsprotokoll

[English](CHANGELOG.md) · [Deutsch](CHANGELOG.de.md)

Diese Datei fasst ausgewählte Änderungen nach Version zusammen. Der vollständige
Verlauf steht im Git-Log.

## [0.34.8]

- Die Desktop-App und das Rust-Terminal für macOS, Windows und Linux zeigen mehrere Repositories, lokale Änderungen, Stashes und den Stand der Remotes.
- Ordner-Tabs öffnen den letzten Arbeitsbereich sofort. Ab fünf Minuten prüft die App den Ordner beim Wechsel im Hintergrund.
- Dateien vergleichen, Änderungen vormerken, lokal committen und Stashes vor dem Anwenden prüfen. Mehrere GitHub-Repositories lassen sich nach einer Vorschau gemeinsam veröffentlichen.
- Gespeicherte Stände oder Rechner per SSH vergleichen. Die Desktop-App prüft signierte Updates über GitHub Releases.
- SSH-Aliase trennen, kodierte SSH-Autoritäten ablehnen und dekodierte SSH-Pfade vergleichen. Startdateien und ältere Snapshots genauer prüfen.

## [0.34.7]

- Die Remote-Prüfung berücksichtigt explizite SSH-Ports und unterscheidet absolute
  Pfade von Pfaden im Home-Verzeichnis des SSH-Kontos.
- Der Installer erkennt Alias-Befehle in Anführungszeichen und nach Zuweisungen.
  Er akzeptiert ANSI-C-Quotes in den Werten unabhängiger Aliase.
- Der Snapshot-Vergleich begrenzt den Aufwand für mehrdeutige Fehlermeldungen.
- Das Befehlsprotokoll kennzeichnet den Abbruch eines laufenden Git-Befehls.
- Die Remote-Prüfung behandelt ungültige Hosts, Ports und URL-Formate einheitlich.
- Ein abgebrochener Hintergrund-Fetch wartet nur begrenzt auf die Ausgaben
  seiner Git-Unterprozesse.
- Der Installer erkennt Alias-Definitionen in weiteren Schreibweisen und
  hält bei einer mehrdeutigen Registrierung an.

## [0.34.6]

- Die Kommandozeilenhilfe (`--help`) von Hauptprogramm und Installer richtet sich
  nach der aktiven UI-Sprache (`--lang`, `config.json` oder `$LC_ALL` / `$LANG`).
- Konfigurationswarnungen auf `stderr` erscheinen vollständig auf Englisch oder
  Deutsch ohne Sprachmischung.
- Verbleibende ASCII-Umlaute in deutschen Vergleichsmeldungen korrigiert und
  dieses deutsche Änderungsprotokoll ergänzt.

## [0.34.5]

- Remote-Prüfungen nutzen einen gemeinsamen Adressparser für SSH-Kurzform, IPv6
  und URL-Syntax. Gesperrte Ziele liefern für Vergleiche weiterhin Fingerabdrücke.
- Fehlgeschlagene Wurzelprüfungen bei SSH-Vergleichen beenden mit Exit-Code 2.
  Datei-, Worktree- und Stash-Ansichten behandeln geänderte oder unlesbare
  Einträge, ohne die Hauptansicht zu verlieren.
- Bei direktem Terminalaufruf wird das gewählte Repository nach dem Verlassen des
  Alternativbildschirms ausgegeben. Der Installer akzeptiert gewöhnliche Aliase in
  Startdateien und arbeitet auch mit aktiviertem Python-Safe-Path.

## [0.34.4]

- Scans melden unzugängliche Ordner und behalten den letzten vollständigen
  TUI-Snapshot. CLI-Scans beenden mit Exit-Code 1 und SSH-Vergleiche mit Exit-Code 2
  ohne Teilergebnis.
- Englische und deutsche Texte liegen in einem eigenen Modul, das im
  Release-Archiv und im per SSH übertragenen Quelltext enthalten ist.

## [0.34.3]

### Behoben

- Scans melden beschädigte Worktree-Pfade und verwenden dieselbe Stash-Anzahl wie
  die Detailansicht.
- Datei-Diffs zeigen vorgemerkte Löschungen im kombinierten Modus.
  Snapshot-Vergleiche akzeptieren unbekannte Branch-Abdeckung auch ohne Zähler.
- Remote-Prüfungen wahren URL-Grenzen, lehnen überlappende Entfernungs-Namensräume
  ab und binden Fetch-Aktualisierungen an die vor dem Netzaufruf beobachtete
  Tracking-Ref.
- Die Index-Bereinigung gibt jede Sperre genau einmal frei. Der Editor-Starter
  meldet den Exit-Status auch ohne verfügbare Diagnoseausgabe.
- Die Shell-Registrierung schützt fortgesetzte Bash-Definitionen und gibt einen
  verlustfreien Aktivierungsbefehl aus. Der Zsh-Wrapper räumt nach einem
  fehlgeschlagenen Aufruf sauber auf.
- Die Kompaktansicht weist nur bei genau einem öffentlichen Remote auf den
  GitHub-Veröffentlichungsstand hin.

## [0.34.2]

### Geändert

- Die Einstiegspunkte für macOS und Linux nutzen denselben Installer. Beide
  unterstützen `--check`, und Linux-Zsh nutzt bei neuen Registrierungen den
  gemeinsamen Zsh-Wrapper. Erkannte bestehende Registrierungen laufen weiter.
- Die Projektübersicht verlinkt getrennte Leitfäden für Installation, Oberfläche,
  Konfiguration, Kommandozeile und Entwicklung auf Englisch und Deutsch.
- Quellarchive behalten Installer, Selbsttests und zugehörige Dokumentation.
  Repository-Workflow-Metadaten bleiben vom Archiv ausgeschlossen.

### Behoben

- Die Shell-Funktion `gmf` erhält Repository- und Dateiargumente bei
  Kommandozeilen-Diff-Vorschauen.
- Übertragungsprüfungen erkennen geänderte Submodule auch dann, wenn das
  Repository sie per Konfiguration ignoriert.

## [0.34.1] - 2026-11-15

### Behoben

- Rechnervergleiche behandeln übereinstimmenden GitHub-Inhalt auch bei
  abweichender Commit-Historie als aktuell. Rohzähler bleiben verfügbar.
- Fehlgeschlagene GitHub-Inhaltsprüfungen melden betroffene Seite, Remote und
  Fehler, auch bei aktivem Arbeitsansicht-Filter oder gleichzeitigem Fetch-Fehler.

## [0.22.17] - 2026-10-03

### Behoben

- Das Entfernen von Remotes lehnt eigene oder geteilte Tracking-Namensräume ab.
  Remote-Namen und Refs bewahren Unicode-Zeilentrenner.
- Einstellungen halten den gewählten Eintrag auch auf Fünf-Zeilen-Terminals
  sichtbar.
- Ein Hangup beim Ablegen eines Releases schließt Archiv und Prüfsumme ab oder
  rollt das Paar vor dem Aufräumen zurück.
- JSON maskiert ungepaarte Surrogates und lässt gewöhnliches Unicode lesbar.

## [0.22.16] - 2026-10-02

### Behoben

- Übertragungsprüfungen nutzen die wirksame Git-Konfiguration. Vorschauen für das
  Entfernen von Remotes zählen den ursprünglichen Commit-Graphen und nutzen das
  tatsächliche Upstream-Remote.
- Kleine Terminals halten die gewählte Einstellung sichtbar, und kompakte
  Statusmarken zeigen bei genug Platz vollständige Voraus-/Zurück-Zähler.
- Ungültiges UTF-8 in der Konfiguration fällt auf Standardwerte zurück.
  GitHub-Links bewahren gültige URL-Escapes. Der Zsh-Wrapper erhält Pfade mit
  abschließenden Zeilenumbrüchen.
- Das Release-Skript archiviert genau den geprüften Commit und schützt Archiv und
  Prüfsumme beim Ablegen gegen Unterbrechungen.
