# Optionaler Verzeichniswechsel für gmf-rs im PATH oder neben dieser Datei.
# Die vorhandene Python-Funktion gmf bleibt unverändert.
typeset -g GMF_RUST_DIR="${${(%):-%x}:A:h}"
gmfr() {
  local cdfile target="" rc=0 binary=gmf-rs
  [[ -x "$GMF_RUST_DIR/gmf-rs" ]] && binary="$GMF_RUST_DIR/gmf-rs"
  cdfile="$(mktemp "${TMPDIR:-/tmp}/gmfr.XXXXXXXX")" || return 1
  {
    if [[ "${1-}" == --classic ]]; then
      shift
      "$binary" --classic --cd-file "$cdfile" "$@" || rc=$?
    else
      "$binary" --cd-file "$cdfile" "$@" || rc=$?
    fi
    [[ -s "$cdfile" ]] && { IFS= read -r -d '' target < "$cdfile" || true; }
  } always {
    rm -f -- "$cdfile"
  }
  if [[ -n "$target" && -d "$target" ]]; then
    cd -- "$target" || return 1
  fi
  return "$rc"
}
