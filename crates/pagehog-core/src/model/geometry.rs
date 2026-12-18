#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    pub visible: [f64; 4],
    pub rotation: u16,
}

impl PageGeometry {
    pub fn display_size(&self) -> (f64, f64) {
        let width = self.visible[2] - self.visible[0];
        let height = self.visible[3] - self.visible[1];
        if self.rotation % 180 == 90 {
            (height, width)
        } else {
            (width, height)
        }
    }

    pub fn to_user(&self, u: f64, v: f64) -> [f64; 2] {
        let (display_width, display_height) = self.display_size();
        let width = self.visible[2] - self.visible[0];
        let height = self.visible[3] - self.visible[1];
        let (px, py) = (u * display_width, v * display_height);
        let (a, b) = match self.rotation % 360 {
            90 => (py, px),
            180 => (width - px, py),
            270 => (width - py, height - px),
            _ => (px, height - py),
        };
        [self.visible[0] + a, self.visible[1] + b]
    }

    pub fn to_display(&self, x: f64, y: f64) -> [f64; 2] {
        let (display_width, display_height) = self.display_size();
        let width = self.visible[2] - self.visible[0];
        let height = self.visible[3] - self.visible[1];
        let (a, b) = (x - self.visible[0], y - self.visible[1]);
        let (px, py) = match self.rotation % 360 {
            90 => (b, a),
            180 => (width - a, b),
            270 => (height - b, width - a),
            _ => (a, height - b),
        };
        [px / display_width, py / display_height]
    }

    pub fn rect_to_user(&self, rect: [f64; 4]) -> [f64; 4] {
        let first = self.to_user(rect[0], rect[1]);
        let second = self.to_user(rect[0] + rect[2], rect[1] + rect[3]);
        [
            first[0].min(second[0]),
            first[1].min(second[1]),
            first[0].max(second[0]),
            first[1].max(second[1]),
        ]
    }
}

pub fn fit_matrix(bbox: [f64; 4], rotation: u16, cell: [f64; 4]) -> [f64; 6] {
    let (sin, cos) = match rotation % 360 {
        90 => (1.0, 0.0),
        180 => (0.0, -1.0),
        270 => (-1.0, 0.0),
        _ => (0.0, 1.0),
    };
    let rotate = |x: f64, y: f64| (x * cos + y * sin, -x * sin + y * cos);
    let corners = [
        rotate(bbox[0], bbox[1]),
        rotate(bbox[2], bbox[1]),
        rotate(bbox[0], bbox[3]),
        rotate(bbox[2], bbox[3]),
    ];
    let min_x = corners.iter().map(|c| c.0).fold(f64::MAX, f64::min);
    let max_x = corners.iter().map(|c| c.0).fold(f64::MIN, f64::max);
    let min_y = corners.iter().map(|c| c.1).fold(f64::MAX, f64::min);
    let max_y = corners.iter().map(|c| c.1).fold(f64::MIN, f64::max);
    let (rw, rh) = ((max_x - min_x).max(1e-9), (max_y - min_y).max(1e-9));
    let scale = (cell[2] / rw).min(cell[3] / rh);
    let offset_x = cell[0] + (cell[2] - rw * scale) / 2.0 - min_x * scale;
    let offset_y = cell[1] + (cell[3] - rh * scale) / 2.0 - min_y * scale;
    [
        cos * scale,
        -sin * scale,
        sin * scale,
        cos * scale,
        offset_x,
        offset_y,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f64; 2], b: [f64; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    fn apply(m: [f64; 6], x: f64, y: f64) -> [f64; 2] {
        [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]
    }

    #[test]
    fn fit_matrix_centres_and_scales_into_the_cell() {
        let m = fit_matrix([0.0, 0.0, 200.0, 100.0], 0, [10.0, 10.0, 100.0, 100.0]);
        assert!(close(apply(m, 0.0, 0.0), [10.0, 35.0]));
        assert!(close(apply(m, 200.0, 100.0), [110.0, 85.0]));
    }

    #[test]
    fn fit_matrix_rotates_clockwise_before_fitting() {
        let m = fit_matrix([0.0, 0.0, 100.0, 200.0], 90, [0.0, 0.0, 200.0, 100.0]);
        assert!(close(apply(m, 0.0, 0.0), [0.0, 100.0]));
        assert!(close(apply(m, 0.0, 200.0), [200.0, 100.0]));
        assert!(close(apply(m, 100.0, 0.0), [0.0, 0.0]));
    }

    #[test]
    fn display_mapping_round_trips() {
        for rotation in [0, 90, 180, 270] {
            let g = PageGeometry {
                visible: [5.0, 7.0, 105.0, 207.0],
                rotation,
            };
            for (u, v) in [(0.0, 0.0), (0.3, 0.8), (1.0, 1.0)] {
                let user = g.to_user(u, v);
                let back = g.to_display(user[0], user[1]);
                assert!(close(back, [u, v]), "rotation {rotation}");
            }
        }
    }

    #[test]
    fn unrotated_top_left_maps_to_top_left_of_the_box() {
        let g = PageGeometry {
            visible: [10.0, 20.0, 110.0, 220.0],
            rotation: 0,
        };
        assert!(close(g.to_user(0.0, 0.0), [10.0, 220.0]));
        assert!(close(g.to_user(1.0, 1.0), [110.0, 20.0]));
    }

    #[test]
    fn rotation_ninety_puts_the_original_bottom_left_at_display_top_left() {
        let g = PageGeometry {
            visible: [0.0, 0.0, 100.0, 200.0],
            rotation: 90,
        };
        assert_eq!(g.display_size(), (200.0, 100.0));
        assert!(close(g.to_user(0.0, 0.0), [0.0, 0.0]));
        assert!(close(g.to_user(1.0, 0.0), [0.0, 200.0]));
        assert!(close(g.to_user(0.0, 1.0), [100.0, 0.0]));
    }

    #[test]
    fn rotation_one_eighty_and_two_seventy_cover_opposite_corners() {
        let g180 = PageGeometry {
            visible: [0.0, 0.0, 100.0, 200.0],
            rotation: 180,
        };
        assert!(close(g180.to_user(0.0, 0.0), [100.0, 0.0]));
        let g270 = PageGeometry {
            visible: [0.0, 0.0, 100.0, 200.0],
            rotation: 270,
        };
        assert!(close(g270.to_user(0.0, 0.0), [100.0, 200.0]));
        assert!(close(g270.to_user(1.0, 1.0), [0.0, 0.0]));
    }
}
