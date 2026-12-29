# Installation

[English](installation.md) · [Deutsch](installation.de.md) · [Übersicht](../README.de.md)

## Desktop-App und Rust-Terminal

Die [Startanleitung](desktop.de.md) beschreibt den Build aus dem Quellcode.
Bei einem portablen Paket den gesamten Ordner entpacken und Git im Suchpfad
bereitstellen. Auf dem Mac öffnet man `Gitmaster Flash.app`, unter Linux
`gitmaster-flash` und unter Windows `gitmaster-flash.exe`. Das Terminalprogramm
startet mit `gmf-rs` bzw. `gmf-rs.exe` und dem gewünschten Projektordner.
Unter Linux sind GTK 3, WebKitGTK 4.1 und Zenity für die App erforderlich.
Windows verwendet WebView2. Der optionale Modus `--classic` benötigt Python
mit curses. Die Installationsskripte unten ändern die Rust-Version nicht.

### Installieren und aktualisieren

Auf dem Mac das DMG öffnen und **Gitmaster Flash.app** nach **Programme**
ziehen. Für das Terminal bei Bedarf `gmf-rs` und `gmf-rs.zsh` zusammen in
einen eigenen Ordner kopieren. Mit `source /pfad/zum/ordner/gmf-rs.zsh`
steht in Zsh die Funktion `gmfr` mit Verzeichniswechsel zur Verfügung.

Für ein Update die App beenden und die App bzw. den entpackten Programmordner
ersetzen. Zum Entfernen die App und die separat kopierten Programme löschen.
Die lokal gespeicherten Ordner-Tabs und Einstellungen bleiben dabei erhalten.
Ein über die Linux-Paketverwaltung installiertes Paket dort aktualisieren
oder entfernen.

### macOS-Paket aus dem Quellcode bauen

Rust, die Tauri-CLI und die Xcode-Werkzeuge werden vorausgesetzt. Bei einem
eigenen `CARGO_TARGET_DIR` den Release-Pfad entsprechend anpassen.

```sh
cargo build --release --locked --workspace
cargo tauri build --bundles app
./package-macos.sh --check target/release check-output
```

Die Prüfung nutzt eine Kopie und ein lokales Test-Repo. Jeder Lauf braucht
einen neuen Ausgabeordner. Zum Signieren `SIGN_IDENTITY` auf die Developer-ID
und `NOTARY_PROFILE` auf den Namen des Schlüsselbundprofils setzen.
`./package-macos.sh --notarize target/release signed-output` übermittelt
zuerst die signierte App und CLI, anschließend das signierte DMG an Apple.
Das Skript prüft Tickets und Gatekeeper und legt `Gitmaster-Flash.dmg` im
Ausgabeordner ab.

## Python-Terminal

Die Python-Version benötigt Python 3.9+, Git 2.36+ und ein UTF-8-Terminal mit
curses. Das Programm verwendet die Standardbibliothek. Das Checkout oder
entpackte Quellarchiv dauerhaft am selben Ort ablegen.

Aus diesem Ordner startet `python3 gitmaster_flash.py ~/projekte` das
Programm direkt. Enter gibt den ausgewählten Repo-Pfad aus. Die optionale
Shell-Funktion `gmf` startet dasselbe Programm und wechselt anschließend
in der aufrufenden Shell in dieses Verzeichnis.

## Shell-Funktion registrieren

Den passenden Befehl mit dem eigenen Benutzer ausführen.

```sh
./install.sh          # unter macOS standardmäßig Zsh
./install-linux.sh    # unter Linux Bash, Fish oder Zsh aus $SHELL
```

Beide Einstiegsskripte verwenden denselben Installer. Unter Linux wählt auch
`./install.sh` die Shell über `$SHELL`. Mit `--shell bash`, `--shell fish`
oder `--shell zsh` lässt sich die Shell ausdrücklich angeben.
`--shell auto` übernimmt `$SHELL` auch unter macOS.

Bei beiden Skripten führt `--check` nur die Laufzeitprüfungen und Selbsttests
aus. Bei der regulären Installation laufen diese Prüfungen, bevor Dateien
für die Registrierung geschrieben werden. Fehlende Systempakete über die
Paketverwaltung des Systems installieren.

| Shell | Verwendete Dateien |
|---|---|
| Zsh | Ein markierter Block in `${ZDOTDIR:-$HOME}/.zshrc` bindet `gmf.zsh` aus dem Projekt ein. |
| Bash | Ein markierter Block in `$HOME/.bashrc` bindet `${XDG_CONFIG_HOME:-$HOME/.config}/gitmaster_flash/shell/gmf.bash` ein. |
| Fish | Lädt `${XDG_CONFIG_HOME:-$HOME/.config}/fish/functions/gmf.fish` automatisch. |

Eine neue Shell starten, um die Funktion zu laden. Mit `gmf --version` die
Registrierung prüfen und dann `gmf ~/projekte` ausprobieren. Der Wrapper
gibt den Exit-Code des Programms an aufrufende Skripte weiter.

Interaktive Bash-Shells ohne Login lesen `.bashrc`. Für Login-Shells
muss das Login-Profil `.bashrc` laden, damit `gmf` verfügbar ist.

## Bestehende Installationen und verschobene Checkouts

Der Installer erhält funktionierende Registrierungen für dasselbe Checkout,
darunter erkannte direkte Zsh-Source-Zeilen und bislang verwaltete
Linux-Zsh-Wrapper. Ein erneuter Lauf lässt identische Dateien unverändert.
Für jede geänderte Startdatei legt der Installer eine datierte
`.gmf-backup-*`-Kopie an. Benutzer- und Konfigurationsordner müssen absolute
Pfade haben.

Der Installer liest Startdateien, ohne deren Befehle auszuführen. Er bricht bei
einem Alias für `gmf`, einer fremden Registrierung, einem widersprüchlichen
Wrapper oder einer nicht belegten Einfügeposition ab. Hängt die Registrierung von dynamisch geladenen
Dateien ab, lässt sie sich in einer neuen Shell mit `gmf --version` prüfen.
Vor dem Bearbeiten die Meldung und die bezeichnete Datei prüfen. Nach dem
Verschieben eines Checkouts eine direkte Zsh-Source-Zeile auf den neuen Pfad
umstellen. Bei einer verwalteten Installation den zugehörigen Installer-Block
und gegebenenfalls den von ihm eingebundenen generierten Wrapper entfernen,
danach den Installer vom neuen Pfad aus starten. Bei Fish genügt das Entfernen
der automatisch geladenen Datei. Andere Shell-Konfiguration bleibt erhalten.

## App-Tasten auf dem Desktop

App-Tasten verwenden unter macOS `open -a` und unter Linux einen absoluten
Pfad zu einem ausführbaren Starter. Das ausgewählte Repository wird als ein
Ordnerargument übergeben. Die App-Taste meldet den Exit-Code des Starters
und eine begrenzte Diagnose. Ein erfolgreicher Exit bezieht sich auf den
Starterprozess. App-Tasten benötigen eine lokale Desktopsitzung. Die
[Konfiguration](configuration.de.md) beschreibt die Einstellung `apps`.
