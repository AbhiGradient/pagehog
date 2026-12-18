import json
from io import BytesIO
from pathlib import Path

import pikepdf
from pikepdf import Array, Dictionary, Name, Pdf, String
from reportlab.lib.pagesizes import A3, A4, LEGAL, LETTER
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont as RLTTFont
from reportlab.pdfgen import canvas

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "tests" / "fixtures" / "generated"
manifest = {}


def label_pdf(sizes, text="Page"):
    buf = BytesIO()
    c = canvas.Canvas(buf)
    for i, (w, h) in enumerate(sizes, 1):
        c.setPageSize((w, h))
        c.setLineWidth(max(1, min(w, h) / 100))
        c.rect(min(w, h) * 0.05, min(w, h) * 0.05, w - min(w, h) * 0.1, h - min(w, h) * 0.1)
        c.setFont("Helvetica-Bold", max(6, min(w, h) / 6))
        c.drawString(min(w, h) * 0.12, h / 2, f"{text} {i}")
        c.showPage()
    c.save()
    return buf.getvalue()


def write(name, data, **info):
    (OUT / name).write_bytes(data)
    manifest[name] = info


def save_pdf(pdf, name, **kw):
    buf = BytesIO()
    pdf.save(buf, **kw.pop("save", {}))
    write(name, buf.getvalue(), **kw)


def open_bytes(data):
    return Pdf.open(BytesIO(data))


def page_entry(w, h, rot=0, display=None):
    dw, dh = (h, w) if rot in (90, 270) else (w, h)
    return {"width": float(dw), "height": float(dh), "rotation": rot}


def make_all():
    OUT.mkdir(parents=True, exist_ok=True)

    sizes = [A4, A4, A4]
    write("plain_a4_3pages.pdf", label_pdf(sizes), status="ok", pages=[page_entry(*s) for s in sizes])

    mixed = [A4, A3, LETTER, LEGAL, (100, 100), (3000, 200), (200, 3000)]
    write("mixed_sizes.pdf", label_pdf(mixed), status="ok", pages=[page_entry(*s) for s in mixed])

    pdf = open_bytes(label_pdf([A4, A4, A4, A4]))
    rots = [0, 90, 180, 270]
    for p, r in zip(pdf.pages, rots):
        p.Rotate = r
    save_pdf(pdf, "rotated_pages.pdf", status="ok", pages=[page_entry(A4[0], A4[1], r) for r in rots])

    pdf = open_bytes(label_pdf([A4, A4]))
    for p in pdf.pages:
        if "/Rotate" in p:
            del p["/Rotate"]
    pdf.Root.Pages.Rotate = 90
    save_pdf(pdf, "inherited_rotation.pdf", status="ok", pages=[page_entry(A4[0], A4[1], 90)] * 2)

    pdf = open_bytes(label_pdf([A4, A4]))
    for p in pdf.pages:
        del p["/MediaBox"]
    pdf.Root.Pages.MediaBox = Array([0, 0, 500, 700])
    save_pdf(pdf, "inherited_mediabox.pdf", status="ok", pages=[page_entry(500, 700)] * 2)

    pdf = open_bytes(label_pdf([(400, 500), (400, 500), (400, 500)]))
    pdf.pages[0].MediaBox = Array([100, 100, 500, 600])
    pdf.pages[1].CropBox = Array([50, 50, 250, 350])
    pdf.pages[2].MediaBox = Array([0, 0, 14400, 14400])
    save_pdf(
        pdf,
        "unusual_boxes.pdf",
        status="ok",
        pages=[page_entry(400, 500), page_entry(200, 300), page_entry(14400, 14400)],
    )

    pdf = open_bytes(label_pdf([(400, 500)]))
    pdf.pages[0].MediaBox = Array([500, 600, 0, 0])
    save_pdf(pdf, "reversed_mediabox.pdf", status="ok", pages=[page_entry(500, 600)])

    import reportlab
    vera = Path(reportlab.__file__).parent / "fonts" / "Vera.ttf"
    pdfmetrics.registerFont(RLTTFont("VeraEmbedded", str(vera)))
    buf = BytesIO()
    c = canvas.Canvas(buf, pagesize=A4)
    c.setFont("VeraEmbedded", 28)
    c.drawString(72, 700, "Embedded font subset: Pagehog 0123456789")
    c.showPage()
    c.save()
    write("embedded_font.pdf", buf.getvalue(), status="ok", pages=[page_entry(*A4)], fonts_embedded=True)

    base = label_pdf([A4, A4])
    for name, enc in {
        "encrypted_rc4_128.pdf": pikepdf.Encryption(user="secret", owner="owner", R=3, aes=False, metadata=False),
        "encrypted_aes128.pdf": pikepdf.Encryption(user="secret", owner="owner", R=4),
        "encrypted_aes256.pdf": pikepdf.Encryption(user="secret", owner="owner", R=6),
    }.items():
        save_pdf(open_bytes(base), name, save={"encryption": enc}, status="needs_password", password="secret", pages=[page_entry(*A4)] * 2)

    save_pdf(
        open_bytes(base),
        "owner_restricted.pdf",
        save={"encryption": pikepdf.Encryption(user="", owner="owner", R=6, allow=pikepdf.Permissions(extract=False, print_lowres=False, modify_annotation=False, modify_form=False, modify_other=False, modify_assembly=False))},
        status="ok_restricted",
        pages=[page_entry(*A4)] * 2,
    )

    pdf = open_bytes(label_pdf([A4, A4]))
    p = pdf.pages[0]
    annots = Array()
    annots.append(pdf.make_indirect(Dictionary(Type=Name.Annot, Subtype=Name.Square, Rect=Array([100, 100, 300, 300]), C=Array([1, 0, 0]), BS=Dictionary(W=3), F=4, NM=String("pagehog:test-square"))))
    annots.append(pdf.make_indirect(Dictionary(Type=Name.Annot, Subtype=Name.Ink, Rect=Array([50, 400, 400, 500]), InkList=Array([Array([60, 410, 200, 480, 390, 420])]), C=Array([0, 0, 0]), BS=Dictionary(W=4), F=4, NM=String("pagehog:test-ink"))))
    annots.append(pdf.make_indirect(Dictionary(Type=Name.Annot, Subtype=Name.Highlight, Rect=Array([70, 600, 300, 640]), QuadPoints=Array([70, 640, 300, 640, 70, 600, 300, 600]), C=Array([1, 1, 0]), F=4, NM=String("foreign:highlight"))))
    p.Annots = annots
    save_pdf(pdf, "annotated.pdf", status="ok", pages=[page_entry(*A4)] * 2, annotations_on_page0=3)

    save_pdf(open_bytes(label_pdf([A4] * 5)), "object_streams.pdf", save={"object_stream_mode": pikepdf.ObjectStreamMode.generate}, status="ok", pages=[page_entry(*A4)] * 5, object_streams=True)
    save_pdf(open_bytes(label_pdf([A4] * 5)), "linearized.pdf", save={"linearize": True}, status="ok", pages=[page_entry(*A4)] * 5, linearized=True)

    pdf = Pdf.new()
    pdf.Root.Pages.Kids = Array()
    pdf.Root.Pages.Count = 0
    save_pdf(pdf, "zero_pages.pdf", status="zero_pages", pages=[])

    valid = open(OUT / "plain_a4_3pages.pdf", "rb").read()
    write("zero_byte.pdf", b"", status="malformed", reason="empty")
    write("not_a_pdf.pdf", b"This is a text file renamed to .pdf\n" * 20, status="malformed", reason="not_pdf")
    write("truncated.pdf", valid[: int(len(valid) * 0.55)], status="malformed_or_repaired", reason="truncated")
    bad = bytearray(valid)
    idx = bad.rfind(b"startxref")
    bad[idx + 10 : idx + 14] = b"9999"
    write("bad_startxref.pdf", bytes(bad), status="malformed_or_repaired", reason="bad_startxref")
    write("junk_before_header.pdf", b"JUNKJUNKJUNK\n" + valid, status="ok", pages=[page_entry(*A4)] * 3, reason="junk_prefix")
    write("header_only.pdf", b"%PDF-1.7\n", status="malformed", reason="header_only")

    big = open_bytes(label_pdf([A4]))
    for _ in range(1999):
        big.pages.append(big.pages[0])
    save_pdf(big, "large_2000_pages.pdf", status="ok", page_count=2000, uniform_page=page_entry(*A4), pages=[], large=True)

    for name, meta in manifest.items():
        meta["file"] = name
        meta.setdefault("page_count", len(meta.get("pages", [])))
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=1, sort_keys=True), encoding="utf-8")
    print(f"wrote {len(manifest)} fixtures to {OUT}")


if __name__ == "__main__":
    make_all()
