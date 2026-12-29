# Desktop-Entwurf und Entwicklungsplan

[English](desktop.md) · [Deutsch](desktop.de.md) · [Übersicht](../README.de.md)

Stand 2026-12-29. Ziel ist eine gemeinsame Desktop-App für macOS, Linux und
Windows. Die grafische Übersicht wird der wichtigste Einstieg für die tägliche
Arbeit. Die interaktive Terminalansicht, die Shell-Funktion und die skriptfähige
CLI bleiben erhalten. Im Mittelpunkt stehen die schnelle Orientierung, leicht
auffindbare Aktionen und die Prüfung mehrerer GitHub-Veröffentlichungen.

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
| Desktop | Tauri 2 mit gemeinsamem TypeScript, HTML und CSS. Plattformabhängige Integration an den Rändern |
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
