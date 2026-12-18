#![allow(dead_code)]

use std::path::PathBuf;

use serde_json::Value;

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/generated")
}

pub fn fixture(name: &str) -> PathBuf {
    let path = fixtures_dir().join(name);
    assert!(
        path.exists(),
        "fixture {name} missing, run `python scripts/make_fixtures.py`"
    );
    path
}

pub fn manifest() -> Vec<Value> {
    let text = std::fs::read_to_string(fixture("manifest.json")).expect("manifest readable");
    let map: serde_json::Map<String, Value> = serde_json::from_str(&text).expect("manifest json");
    map.into_iter().map(|(_, value)| value).collect()
}

pub fn sha256_hex(path: &std::path::Path) -> String {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(path).expect("readable");
    Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn leftover_temp_files(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(".pagehog-"))
        .count()
}

use std::path::Path;
use std::sync::Arc;

use pagehog_core::engine::{
    EngineRegistry, LopdfBackend, PdfBackend, PdfiumBackend, RenderRequest, SourceSpec,
};

pub fn pdfium() -> Arc<PdfiumBackend> {
    Arc::new(PdfiumBackend::load(None).expect(
        "PDFium not found: set PAGEHOG_PDFIUM_DIR to a folder containing the PDFium library",
    ))
}

pub fn full_registry() -> EngineRegistry {
    EngineRegistry::new()
        .with_backend(Arc::new(LopdfBackend))
        .with_backend(pdfium())
}

pub struct Raster {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Raster {
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.width + x) * 4;
        [
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        ]
    }

    pub fn dark(&self, x: usize, y: usize) -> bool {
        let p = self.pixel(x, y);
        (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3 < 160
    }

    pub fn dark_count(&self, region: Option<[usize; 4]>) -> usize {
        let [x0, y0, x1, y1] = region.unwrap_or([0, 0, self.width, self.height]);
        let mut count = 0;
        for y in y0..y1.min(self.height) {
            for x in x0..x1.min(self.width) {
                if self.dark(x, y) {
                    count += 1;
                }
            }
        }
        count
    }
}

pub fn render(path: &Path, page: usize, width_px: u32) -> Raster {
    render_with(path, None, page, 0, width_px)
}

pub fn render_with(
    path: &Path,
    password: Option<&str>,
    page: usize,
    extra_rotation: u16,
    width_px: u32,
) -> Raster {
    let backend = pdfium();
    let rendered = backend
        .render_page(&RenderRequest {
            source: SourceSpec {
                path: path.to_path_buf(),
                password: password.map(str::to_string),
            },
            page,
            extra_rotation,
            width_px,
        })
        .expect("render");
    let decoder = png::Decoder::new(std::io::Cursor::new(rendered.png));
    let mut reader = decoder.read_info().expect("png header");
    let mut buffer = vec![0; reader.output_buffer_size().expect("png size")];
    let info = reader.next_frame(&mut buffer).expect("png frame");
    buffer.truncate(info.buffer_size());
    Raster {
        width: info.width as usize,
        height: info.height as usize,
        rgba: buffer,
    }
}

pub fn mean_abs_diff(a: &Raster, b: &Raster) -> f64 {
    assert_eq!(
        (a.width, a.height),
        (b.width, b.height),
        "raster sizes differ"
    );
    let total: u64 = a
        .rgba
        .iter()
        .zip(&b.rgba)
        .map(|(x, y)| u64::from(x.abs_diff(*y)))
        .sum();
    total as f64 / a.rgba.len() as f64
}

pub fn crop(raster: &Raster, x: usize, y: usize, width: usize, height: usize) -> Raster {
    let mut rgba = Vec::with_capacity(width * height * 4);
    for row in y..y + height {
        let start = (row * raster.width + x) * 4;
        rgba.extend_from_slice(&raster.rgba[start..start + width * 4]);
    }
    Raster {
        width,
        height,
        rgba,
    }
}

pub fn changed_pixels(before: &Raster, after: &Raster, region: Option<[usize; 4]>) -> usize {
    assert_eq!((before.width, before.height), (after.width, after.height));
    let [x0, y0, x1, y1] = region.unwrap_or([0, 0, before.width, before.height]);
    let mut count = 0;
    for y in y0..y1.min(before.height) {
        for x in x0..x1.min(before.width) {
            let a = before.pixel(x, y);
            let b = after.pixel(x, y);
            if (0..3).any(|i| a[i].abs_diff(b[i]) > 24) {
                count += 1;
            }
        }
    }
    count
}
