import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCAN_DIRS = ["src", "src-tauri/src", "crates/pagehog-core/src", "index.html", "dist"]
SCAN_SUFFIXES = {".ts", ".tsx", ".css", ".html", ".rs", ".json", ".js"}
URL = re.compile(r"(?:https?|wss?|ftp)://[^\s\"'`)>]+", re.IGNORECASE)
ALLOWED_URL_PREFIXES = (
    "http://www.w3.org/",
    "http://ipc.localhost",
    "http://localhost:1420",
    "ws://localhost:1420",
    "https://schema.tauri.app/",
    "https://react.dev/errors",
    "https://reactjs.org/",
    "https://github.com/facebook/react",
)
BANNED_CRATES = {
    "reqwest", "hyper", "ureq", "isahc", "curl", "surf", "attohttpc", "tungstenite",
    "tokio-tungstenite", "hyper-util", "tauri-plugin-http", "tauri-plugin-updater",
    "tauri-plugin-shell", "tauri-plugin-opener",
}
BANNED_NPM = {"@tauri-apps/plugin-http", "@tauri-apps/plugin-updater", "@tauri-apps/plugin-shell", "axios", "node-fetch"}


def find_urls(text, label):
    problems = []
    for lineno, line in enumerate(text.splitlines(), 1):
        for match in URL.finditer(line):
            url = match.group(0)
            if not url.startswith(ALLOWED_URL_PREFIXES):
                problems.append(f"{label}:{lineno}: remote URL {url[:100]}")
    return problems


def scan_files():
    problems = []
    scanned = 0
    for entry in SCAN_DIRS:
        base = ROOT / entry
        paths = [base] if base.is_file() else (sorted(base.rglob("*")) if base.exists() else [])
        for path in paths:
            if path.is_file() and path.suffix in SCAN_SUFFIXES:
                scanned += 1
                problems += find_urls(path.read_text(encoding="utf-8", errors="ignore"), path.relative_to(ROOT).as_posix())
    return scanned, problems


def banned_in_runtime_tree():
    result = subprocess.run(
        ["cargo", "tree", "-p", "pagehog-app", "--edges", "normal,build", "--target", "x86_64-pc-windows-msvc", "--prefix", "none", "--locked"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if result.returncode != 0:
        return [f"cargo tree failed: {result.stderr.strip()[:200]}"]
    names = {line.split(" ")[0] for line in result.stdout.splitlines() if line.strip()}
    return [f"banned crate in Windows runtime tree: {n}" for n in sorted(names & BANNED_CRATES)]


def banned_in_package_json():
    import json
    package = json.loads((ROOT / "package.json").read_text())
    declared = set(package.get("dependencies", {})) | set(package.get("devDependencies", {}))
    return [f"banned npm package: {n}" for n in sorted(declared & BANNED_NPM)]


def main():
    scanned, problems = scan_files()
    problems += banned_in_package_json()
    if "--skip-cargo-tree" not in sys.argv:
        problems += banned_in_runtime_tree()
    print(f"scanned {scanned} files")
    if problems:
        print("\n".join(problems))
        return 1
    print("no remote URLs and no network crates or packages found")
    return 0


if __name__ == "__main__":
    sys.exit(main())
