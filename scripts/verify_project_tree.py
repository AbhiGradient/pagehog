import re
import sys
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IGNORED = {"__pycache__", ".git", "node_modules", "target", "dist", "gen"}

def disk_files():
    out = []
    for p in ROOT.rglob("*"):
        if p.is_file() and not any(part in IGNORED for part in p.relative_to(ROOT).parts):
            out.append(p.relative_to(ROOT).as_posix())
    return sorted(out)

def registry_rows():
    text = (ROOT / "PROJECT_TREE.md").read_text(encoding="utf-8")
    rows = []
    for line in text.splitlines():
        m = re.match(r"^\|\s*`([^`]+)`\s*\|.*\|\s*(IMPLEMENTED|IN PROGRESS|PLANNED|DEPRECATED|REMOVED)\s*\|\s*$", line)
        if m:
            rows.append((m.group(1), m.group(2)))
    return rows

def main():
    files = disk_files()
    rows = registry_rows()
    problems = []
    for pattern, status in rows:
        matches = [f for f in files if fnmatch(f, pattern)]
        if status == "IMPLEMENTED" and not matches:
            problems.append(f"documented as IMPLEMENTED but missing: {pattern}")
        if status == "PLANNED" and matches:
            problems.append(f"documented as PLANNED but exists: {pattern}")
    implemented = [p for p, s in rows if s in ("IMPLEMENTED", "IN PROGRESS")]
    for f in files:
        if not any(fnmatch(f, p) for p in implemented):
            problems.append(f"file not documented: {f}")
    print(f"files on disk: {len(files)}, registry rows: {len(rows)}")
    if problems:
        print("\n".join(problems))
        return 1
    print("PROJECT_TREE.md matches the filesystem")
    return 0

if __name__ == "__main__":
    sys.exit(main())
