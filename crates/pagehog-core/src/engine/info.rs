use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InspectOptions {
    pub password: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageInfo {
    pub index: usize,
    pub width_pt: f64,
    pub height_pt: f64,
    pub rotation: u16,
    pub media_box: [f64; 4],
    pub crop_box: Option<[f64; 4]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentInfo {
    pub backend: String,
    pub page_count: usize,
    pub encrypted: bool,
    pub repaired: bool,
    pub pdf_version: String,
    pub pages: Vec<PageInfo>,
}
