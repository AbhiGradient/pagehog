import sys
from pathlib import Path

import numpy as np
import pypdfium2 as pdfium

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests" / "fixtures" / "generated"


def render(path, index, password=None):
    doc = pdfium.PdfDocument(str(path), password=password)
    try:
        page = doc[index]
        scale = 0.25 if max(page.get_size()) > 5000 else 1.0
        return page.render(scale=scale).to_numpy().astype(np.int16), page.get_size(), len(doc)
    finally:
        doc.close()


def main(out_dir):
    out = Path(out_dir)
    rows = []
    for variant in ("classic", "modern"):
        for produced in sorted(out.glob(f"{variant}_*.pdf")):
            name = produced.name.split("_", 1)[1]
            original = FIXTURES / name
            password = "secret" if name.startswith("encrypted") else None
            try:
                new_pw = None
                a, size_a, count_a = render(original, 0, password)
                b, size_b, count_b = render(produced, 0, new_pw)
                same_shape = a.shape == b.shape
                diff = float(np.abs(a - b).mean()) if same_shape else -1.0
                verdict = "identical" if same_shape and diff == 0 else ("near-identical" if same_shape and diff < 0.5 else "DIFFERENT")
                rows.append((variant, name, count_a, count_b, f"{size_a}->{size_b}", f"{diff:.3f}", verdict))
            except Exception as error:
                rows.append((variant, name, "-", "-", "-", "-", f"REOPEN FAILED: {str(error)[:60]}"))
    for row in rows:
        print("{:8} {:26} pages {:>5}->{:<5} size {:34} meandiff {:>7}  {}".format(*row))


if __name__ == "__main__":
    main(sys.argv[1])
