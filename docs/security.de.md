# Git-Übertragungen und Schutzregeln

[English](security.md) · [Deutsch](security.de.md) · [Übersicht](../README.de.md)

Fetch, Pull und Push verwenden geprüfte Ziele und eindeutige Refs. Die Schutzregeln gelten für Aktionen aus Gitmaster Flash.

## Rust-Version

[Desktop-App und Rust-CLI](desktop.de.md) lesen beim Start und in der
Vorschau ausschließlich lokale Git-Daten. Beide bieten getrennte Schritte
zum Abruf bei GitHub und zur Veröffentlichung. Der normale Listen- und JSON-Scan
bleibt lokal. Ein SSH-Vergleich erfordert eine eigene Anforderung. Der explizite Einstieg `--classic` verwendet die
bisherigen Python-Regeln einschließlich seiner Fetch-Optionen.
Ab „Fetch und Scan-Zustand“ beschreibt dieser Leitfaden die Python-Version.

- Die aktuelle Arbeitskopie braucht einen sauberen, benannten Branch und
  genau ein eindeutiges GitHub-Ziel. Unterstützt sind Standardzuordnungen
  und gleichlautende Fetch- und Push-Adressen in den Formen
  `https://github.com/owner/repo.git`, `git@github.com:owner/repo.git` oder
  `ssh://git@github.com/owner/repo.git`. Die Endung `.git` ist optional.
  Der gleichnamige Zielbranch muss bereits lokal als Tracking-Ref vorliegen.
- Verknüpfte Arbeitskopien, Teilklone, Submodule, erkannte Git-LFS-Verweise
  und abweichende Transportkonfigurationen können die Übertragung sperren.
  Die Prüfung berücksichtigt auch eine separate `config.worktree`.
  Berührt die ausgehende Historie einen unter `publication_excludes`
  ausgeschlossenen Pfad, bleibt das Repo gesperrt. Prüfe vor dem Senden
  die Inhalte selbst. Die Liste der Commits und Pfade ersetzt keine Prüfung
  auf vertrauliche Daten.
- Der Abruf nutzt ein temporäres Bare-Repo mit Zugriff auf lokale Git-Objekte.
  Die App übernimmt keine Git-Hooks oder URL-Umschreibungen. SSH verlangt
  einen bekannten Hostschlüssel und eine Anmeldung ohne Rückfrage. Für
  HTTPS übernimmt die App aus der globalen oder systemweiten Konfiguration
  nur die Helfernamen `osxkeychain`, `manager`, `manager-core`, `wincred`,
  `libsecret`, `cache` und `store` ohne weitere Argumente.
- Der abgerufene Branch muss mit dem gespeicherten Stand übereinstimmen.
  Bei einer Abweichung zuerst außerhalb der Rust-App abrufen, den Verlauf
  prüfen und mit `N` neu einlesen. Nur die ausdrücklich gewählten, geprüften
  Einträge kommen in die einmalige Systemabfrage. Unmittelbar vor jedem
  Push prüft die App nochmals den Zielbranch und die lokale Arbeitskopie.
  Währenddessen keine parallelen Änderungen vornehmen.
- Der Push sendet die feste Commit-ID an genau einen Branch. Ein
  Vorfahrentest sichert Fast-Forward, die zusätzliche Lease bindet den Push
  an die erwartete Ziel-ID. Tags und neue Branches werden nicht übertragen.
  Nach Erfolg kann die Nachführung des lokalen Tracking-Refs scheitern.
  Dann genügt ein Abruf. Bei unklarem Ausgang vor einem neuen Versuch den
  Serverstand klären. Die App wiederholt den Push nicht automatisch.

### Abruf und privater Sync

Die Vorschau bezieht sich auf den aktuellen lokalen Branch und einen
gleichnamigen, schon vorhandenen direkten Tracking-Ref. Nur eindeutige
Standardzuordnungen mit identischen Fetch- und Push-Adressen kommen infrage.
Private Ziele unterstützen einfache SSH- und HTTPS-Adressen ohne eingebettete
Zugangsdaten. Andere Ports, URL-Umschreibungen und Sonderkonfigurationen
können die Aktion sperren. Für Pull und privaten Push muss der Host in
`sync_remote_hosts` stehen. GitHub und seine Subdomains sind ausgeschlossen.
Bei einem SSH-Alias muss dieser auf den beabsichtigten Server zeigen.

- Ein bestätigter Abruf darf Objekte in der lokalen Objektdatenbank ablegen.
  Ein isoliertes Bare-Repo holt nur den gezeigten Branch. Der bestehende
  Tracking-Ref darf nur auf einen Nachfolger wechseln. Die App verwendet
  seine erwartete alte ID und folgt keinen symbolischen Verweisen.
- Pull und privater Push setzen eine saubere Arbeitskopie voraus. Unmittelbar
  vor der Übernahme werden Ziel, Branch, HEAD und der erwartete Serverstand
  erneut geprüft. Pull übernimmt genau den geprüften Commit als Fast-Forward,
  ohne Autostash und ohne ignorierte Dateien zu überschreiben. Der Push
  schützt die Ziel-ID mit einer Lease. Öffentliche GitHub-Ziele bleiben im
  getrennten Veröffentlichungsablauf.
- Ein abgebrochener Stapel lässt bereits abgeschlossene Abrufe bestehen.
  Die Prüfung des nächsten Repos ist unabhängig. Keine Aktion wird nach
  einem unklaren Ausgang automatisch wiederholt.

### Lokale Änderungen in der Desktop-App

Die Regeln zur Vormerkung und zum Commit gelten auch im Rust-Terminal.
Die Schnellansicht liest die Arbeitsdatei, auch wenn gerade eine
vorgemerkte Fassung angezeigt wird. Nur vorhandene reguläre Dateien im
Repo dürfen an den Dateimanager oder ein gewähltes Programm gehen. Im
Systemdialog nur vertrauenswürdige Editoren wählen. Der WebView übergibt
Dateinummern und feste Aktionsnamen. Editorpfade liegen in den lokalen
App-Einstellungen. Der Viewer interpretiert HTML und SVG nur als Text.

Der [Dateivergleich](desktop.de.md#dateien-vergleichen-und-lokal-committen)
zeigt die Unterschiede zwischen letztem Commit, Index und Arbeitsdatei.
Der Index ist Gits Vormerkung für den nächsten Commit. Nur reguläre
Dateien in vertrauenswürdigen Arbeitskopien bearbeiten. Git kann die
konfigurierten Dateifilter ausführen. Die App startet beim Vergleich keine
externen Diff- oder Textconv-Treiber.

- Vor dem Vormerken prüft der Kern erneut Branch, Commit-ID, Index und
  ausgewählte Arbeitsdatei. Git bearbeitet eine Kopie des Index. Erst wenn
  sich genau der freigegebene Eintrag geändert hat, ersetzt die App den
  Index unter der Git-Sperre. Vormerken erfasst die gesamte Datei.
  Teilvormerkungen lassen sich im Terminal anlegen.
- Die Commit-Auswahl enthält ausschließlich vorgemerkte Fassungen. Die
  App baut den neuen Baum in einem temporären Index aus dem bisherigen
  Commit und den ausgewählten Einträgen auf. Beim Erstcommit ist der
  Ausgangsbaum leer. Die App prüft die Liste sämtlicher betroffener Pfade,
  einschließlich Löschungen, und aktualisiert nur den benannten Branch
  mit dem erwarteten Vorgänger. Der echte Index bleibt beim Commit erhalten.
- Konflikte, laufende Git-Vorgänge, ein abgelöster HEAD, verknüpfte Worktrees,
  ein geteilter oder ausgedünnter Index sowie besondere Index-Markierungen
  können Schreibaktionen sperren. Bei aktiven Commit-Hooks oder
  `commit.gpgSign` den Commit mit der gewohnten Git-Umgebung ausführen.
  Die App schaltet solche Vorgaben nicht aus.
- Während der Bestätigung und Übernahme keine parallelen Änderungen
  vornehmen. Arbeitsdateien, HEAD und Branch lassen sich nicht gemeinsam
  atomar sperren. Bei einem unklaren Ausgang zuerst `git status` und
  `git log -1` prüfen. Die App wiederholt keine Schreibaktion automatisch.

### Stashes und Rechnervergleich

- Die Oberfläche zeigt Stashes anhand ihrer vollständigen Commit-IDs.
  Vor der Freigabe und vor jedem Schritt prüft der Kern die Reihenfolge
  der Einträge. Beim letzten Eintrag prüft Git die ID beim Löschen unter
  Sperre. Bei mehreren Einträgen benötigt Git eine Nummer. Andere Prozesse
  können sie zwischen Prüfung und Löschen verschieben. Daher währenddessen
  keine weiteren Stash-Aktionen ausführen. Meldet Git eine unerwartet
  gelöschte ID, bricht die App ab, zeigt die ID und versucht, das Objekt unter
  `refs/gmf/recovery/<ID>` zu sichern. Vor weiteren Änderungen die gemeldete
  ID mit `git show <ID>` und die Liste mit `git stash list` prüfen.
- Anwenden verwendet `git stash apply --index`. Ein Konflikt kann Dateien
  verändern. Bei einem Fehler wird der Eintrag nicht automatisch gelöscht.
  Besondere Indexzustände, verknüpfte Worktrees, Submodule und kollidierende
  Dateien können das Anwenden sperren. Löschen braucht immer eine Bestätigung.
- Beim nativen SSH-Vergleich erhält der andere Rechner nur die Ordneranfrage.
  Der feste Befehl `gmf-rs --inventory-stdin` liest den Pfad als JSON. Es gibt
  keine Passwortabfrage, kein Agent-Forwarding und keine automatische Annahme
  neuer Hostschlüssel. Nur eigene vertrauenswürdige SSH-Ziele verwenden.
  Beide Seiten verwenden ihre eigene Scan-Konfiguration. Der Abgleich
  überträgt Repo-Metadaten, keine Arbeitsdateien oder Remote-URLs. Die
  Kennungen für Remote-Ziele sind wiedererkennbar. Exporte vertraulich behandeln.

## Fetch und Scan-Zustand

Der erste Scan liest den lokalen Zustand und die Remote-Tracking-Refs.
`R` aktualisiert sichere Remotes im Hintergrund, `U` ein einzelnes Remote.
Gitmaster Flash holt den gemeldeten Commit des aktuellen Branches ohne
Tags und ohne Submodul-Rekursion. Anschließend wird nur der zugehörige
Tracking-Ref ohne Dereferenzierung symbolischer Refs aktualisiert.
Fetch- und Inhaltsvergleichsfehler bleiben als Messfehler sichtbar,
gegebenenfalls zusammen mit der letzten erfolgreichen Fetch-Zeit.

## Commits und Stashes

Die Commit-Hilfe verwendet für die freigegebenen Pfade des Arbeitsbaums
einen temporären Index. Branch und Commit-Baum werden geprüft, bevor
nur diese Pfade in den tatsächlichen Index übernommen werden. Stash-Aktionen
zeigen die betroffenen Einträge und Dateien vorab. Apply und Pop setzen
einen sauberen Index und Arbeitsbaum voraus. Löschen erfordert eine
eigene Bestätigung. Der [Leitfaden zur Oberfläche](interface.de.md)
beschreibt Auswahl, Konflikte und den Zustand nach einer teilweisen Ausführung.

## Pull und Push

`P` ist absichtlich auf einen nichtöffentlichen Sync-Remote begrenzt. Die Aktion
fetcht zuerst, verlangt einen sauberen Arbeitsbaum und blockiert Rückstand oder
divergente History. Fetch- und Push-URL müssen genau dasselbe zugangsdatenfreie
Host-/Repo-Ziel bezeichnen; mehrere oder abweichende Push-URLs werden gesperrt.
Bei GitHub gelten `git@github.com:org/repo` und `https://github.com/org/repo`
als dasselbe Repository. Ein expliziter SSH-Port gehört auch bei Port 22 zur
Zielidentität, weil die SSH-Konfiguration bei fehlender Portangabe einen anderen
Port vorgeben kann. Auf regulären SSH-Servern unterscheidet Git absolute Pfade
von Pfaden relativ zum Home-Verzeichnis des Kontos.
Unmittelbar vor der bestätigten Mutation werden Branch, HEAD, Index, Arbeitsbaum,
Remote-Identität und Ziel-OID nochmals geprüft. Push überträgt die freigegebene Commit-OID mit
einem expliziten Refspec. Eine exakte Ziel-OID-Lease verhindert, dass eine
Remote-Löschung oder parallele Verschiebung daraus eine ungeprüfte Aktualisierung
macht; Tags und Submodul-Commits werden nie gesendet. Für diesen einen Push sind
außerdem Repo-Hooks abgeschaltet, damit ein pre-push-Hook keine ungeprüften Tags
oder weiteren Refs veröffentlicht. Die Übertragung verwendet die
exakt geprüfte URL statt eines Remote-Namens, den eine parallele Konfigurationsänderung
umleiten könnte. Der Weg zu dieser Adresse gehört dazu: Für diesen einen Aufruf
bleibt ein SSH-Wrapper aus der Umgebung oder der Repo-Config außen vor, und drei
Einstellungen in der *eigenen* Config des Repos sperren die Übertragung ganz —
`core.gitProxy`, `http.proxy` (samt seiner adressgebundenen Form) und
`http.sslVerify = false`. Jede davon kann eine Übertragung woanders landen
lassen als bei der geprüften Adresse, und keine lässt sich für einen einzelnen
Aufruf abschalten: Die erste ist ein mehrwertiger Schlüssel, und die zweite leer
zu erzwingen schaltete auch einen echten Firmen-Proxy ab. In der globalen
Git-Config bleiben alle drei erlaubt: Dort hat man sie selbst hingeschrieben,
und ein Repo kann sie nicht einschleusen. Die Fetch-Refspec muss
`refs/heads/<Branch>` auf den passenden Tracking-Ref dieses Remotes abbilden.

Mit `L` wählst du einen Pull-Remote. „Alle Remotes abrufen“ aktualisiert zuerst
alle sicheren Remotes dieses Repos und öffnet danach erneut die Quellenwahl.
Es wird nur der **gleichnamige Remote-Branch** in den aktuellen lokalen Branch
übernommen, der bisherige Upstream bleibt erhalten. gmf zeigt die eingehenden
Commits und Dateinamen vor der Bestätigung mit **J ⏎**. Nur Fast-Forward bei sauberem
Arbeitsbaum ist erlaubt; Divergenzen, Konflikte und laufende Git-Vorgänge stoppen Pull.
Lokale ignorierte Dateien bleiben bei gleichnamigen eingehenden Pfaden erhalten;
Squash-Einstellungen des Branches ändern den Fast-Forward nicht.
Vor dem Anwenden wird der freigegebene Stand erneut geprüft und die feste Commit-ID
integriert, ohne Hooks, Autostash oder rekursive Submodule. Bearbeite das Repo und
wechsle seinen Branch währenddessen nicht in einem anderen Programm: Gegen einen
parallelen Checkout lassen sich Branch, Index und Arbeitsbaum nicht atomar binden.
Merge und Rebase bleiben Terminal-Sonderfälle.

Für GitHub gibt es den getrennten `G`-Pfad. Er funktioniert nur, wenn derselbe
Branch auf genau einem GitHub-Remote bereits existiert und die Historien verbunden
sind. Vor der Veröffentlichung zeigt er alle ausgehenden Commits und geänderten
Dateinamen. Die Rückfrage steht unter dieser Liste als weißer Balken auf Schwarz
mit rotem `J ⏎ = ja`, einer Leerzeile darüber und sichtbarem Terminal-Cursor
dahinter, damit sie auch nach hundert Dateinamen noch auffällt; beantwortet wird
sie mit `J` + ⏎ (jede andere Eingabe, ein leeres ⏎ oder Esc bricht ab):

```text
 GitHub-Push-Vorschau · app → github/master
 …
 M	src/search.py
 A	docs/search.md

 Diesen Branch zu github veröffentlichen? J ⏎ = ja, sonst Abbruch: ▮      ← Balken
 ↑/↓ scrollen · Esc abbrechen · Zeile 41-72 / 72
```

Die `P`-Rückfrage für das private Sync-Remote nutzt denselben Balken, eine Zeile
über der Fußzeile der Repo-Liste. Auch der letzte
Befehl überträgt nur den aktuellen Branch: freigegebene Quell-OID, exakte
Ziel-Lease, keine Tags, kein neuer Branch. Ein Remote mit mehreren oder
abweichenden Fetch-/Push-Zielen wird vollständig gesperrt, selbst wenn beide
Ziele auf GitHub liegen. Komplexe Fälle bleiben bewusst dem Terminal vorbehalten.

Git fragt hier nie nach Zugangsdaten. Jeder Git-Aufruf läuft ohne Terminal-Prompt,
ohne Askpass und in eigener Session, denn Git schreibt so eine Frage
(`Username for 'https://github.com':`) direkt auf das Terminal statt in die
abgefangene Ausgabe — im curses-Bild zerstört das die Anzeige und Git wartet dann
auf eine Eingabe, die nie kommt. Ein Remote, das einen Login braucht, scheitert
deshalb sofort mit `<Remote> braucht einen Login (kein Credential-Helper/SSH-Key).`
statt zu fragen. HTTPS-Zugangsdaten gehören in einen
Credential-Helper (in einer angemeldeten macOS-GUI-Sitzung:
`git config --global credential.helper osxkeychain`),
oder man nutzt SSH mit einem Key im Agenten; beides läuft ohne Rückfrage.
