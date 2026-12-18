use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pdfium_render::prelude::*;
use png::{BitDepth, ColorType, Compression, Encoder};

use super::PdfBackend;
use super::capabilities::{Capabilities, Operation, Support};
use super::info::{DocumentInfo, InspectOptions, PageInfo};
use super::ops::{
    AssembleRequest, ComposeRequest, RenderRequest, RenderedPage, SearchHit, SearchRequest,
    SourceSpec,
};
use crate::error::{AppError, Result};
use crate::model::{PageGeometry, fit_matrix};

const MIN_RENDER_WIDTH: u32 = 16;
const MAX_RENDER_WIDTH: u32 = 8192;
const MAX_RENDER_PIXELS: u64 = 48_000_000;
pub const LIBRARY_DIR_ENV: &str = "PAGEHOG_PDFIUM_DIR";

static SHARED: OnceLock<&'static Pdfium> = OnceLock::new();

pub struct PdfiumBackend {
    pdfium: &'static Pdfium,
}

fn rotation_from_degrees(degrees: u16) -> PdfPageRenderRotation {
    match degrees % 360 {
        90 => PdfPageRenderRotation::Degrees90,
        180 => PdfPageRenderRotation::Degrees180,
        270 => PdfPageRenderRotation::Degrees270,
        _ => PdfPageRenderRotation::None,
    }
}

fn degrees_of(rotation: PdfPageRenderRotation) -> u16 {
    rotation.as_degrees() as u16 % 360
}

fn map_error(error: PdfiumError, password_supplied: bool) -> AppError {
    match error {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => {
            if password_supplied {
                AppError::IncorrectPassword
            } else {
                AppError::PasswordRequired
            }
        }
        PdfiumError::IoError(io) => AppError::Io(io),
        other => AppError::InvalidPdf(other.to_string()),
    }
}

fn internal(error: PdfiumError) -> AppError {
    AppError::Internal(error.to_string())
}

fn point_f64(points: PdfPoints) -> f64 {
    f64::from(points.value)
}

fn candidate_directories(explicit: Option<&Path>) -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if let Some(dir) = explicit {
        directories.push(dir.to_path_buf());
    }
    if let Some(dir) = std::env::var_os(LIBRARY_DIR_ENV) {
        directories.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        directories.push(parent.to_path_buf());
        directories.push(parent.join("resources"));
    }
    directories.push(PathBuf::from("."));
    directories
}

impl PdfiumBackend {
    pub fn load(explicit_dir: Option<&Path>) -> Result<Self> {
        if let Some(pdfium) = SHARED.get() {
            return Ok(Self { pdfium });
        }
        let mut last_error = None;
        for directory in candidate_directories(explicit_dir) {
            let library = Pdfium::pdfium_platform_library_name_at_path(&directory);
            if !library.exists() {
                continue;
            }
            match Pdfium::bind_to_library(&library) {
                Ok(bindings) => {
                    let pdfium: &'static Pdfium =
                        SHARED.get_or_init(|| Box::leak(Box::new(Pdfium::new(bindings))));
                    tracing::info!(library = %library.display(), "PDFium loaded");
                    return Ok(Self { pdfium });
                }
                Err(error) => last_error = Some(error.to_string()),
            }
        }
        Err(AppError::Unsupported(format!(
            "the PDFium library was not found or could not be loaded{}",
            last_error.map(|e| format!(": {e}")).unwrap_or_default()
        )))
    }

    fn open(&self, source: &SourceSpec) -> Result<PdfDocument<'static>> {
        self.pdfium
            .load_pdf_from_file(&source.path, source.password.as_deref())
            .map_err(|error| map_error(error, source.password.is_some()))
    }
}

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(rgba.len() / 4);
    let mut encoder = Encoder::new(&mut out, width, height);
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(Compression::Fast);
    let mut writer = encoder
        .write_header()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    writer
        .finish()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(out)
}

fn page_geometry(page: &PdfPage<'_>) -> Result<PageGeometry> {
    let bounding = page.boundaries().bounding().map_err(internal)?.bounds;
    let rotation = degrees_of(page.rotation().map_err(internal)?);
    Ok(PageGeometry {
        visible: [
            point_f64(bounding.left()),
            point_f64(bounding.bottom()),
            point_f64(bounding.right()),
            point_f64(bounding.top()),
        ],
        rotation,
    })
}

fn apply_extra_rotation(page: &mut PdfPage<'_>, extra: u16) -> Result<()> {
    if !extra.is_multiple_of(360) {
        let current = degrees_of(page.rotation().map_err(internal)?);
        page.set_rotation(rotation_from_degrees((current + extra) % 360));
    }
    Ok(())
}

fn page_range_string(indices: &[usize]) -> String {
    indices
        .iter()
        .map(|index| (index + 1).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

impl PdfBackend for PdfiumBackend {
    fn id(&self) -> &'static str {
        "pdfium"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::new()
            .with(Operation::Inspect, Support::Full)
            .with(Operation::RenderPage, Support::Full)
            .with(Operation::ExtractText, Support::Full)
            .with(Operation::Merge, Support::Full)
            .with(Operation::ExtractPages, Support::Full)
            .with(Operation::ReorderPages, Support::Full)
            .with(Operation::RotatePages, Support::Full)
            .with(Operation::DeletePages, Support::Full)
            .with(Operation::NUp, Support::Full)
    }

    fn inspect(&self, path: &Path, options: &InspectOptions) -> Result<DocumentInfo> {
        std::fs::metadata(path)?;
        let document = self.open(&SourceSpec {
            path: path.to_path_buf(),
            password: options.password.clone(),
        })?;
        let mut pages = Vec::new();
        for (index, page) in document.pages().iter().enumerate() {
            let geometry = page_geometry(&page)?;
            let (width, height) = geometry.display_size();
            let boundaries = page.boundaries();
            let rect_of = |rect: PdfRect| {
                [
                    point_f64(rect.left()),
                    point_f64(rect.bottom()),
                    point_f64(rect.right()),
                    point_f64(rect.top()),
                ]
            };
            pages.push(PageInfo {
                index,
                width_pt: width,
                height_pt: height,
                rotation: geometry.rotation,
                media_box: boundaries
                    .media()
                    .map(|b| rect_of(b.bounds))
                    .unwrap_or(geometry.visible),
                crop_box: boundaries.crop().ok().map(|b| rect_of(b.bounds)),
            });
        }
        Ok(DocumentInfo {
            backend: "pdfium".into(),
            page_count: pages.len(),
            encrypted: options.password.is_some(),
            repaired: false,
            pdf_version: format!("{:?}", document.version()),
            pages,
        })
    }

    fn render_page(&self, request: &RenderRequest) -> Result<RenderedPage> {
        let document = self.open(&request.source)?;
        let mut page = document
            .pages()
            .get(i32::try_from(request.page).map_err(|_| bad_page(request.page))?)
            .map_err(|_| bad_page(request.page))?;
        apply_extra_rotation(&mut page, request.extra_rotation)?;
        let aspect = f64::from(page.height().value) / f64::from(page.width().value).max(1e-6);
        let mut width = request.width_px.clamp(MIN_RENDER_WIDTH, MAX_RENDER_WIDTH);
        while u64::from(width) * (f64::from(width) * aspect) as u64 > MAX_RENDER_PIXELS
            && width > MIN_RENDER_WIDTH
        {
            width = (width as f64 * 0.9) as u32;
        }
        let config = PdfRenderConfig::new()
            .set_target_width(width as i32)
            .set_maximum_height(MAX_RENDER_WIDTH as i32 * 2)
            .set_clear_color(PdfColor::WHITE)
            .render_form_data(true)
            .render_annotations(true);
        let bitmap = page.render_with_config(&config).map_err(internal)?;
        let (w, h) = (bitmap.width() as u32, bitmap.height() as u32);
        let png = encode_png(w, h, &bitmap.as_rgba_bytes())?;
        Ok(RenderedPage {
            width: w,
            height: h,
            png,
        })
    }

    fn search(&self, request: &SearchRequest) -> Result<Vec<SearchHit>> {
        if request.query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let document = self.open(&request.source)?;
        let options = PdfSearchOptions::new().match_case(request.match_case);
        let mut hits = Vec::new();
        for (position, (page_index, extra)) in request.pages.iter().enumerate() {
            let Ok(mut page) = document
                .pages()
                .get(i32::try_from(*page_index).map_err(|_| bad_page(*page_index))?)
            else {
                continue;
            };
            apply_extra_rotation(&mut page, *extra)?;
            let geometry = page_geometry(&page)?;
            let text = page.text().map_err(internal)?;
            let search = text.search(&request.query, &options).map_err(internal)?;
            let mut rects = Vec::new();
            for segments in search.iter(PdfSearchDirection::SearchForward) {
                for segment in segments.iter() {
                    let b = segment.bounds();
                    let a = geometry.to_display(point_f64(b.left()), point_f64(b.top()));
                    let c = geometry.to_display(point_f64(b.right()), point_f64(b.bottom()));
                    rects.push([
                        a[0].min(c[0]),
                        a[1].min(c[1]),
                        (a[0] - c[0]).abs(),
                        (a[1] - c[1]).abs(),
                    ]);
                }
            }
            if !rects.is_empty() {
                hits.push(SearchHit {
                    page: position,
                    rects,
                });
            }
        }
        Ok(hits)
    }

    fn assemble(&self, request: &AssembleRequest, output: &mut File) -> Result<()> {
        if request.pages.is_empty() {
            return Err(AppError::InvalidInput("no pages to write".into()));
        }
        let sources: Vec<PdfDocument<'static>> = request
            .sources
            .iter()
            .map(|source| self.open(source))
            .collect::<Result<_>>()?;
        for spec in &request.pages {
            let source = sources
                .get(spec.source)
                .ok_or_else(|| AppError::InvalidInput("unknown source".into()))?;
            if spec.page >= source.pages().len() as usize {
                return Err(bad_page(spec.page));
            }
        }
        let mut destination = self.pdfium.create_new_pdf().map_err(internal)?;
        let mut written = 0usize;
        let mut start = 0usize;
        while start < request.pages.len() {
            let source = request.pages[start].source;
            let end = request.pages[start..]
                .iter()
                .position(|spec| spec.source != source)
                .map_or(request.pages.len(), |offset| start + offset);
            let indices: Vec<usize> = request.pages[start..end].iter().map(|s| s.page).collect();
            destination
                .pages_mut()
                .copy_pages_from_document(
                    &sources[source],
                    &page_range_string(&indices),
                    i32::try_from(written).map_err(|_| too_many_pages())?,
                )
                .map_err(internal)?;
            written += end - start;
            start = end;
        }
        for (index, spec) in request.pages.iter().enumerate() {
            if spec.extra_rotation % 360 != 0 {
                let mut page = destination
                    .pages()
                    .get(i32::try_from(index).map_err(|_| too_many_pages())?)
                    .map_err(internal)?;
                apply_extra_rotation(&mut page, spec.extra_rotation)?;
            }
        }
        destination.save_to_writer(output).map_err(internal)
    }

    fn compose(&self, request: &ComposeRequest, output: &mut File) -> Result<()> {
        if request.sheets.is_empty() {
            return Err(AppError::InvalidInput("no sheets to write".into()));
        }
        let sources: Vec<PdfDocument<'static>> = request
            .sources
            .iter()
            .map(|source| self.open(source))
            .collect::<Result<_>>()?;
        let mut source_pages: Vec<PdfPage<'_>> = Vec::new();
        for sheet in &request.sheets {
            for placement in &sheet.placements {
                let source = sources
                    .get(placement.source)
                    .ok_or_else(|| AppError::InvalidInput("unknown source".into()))?;
                source_pages.push(
                    source
                        .pages()
                        .get(i32::try_from(placement.page).map_err(|_| bad_page(placement.page))?)
                        .map_err(|_| bad_page(placement.page))?,
                );
            }
        }
        let mut destination = self.pdfium.create_new_pdf().map_err(internal)?;
        let mut cursor = 0usize;
        for sheet in &request.sheets {
            let mut sheet_page = destination
                .pages_mut()
                .create_page_at_end(PdfPagePaperSize::Custom(
                    PdfPoints::new(sheet.width as f32),
                    PdfPoints::new(sheet.height as f32),
                ))
                .map_err(internal)?;
            for placement in &sheet.placements {
                let page = &source_pages[cursor];
                cursor += 1;
                let mut form = page
                    .objects()
                    .copy_into_x_object_form_object(&mut destination)
                    .map_err(internal)?;
                let geometry = page_geometry(page)?;
                let (display_width, display_height) = geometry.display_size();
                let bbox = [0.0, 0.0, display_width, display_height];
                let rotation = placement.extra_rotation % 360;
                let m = fit_matrix(
                    bbox,
                    rotation,
                    [placement.x, placement.y, placement.width, placement.height],
                );
                form.transform(
                    m[0] as f32,
                    m[1] as f32,
                    m[2] as f32,
                    m[3] as f32,
                    m[4] as f32,
                    m[5] as f32,
                )
                .map_err(internal)?;
                sheet_page
                    .objects_mut()
                    .add_object(form)
                    .map_err(internal)?;
                if request.draw_borders {
                    let rect = PdfRect::new_from_values(
                        placement.y as f32,
                        placement.x as f32,
                        (placement.y + placement.height) as f32,
                        (placement.x + placement.width) as f32,
                    );
                    sheet_page
                        .objects_mut()
                        .create_path_object_rect(
                            rect,
                            Some(PdfColor::new(0, 0, 0, 255)),
                            Some(PdfPoints::new(0.5)),
                            None,
                        )
                        .map_err(internal)?;
                }
            }
        }
        destination.save_to_writer(output).map_err(internal)
    }
}

fn bad_page(index: usize) -> AppError {
    AppError::InvalidInput(format!("page {} does not exist", index + 1))
}

fn too_many_pages() -> AppError {
    AppError::Unsupported("documents above 65535 pages".into())
}
