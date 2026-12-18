use std::path::PathBuf;

use lopdf::{Document, LoadOptions};

fn main() {
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/generated");
    let out = PathBuf::from(std::env::args().nth(1).expect("output directory argument"));
    std::fs::create_dir_all(&out).unwrap();
    let mut names: Vec<_> = std::fs::read_dir(&fixtures)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".pdf"))
        .collect();
    names.sort();
    for name in names {
        let path = fixtures.join(&name);
        let password = name.starts_with("encrypted").then(|| "secret".to_string());
        let options = LoadOptions {
            password,
            ..LoadOptions::default()
        };
        let loaded = Document::load_with_options(&path, options);
        let mut document = match loaded {
            Ok(document) => document,
            Err(error) => {
                println!("{name:28} LOAD-ERR {error}");
                continue;
            }
        };
        let pages = document.get_pages().len();
        if pages == 0 {
            println!("{name:28} skipped (0 pages)");
            continue;
        }
        let classic = out.join(format!("classic_{name}"));
        let modern = out.join(format!("modern_{name}"));
        let a = document
            .save(&classic)
            .map(|_| "ok".to_string())
            .unwrap_or_else(|e| format!("ERR {e}"));
        let mut again = Document::load_with_options(
            &path,
            LoadOptions {
                password: name.starts_with("encrypted").then(|| "secret".to_string()),
                ..LoadOptions::default()
            },
        )
        .unwrap();
        let b = again
            .save_modern(&mut std::fs::File::create(&modern).unwrap())
            .map(|_| "ok".to_string())
            .unwrap_or_else(|e| format!("ERR {e}"));
        println!("{name:28} pages={pages} save={a} save_modern={b}");
    }
}
