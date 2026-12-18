# Test Fixtures

Generated, not hand-made. Rebuild with `python scripts/make_fixtures.py` (needs `pikepdf`, `reportlab`). `generated/manifest.json` declares what every file is and what a correct reader must report.

| File | Purpose | Expected |
|---|---|---|
| plain_a4_3pages.pdf | baseline | 3 pages, A4 |
| mixed_sizes.pdf | A4, A3, Letter, Legal, 100x100, 3000x200, 200x3000 | 7 pages, exact sizes |
| rotated_pages.pdf | `/Rotate` 0, 90, 180, 270 | rotation reported, width and height swapped for 90 and 270 |
| inherited_rotation.pdf | rotation set on the page tree node | all pages rotated 90 |
| inherited_mediabox.pdf | MediaBox only on the page tree node | 500 x 700 |
| unusual_boxes.pdf | MediaBox with non-zero origin, CropBox, 14400 x 14400 pt page | visible area sizes |
| reversed_mediabox.pdf | MediaBox given with swapped corners | normalized |
| embedded_font.pdf | embedded TrueType subset (Bitstream Vera, from reportlab) | renders non-blank |
| encrypted_rc4_128.pdf, encrypted_aes128.pdf, encrypted_aes256.pdf | user password `secret` | password required, wrong password rejected, correct password opens |
| owner_restricted.pdf | owner password and restrictive permissions, empty user password | opens |
| annotated.pdf | Square, Ink, Highlight annotations (three colours are fixture data, not UI) | opens, annotations rendered |
| object_streams.pdf, linearized.pdf | alternative file structures | open correctly |
| zero_pages.pdf | valid file with no pages | lopdf opens it, PDFium rejects it |
| large_2000_pages.pdf | 2000 pages | inspects within the time budget |
| zero_byte.pdf, not_a_pdf.pdf, header_only.pdf | malformed | rejected as invalid |
| truncated.pdf, bad_startxref.pdf | damaged | accepted only when flagged as repaired |
| junk_before_header.pdf | junk bytes before `%PDF` | opens |

Used by `crates/pagehog-core/tests/` and `tests/pdf_verification/`. Fixtures are test data only and must never be bundled in the installer.
