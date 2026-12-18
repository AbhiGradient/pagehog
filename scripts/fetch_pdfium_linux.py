import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "src-tauri" / "resources"


def main() -> int:
    TARGET.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        subprocess.run(
            [sys.executable, "-m", "pip", "download", "pypdfium2", "--no-deps", "--only-binary=:all:", "-d", work],
            check=True,
        )
        wheels = sorted(Path(work).glob("pypdfium2-*.whl"))
        if not wheels:
            print("no pypdfium2 wheel was downloaded")
            return 1
        with zipfile.ZipFile(wheels[-1]) as archive:
            names = [name for name in archive.namelist() if name.endswith("libpdfium.so")]
            if not names:
                print("libpdfium.so is not in the wheel")
                return 1
            with archive.open(names[0]) as source, open(TARGET / "libpdfium.so", "wb") as out:
                shutil.copyfileobj(source, out)
    print(f"installed {TARGET / 'libpdfium.so'}")
    print(f"run tests with PAGEHOG_PDFIUM_DIR={TARGET}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
