import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCAN_DIRS = ["src", "assets/themes", "assets/logos", "assets/icons"]
SCAN_SUFFIXES = {".css", ".ts", ".tsx", ".svg", ".html"}
NAMED = {
    "red", "green", "blue", "yellow", "orange", "purple", "pink", "cyan", "magenta", "teal",
    "lime", "indigo", "violet", "brown", "gold", "crimson", "navy", "maroon", "olive", "aqua",
    "coral", "salmon", "turquoise", "tomato", "orchid", "plum", "tan", "khaki", "lavender",
}
HEX = re.compile(r"#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{4}|[0-9a-fA-F]{3})\b")
FUNC = re.compile(r"\b(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(([^)]*)\)", re.IGNORECASE)
PROPERTY_NAMED = re.compile(
    r"(?:color|background(?:-color)?|border(?:-[a-z]+)?-color|fill|stroke|outline-color)\s*[:=]\s*[\"']?([a-zA-Z]+)\b"
)


def hex_is_mono(body):
    if len(body) in (3, 4):
        body = "".join(ch * 2 for ch in body)
    r, g, b = body[0:2].lower(), body[2:4].lower(), body[4:6].lower()
    return r == g == b and r in ("00", "ff")


def func_is_mono(name, args):
    name = name.lower()
    if name not in ("rgb", "rgba"):
        return False
    channels = re.split(r"[\s,/]+", args.strip())[:3]
    try:
        values = [float(c.rstrip("%")) for c in channels]
    except ValueError:
        return False
    if any(c.endswith("%") for c in channels):
        values = [v * 2.55 for v in values]
    return len(values) == 3 and all(v in (0, 255) for v in values) and values[0] == values[1] == values[2]


def scan_text(text, label):
    problems = []
    for lineno, line in enumerate(text.splitlines(), 1):
        for match in HEX.finditer(line):
            if not hex_is_mono(match.group(1)):
                problems.append(f"{label}:{lineno}: non-monochrome hex {match.group(0)}")
        for match in FUNC.finditer(line):
            if not func_is_mono(match.group(1), match.group(2)):
                problems.append(f"{label}:{lineno}: non-monochrome {match.group(0)}")
        for match in PROPERTY_NAMED.finditer(line):
            if match.group(1).lower() in NAMED:
                problems.append(f"{label}:{lineno}: named colour {match.group(1)}")
    return problems


def main():
    problems = []
    scanned = 0
    for directory in SCAN_DIRS:
        base = ROOT / directory
        if not base.exists():
            continue
        for path in sorted(base.rglob("*")):
            if path.is_file() and path.suffix in SCAN_SUFFIXES:
                scanned += 1
                problems += scan_text(path.read_text(encoding="utf-8"), path.relative_to(ROOT).as_posix())
    print(f"scanned {scanned} files")
    if problems:
        print("\n".join(problems))
        return 1
    print("monochrome rule satisfied")
    return 0


if __name__ == "__main__":
    sys.exit(main())
