use std::path::PathBuf;

use pagehog_core::engine::{EngineRegistry, InspectOptions, LopdfBackend};
use std::sync::Arc;

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/generated");
    let registry = EngineRegistry::new().with_backend(Arc::new(LopdfBackend));
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("fixtures missing, run scripts/make_fixtures.py")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "pdf"))
        .collect();
    files.sort();
    for path in files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        for (label, password) in [("no-pw", None), ("pw", Some("secret".to_string()))] {
            if label == "pw" && !name.starts_with("encrypted") {
                continue;
            }
            let started = std::time::Instant::now();
            let outcome = registry.inspect(&path, &InspectOptions { password });
            let ms = started.elapsed().as_millis();
            match outcome {
                Ok(info) => {
                    let first = info
                        .pages
                        .first()
                        .map(|p| format!("{}x{} rot{}", p.width_pt, p.height_pt, p.rotation))
                        .unwrap_or_default();
                    println!(
                        "{name:28} {label:5} OK  pages={} enc={} repaired={} v={} first=[{first}] {ms}ms",
                        info.page_count, info.encrypted, info.repaired, info.pdf_version
                    );
                }
                Err(error) => println!("{name:28} {label:5} ERR {} :: {error}", error.code()),
            }
        }
    }
}
