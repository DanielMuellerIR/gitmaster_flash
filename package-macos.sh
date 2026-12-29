#!/bin/bash
# Signiert die geprüften nativen Programme. Die Quellarchiv-Veröffentlichung
# bleibt getrennt. Nur --notarize darf Daten an Apple übermitteln.
set -euo pipefail
umask 077

if [[ $# != 3 || ( $1 != --check && $1 != --notarize ) ]]; then
    echo "Aufruf: ./package-macos.sh --check|--notarize RELEASE-ORDNER NEUER-AUSGABEORDNER" >&2
    exit 2
fi
project=$(cd "$(dirname "$0")" && pwd -P)
release=$(cd "$2" && pwd -P)
name="Gitmaster Flash.app"
bundle="$release/bundle/macos/$name"
app_id=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$bundle/Contents/Info.plist")
[[ $app_id == org.gitmaster-flash.desktop && -x $release/gmf-rs ]]
if [[ $1 == --notarize ]]; then
    : "${NOTARY_PROFILE:?Schlüsselbundprofil für die Notarisierung setzen}"
    : "${SIGN_IDENTITY:?Developer-ID-Signatur festlegen}"
fi
# Der Zielordner gehört ausschließlich diesem Lauf. Zwischenstände bleiben
# bei einem Abbruch für die Diagnose erhalten. Kein bestehendes Paket ersetzen.
mkdir "$3"
out=$(cd "$3" && pwd -P)
stage="$out/package"
mkdir "$stage"
ditto "$bundle" "$stage/$name"
ditto "$release/gmf-rs" "$stage/gmf-rs"
cp "$project/gmf-rs.zsh" "$project/LICENSE" "$stage/"
ln -s /Applications "$stage/Applications"

repo="$out/example"
git init --template= -q -b main "$repo"
git -C "$repo" config user.name Example
git -C "$repo" config user.email developer@example.org
git -C "$repo" config commit.gpgSign false
git -C "$repo" config core.hooksPath disabled
echo initial >"$repo/example.txt"
git -C "$repo" add example.txt
git -C "$repo" commit -qm initial
echo saved >"$repo/example.txt"
git -C "$repo" stash push -qm example
echo staged >"$repo/example.txt"
git -C "$repo" add example.txt
echo changed >"$repo/example.txt"
echo new >"$repo/next.md"

check_programs() {
    codesign --verify --deep --strict "$stage/$name"
    "$stage/$name/Contents/MacOS/gitmaster-flash" --smoke-test "$repo"
    "$stage/gmf-rs" --stashes --json "$repo" > "$out/report.json"
    grep -q 'stash@{0}' "$out/report.json"
    [[ $(git -C "$repo" show :example.txt) == staged && $(cat "$repo/example.txt") == changed ]]
}
check_programs
if [[ $1 == --check ]]; then
    echo "App und Terminal geprüft."
    exit 0
fi

for entry in "$stage/gmf-rs" "$stage/$name"; do
    codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$entry"
    codesign --verify --strict "$entry"
done
check_programs
# Das erste Ticket gilt der App im Paket. Nur die beiden Programme an
# Apple senden. Repo, Protokolle und Testdateien liegen außerhalb des Pakets.
mkdir "$out/submission"
ditto "$stage/$name" "$out/submission/$name"
ditto "$stage/gmf-rs" "$out/submission/gmf-rs"
ditto -c -k --keepParent "$out/submission" "$out/programs.zip"
notarize() {
    xcrun notarytool submit "$1" --keychain-profile "$NOTARY_PROFILE" --wait \
        --output-format plist > "$2"
    [[ $(/usr/libexec/PlistBuddy -c 'Print :status' "$2") == Accepted ]]
}
notarize "$out/programs.zip" "$out/programs.plist"
xcrun stapler staple "$stage/$name"
xcrun stapler validate "$stage/$name"
spctl --assess --type execute "$stage/$name"
check_programs

dmg="$out/Gitmaster-Flash.dmg"
hdiutil create -quiet -volname 'Gitmaster Flash' -srcfolder "$stage" -fs HFS+ -format UDZO "$dmg"
codesign --timestamp --sign "$SIGN_IDENTITY" "$dmg"
notarize "$dmg" "$out/dmg.plist"
xcrun stapler staple "$dmg"
xcrun stapler validate "$dmg"
codesign --verify --strict "$dmg"
spctl --assess --type open --context context:primary-signature "$dmg"
echo "Geprüftes Paket: $dmg"
