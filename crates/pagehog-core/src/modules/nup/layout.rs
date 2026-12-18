use serde::{Deserialize, Serialize};

use crate::engine::{PageSpec, Placement, Sheet};
use crate::error::{AppError, Result};

const MIN_CELL_POINTS: f64 = 12.0;
const MAX_GRID: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperSize {
    A3,
    A4,
    A5,
    Letter,
    Legal,
    Tabloid,
}

impl PaperSize {
    pub fn portrait_points(self) -> (f64, f64) {
        match self {
            Self::A3 => (841.89, 1190.55),
            Self::A4 => (595.28, 841.89),
            Self::A5 => (419.53, 595.28),
            Self::Letter => (612.0, 792.0),
            Self::Legal => (612.0, 1008.0),
            Self::Tabloid => (792.0, 1224.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    Portrait,
    Landscape,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotOrder {
    RowMajor,
    ColumnMajor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadingDirection {
    LeftToRight,
    RightToLeft,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PageOrder {
    Sequential,
    Reverse,
    Custom { pages: Vec<usize> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NUpConfig {
    pub rows: u32,
    pub cols: u32,
    pub paper: PaperSize,
    pub orientation: Orientation,
    pub margin_top: f64,
    pub margin_right: f64,
    pub margin_bottom: f64,
    pub margin_left: f64,
    pub gutter_x: f64,
    pub gutter_y: f64,
    pub slot_order: SlotOrder,
    pub direction: ReadingDirection,
    pub page_order: PageOrder,
    pub draw_borders: bool,
}

impl NUpConfig {
    pub fn sheet_size(&self) -> (f64, f64) {
        let (w, h) = self.paper.portrait_points();
        let landscape = match self.orientation {
            Orientation::Portrait => false,
            Orientation::Landscape => true,
            Orientation::Auto => self.cols > self.rows,
        };
        if landscape { (h, w) } else { (w, h) }
    }
}

fn validate(config: &NUpConfig) -> Result<()> {
    let invalid = |m: &str| Err(AppError::InvalidInput(m.into()));
    if !(1..=MAX_GRID).contains(&config.rows) || !(1..=MAX_GRID).contains(&config.cols) {
        return invalid("rows and columns must be between 1 and 10");
    }
    let values = [
        config.margin_top,
        config.margin_right,
        config.margin_bottom,
        config.margin_left,
        config.gutter_x,
        config.gutter_y,
    ];
    if values.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return invalid("margins and spacing cannot be negative");
    }
    Ok(())
}

fn ordered_pages(config: &NUpConfig, pages: &[PageSpec]) -> Result<Vec<PageSpec>> {
    match &config.page_order {
        PageOrder::Sequential => Ok(pages.to_vec()),
        PageOrder::Reverse => Ok(pages.iter().rev().copied().collect()),
        PageOrder::Custom { pages: order } => {
            if order.is_empty() {
                return Err(AppError::InvalidInput("the custom order is empty".into()));
            }
            order
                .iter()
                .map(|index| {
                    pages.get(*index).copied().ok_or_else(|| {
                        AppError::InvalidInput(format!("page {} does not exist", index + 1))
                    })
                })
                .collect()
        }
    }
}

pub fn build_sheets(config: &NUpConfig, pages: &[PageSpec]) -> Result<Vec<Sheet>> {
    validate(config)?;
    if pages.is_empty() {
        return Err(AppError::InvalidInput("the document has no pages".into()));
    }
    let ordered = ordered_pages(config, pages)?;
    let (width, height) = config.sheet_size();
    let usable_width = width - config.margin_left - config.margin_right;
    let usable_height = height - config.margin_top - config.margin_bottom;
    let cols = f64::from(config.cols);
    let rows = f64::from(config.rows);
    let cell_width = (usable_width - config.gutter_x * (cols - 1.0)) / cols;
    let cell_height = (usable_height - config.gutter_y * (rows - 1.0)) / rows;
    if cell_width < MIN_CELL_POINTS || cell_height < MIN_CELL_POINTS {
        return Err(AppError::InvalidInput(
            "the margins and spacing leave no room for the pages".into(),
        ));
    }
    let per_sheet = (config.rows * config.cols) as usize;
    Ok(ordered
        .chunks(per_sheet)
        .map(|chunk| Sheet {
            width,
            height,
            placements: chunk
                .iter()
                .enumerate()
                .map(|(slot, page)| {
                    let slot = slot as u32;
                    let (row, mut col) = match config.slot_order {
                        SlotOrder::RowMajor => (slot / config.cols, slot % config.cols),
                        SlotOrder::ColumnMajor => (slot % config.rows, slot / config.rows),
                    };
                    if config.direction == ReadingDirection::RightToLeft {
                        col = config.cols - 1 - col;
                    }
                    let x = config.margin_left + f64::from(col) * (cell_width + config.gutter_x);
                    let top = config.margin_top + f64::from(row) * (cell_height + config.gutter_y);
                    Placement {
                        source: page.source,
                        page: page.page,
                        extra_rotation: page.extra_rotation,
                        x,
                        y: height - top - cell_height,
                        width: cell_width,
                        height: cell_height,
                    }
                })
                .collect(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn config(rows: u32, cols: u32) -> NUpConfig {
        NUpConfig {
            rows,
            cols,
            paper: PaperSize::A4,
            orientation: Orientation::Portrait,
            margin_top: 20.0,
            margin_right: 20.0,
            margin_bottom: 20.0,
            margin_left: 20.0,
            gutter_x: 10.0,
            gutter_y: 10.0,
            slot_order: SlotOrder::RowMajor,
            direction: ReadingDirection::LeftToRight,
            page_order: PageOrder::Sequential,
            draw_borders: false,
        }
    }

    fn pages(count: usize) -> Vec<PageSpec> {
        (0..count)
            .map(|page| PageSpec {
                source: 0,
                page,
                extra_rotation: 0,
            })
            .collect()
    }

    #[test]
    fn sheet_count_rounds_up() {
        assert_eq!(build_sheets(&config(2, 2), &pages(9)).unwrap().len(), 3);
        assert_eq!(build_sheets(&config(2, 2), &pages(8)).unwrap().len(), 2);
        let last = build_sheets(&config(2, 2), &pages(9)).unwrap();
        assert_eq!(last[2].placements.len(), 1);
    }

    #[test]
    fn cells_respect_margins_gutters_and_do_not_overlap() {
        let sheets = build_sheets(&config(2, 3), &pages(6)).unwrap();
        let cells = &sheets[0].placements;
        let (w, h) = (595.28, 841.89);
        for cell in cells {
            assert!(cell.x >= 20.0 - 1e-9 && cell.x + cell.width <= w - 20.0 + 1e-9);
            assert!(cell.y >= 20.0 - 1e-9 && cell.y + cell.height <= h - 20.0 + 1e-9);
        }
        for (i, a) in cells.iter().enumerate() {
            for b in cells.iter().skip(i + 1) {
                let separate = a.x + a.width <= b.x + 1e-9
                    || b.x + b.width <= a.x + 1e-9
                    || a.y + a.height <= b.y + 1e-9
                    || b.y + b.height <= a.y + 1e-9;
                assert!(separate);
            }
        }
        let gap = cells[1].x - (cells[0].x + cells[0].width);
        assert!((gap - 10.0).abs() < 1e-9);
    }

    #[test]
    fn row_major_fills_left_to_right_then_down() {
        let cells = &build_sheets(&config(2, 2), &pages(4)).unwrap()[0].placements;
        assert!(cells[0].x < cells[1].x && (cells[0].y - cells[1].y).abs() < 1e-9);
        assert!(cells[2].y < cells[0].y && (cells[2].x - cells[0].x).abs() < 1e-9);
    }

    #[test]
    fn column_major_fills_down_then_across() {
        let mut c = config(2, 2);
        c.slot_order = SlotOrder::ColumnMajor;
        let cells = &build_sheets(&c, &pages(4)).unwrap()[0].placements;
        assert!(cells[1].y < cells[0].y && (cells[1].x - cells[0].x).abs() < 1e-9);
        assert!(cells[2].x > cells[0].x);
    }

    #[test]
    fn right_to_left_mirrors_columns() {
        let mut c = config(1, 2);
        c.direction = ReadingDirection::RightToLeft;
        let cells = &build_sheets(&c, &pages(2)).unwrap()[0].placements;
        assert!(cells[0].x > cells[1].x);
    }

    #[test]
    fn auto_orientation_follows_the_grid_shape() {
        assert_eq!(config(1, 2).sheet_size(), (595.28, 841.89));
        let mut c = config(1, 2);
        c.orientation = Orientation::Auto;
        assert_eq!(c.sheet_size(), (841.89, 595.28));
    }

    #[test]
    fn custom_and_reverse_orders_are_applied() {
        let mut c = config(1, 2);
        c.page_order = PageOrder::Reverse;
        let sheets = build_sheets(&c, &pages(3)).unwrap();
        assert_eq!(sheets[0].placements[0].page, 2);
        c.page_order = PageOrder::Custom {
            pages: vec![0, 0, 2],
        };
        let sheets = build_sheets(&c, &pages(3)).unwrap();
        assert_eq!(sheets.len(), 2);
        assert_eq!(sheets[0].placements[1].page, 0);
        c.page_order = PageOrder::Custom { pages: vec![5] };
        assert!(build_sheets(&c, &pages(3)).is_err());
    }

    #[test]
    fn impossible_layouts_are_rejected() {
        let mut c = config(2, 2);
        c.margin_left = 560.0;
        assert!(build_sheets(&c, &pages(1)).is_err());
        assert!(build_sheets(&config(0, 2), &pages(1)).is_err());
        assert!(build_sheets(&config(2, 11), &pages(1)).is_err());
        let mut c = config(2, 2);
        c.gutter_x = -1.0;
        assert!(build_sheets(&c, &pages(1)).is_err());
        assert!(build_sheets(&config(2, 2), &[]).is_err());
    }
}
