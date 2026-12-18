import json
import sys
from pathlib import Path

import numpy as np
import pypdfium2 as pdfium

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests" / "fixtures" / "generated"


def render_page(path, index, scale=1.0, password=None):
    doc = pdfium.PdfDocument(str(path), password=password)
    try:
        page = doc[index]
        bitmap = page.render(scale=scale)
        return bitmap.to_numpy().copy(), page.get_size()
    finally:
        doc.close()


def is_blank(array):
    return float(array.std()) < 0.5


def check_fixture(entry):
    path = FIXTURES / entry["file"]
    status = entry["status"]
    if status in ("malformed",):
        try:
            pdfium.PdfDocument(str(path))
        except pdfium.PdfiumError:
            return True, "rejected as expected"
        return False, "malformed fixture was accepted"
    if status == "malformed_or_repaired":
        try:
            doc = pdfium.PdfDocument(str(path))
            n = len(doc)
            doc.close()
            return True, f"repaired by PDFium, {n} pages"
        except pdfium.PdfiumError:
            return True, "rejected"
    password = entry.get("password")
    if status == "zero_pages":
        try:
            doc = pdfium.PdfDocument(str(path))
            n = len(doc)
            doc.close()
            return n == 0, f"PDFium opened with {n} pages"
        except pdfium.PdfiumError:
            return True, "PDFium rejects zero-page documents"
    if status == "needs_password":
        try:
            pdfium.PdfDocument(str(path))
            return False, "opened without password"
        except pdfium.PdfiumError:
            pass
    doc = pdfium.PdfDocument(str(path), password=password)
    count = len(doc)
    doc.close()
    if count != entry["page_count"]:
        return False, f"page count {count} != {entry['page_count']}"
    if count == 0:
        return True, "zero pages"
    pages = entry["pages"] or [entry["uniform_page"]]
    for i in sorted({0, count - 1}):
        expected = pages[min(i, len(pages) - 1)]
        array, (w, h) = render_page(path, i, 0.25 if max(expected["width"], expected["height"]) > 5000 else 1.0, password)
        if is_blank(array):
            return False, f"page {i} rendered blank"
        if abs(w - expected["width"]) > 1.0 or abs(h - expected["height"]) > 1.0:
            return False, f"page {i} size {w}x{h} != {expected['width']}x{expected['height']}"
    return True, f"{count} pages rendered"


def main():
    manifest = json.loads((FIXTURES / "manifest.json").read_text())
    failures = 0
    for name in sorted(manifest):
        ok, message = check_fixture(manifest[name])
        print(f"{'PASS' if ok else 'FAIL'}  {name:28s} {message}")
        failures += 0 if ok else 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
