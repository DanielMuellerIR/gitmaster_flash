"""Git-Pfade und Texte im Terminal sicher anzeigen und anordnen."""

from __future__ import annotations

import unicodedata


def terminal_text(value) -> str:
    """Neutralize terminal controls while preserving the raw value for Git operations."""
    out = []
    for ch in str(value):
        code = ord(ch)
        if ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif code == 0x1B:
            out.append("\\x1b")
        elif code < 0x20 or 0x7F <= code <= 0x9F:
            out.append("\\x%02x" % code if code <= 0xFF else "\\u%04x" % code)
        elif unicodedata.category(ch) in {"Cf", "Zl", "Zp"}:
            out.append("\\u%04x" % code if code <= 0xFFFF else "\\U%08x" % code)
        elif unicodedata.category(ch) == "Cs":
            out.append("\\u%04x" % code)
        else:
            out.append(ch)
    return "".join(out)


def display_git_path(value) -> str:
    """Pfad-Escapes bleiben eindeutig; Befehlsprotokolle verwenden zsh_quote()."""
    return terminal_text(str(value).replace("\\", "\\\\"))


def cell_width(text: str) -> int:
    width = 0
    for ch in text:
        if unicodedata.combining(ch) or ch in ("\ufe0e", "\ufe0f"):
            continue
        if unicodedata.east_asian_width(ch) in ("W", "F"):
            width += 2
        else:
            width += 1
    return width


def truncate_cells(text: str, limit: int) -> str:
    if limit <= 0:
        return ""
    out = []
    used = 0
    for ch in text:
        char_width = cell_width(ch)
        if used + char_width > limit:
            break
        out.append(ch)
        used += char_width
    return "".join(out)


def wrap_cells(text: str, limit: int) -> list[str]:
    """Eine Anzeigezeile verlustfrei an Terminalzellen umbrechen."""
    if limit <= 0:
        return [text]
    if not text:
        return [""]
    lines: list[str] = []
    current: list[str] = []
    width = 0
    for char in text:
        char_width = cell_width(char)
        if current and width + char_width > limit:
            lines.append("".join(current))
            current = []
            width = 0
        current.append(char)
        width += char_width
    if current:
        lines.append("".join(current))
    return lines


def pad_cells(text: str, width: int) -> str:
    text = truncate_cells(terminal_text(text), max(0, width))
    return text + " " * max(0, width - cell_width(text))
