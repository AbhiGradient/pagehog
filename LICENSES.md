# Licenses

Verified on 2026-11-05 from authoritative sources: each crate's `license` field as resolved by `cargo metadata` (which reads the crate's own manifest from crates.io), `cargo deny check licenses bans sources` for the Windows target, each npm package's `package.json`, the license files shipped inside the PDFium binary package, and the font package. Full tables: `docs/LICENSE_AUDIT.md`.

## Result

| Check | Result |
|---|---|
| `cargo deny --locked check licenses bans sources` (target `x86_64-pc-windows-msvc`, dev dependencies excluded) | passes |
| Strong copyleft (GPL, AGPL) in the shipped Rust graph | none found |
| Strong copyleft in shipped npm packages | none found |
| Missing license fields | none |
| Pagehog's own license | **not yet declared by the owner**. `deny.toml` treats the workspace crates as private |

## Licenses present in the shipped Rust graph (300 crates)

MIT, Apache-2.0 (often dual with MIT), Unicode-3.0, Unlicense, BSD-3-Clause, Zlib, and MPL-2.0 (5 crates). SQLite is bundled and is public domain.

## Items flagged

| # | Item | Why it is flagged | Assessment |
|---|---|---|---|
| 1 | MPL-2.0 crates: `cssparser`, `cssparser-macros`, `dtoa-short`, `selectors` (via Tauri HTML processing) and `option-ext` (via `dirs`) | File-level weak copyleft. If modified, the changed files must stay MPL-2.0; distributing binaries requires notice and access to the MPL source | Used unmodified. Acceptable for personal use and for distribution if license texts are included. Ship notices in the installer (Block 15) |
| 2 | PDFium bundle: FreeType Project License | Requires an acknowledgement ("portions of this software are copyright The FreeType Project") in documentation or an About screen when distributing | Add credit to the About screen and installer notices. The bundled `freetype.txt` is the FTL, not the GPL alternative |
| 3 | PDFium bundle: AGG 2.3 (`agg23.txt`) | Custom permissive text, not an SPDX identifier. Allows use, modification and distribution when the notice is kept | Permissive but unusual. Keep the notice. Owner should be aware |
| 4 | PDFium bundle: many third-party texts (abseil, harfbuzz, highway, ICU, lcms, libjpeg-turbo, OpenJPEG, libpng, zlib, simdutf, llvm-libc, fast_float, dragonbox) | All permissive, but each requires its notice to be reproduced | The full set is stored in `assets/third_party/pdfium/licenses/` for the installer |
| 5 | The Windows `pdfium.dll` is fetched by script and not committed | License is documented by the package | Run `scripts/fetch_pdfium.ps1` and confirm the checksum before building an installer |
| 6 | `pdfium-render`, `png`, `tauri-plugin-dialog`, `libloading` | MIT OR Apache-2.0 and ISC. `cargo deny check` passes; `deny.toml` now allows ISC | Regenerate `docs/LICENSE_AUDIT.md` before release |
| 7 | Test fixtures embed a subset of Bitstream Vera (from the reportlab package) in `embedded_font.pdf` | Vera's license allows redistribution of embedded subsets, and fixtures are not shipped | No action for shipping. Keep the fixtures out of the installer |
| 8 | Dev tools: cairosvg is LGPL-3.0-or-later; pikepdf is MPL-2.0 | Used only to generate assets and fixtures on the developer machine, nothing is linked into Pagehog | No effect on the product |
| 9 | Name and trademark | No trademark search was done (`docs/NAMING.md`) | Clear before any public release |

## Fonts

| Font | License | Notes |
|---|---|---|
| Geist Sans (from `@fontsource/geist-sans` 5.3.0, `package.json` license OFL-1.1) | SIL Open Font License 1.1, copyright Vercel and basement.studio | Full text in `assets/fonts/geist-sans/OFL.txt`. The license text declares no Reserved Font Name. May be bundled and redistributed with the software, but not sold on its own |

## PDFium

Source: `bblanchon/pdfium-binaries`, package `pdfium-win-x64.tgz`, PDFium version 158.0.8125.0. Its `LICENSE` (the PDFium license) and `licenses/` folder were read and copied to `assets/third_party/pdfium/`. The package build disables V8 and XFA.

## Policy

No GPL or AGPL component in the shipped runtime without an explicit decision in `docs/DECISIONS.md`. Re-run `cargo deny check` and `python scripts/license_audit.py` whenever dependencies change.
