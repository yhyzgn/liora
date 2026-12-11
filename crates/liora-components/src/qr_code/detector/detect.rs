use crate::qr_code::detector::prepare::{AreaFiller, ImageBuffer, PixelColor};
use crate::qr_code::detector::{
    geometry::Perspective,
    identify::Point,
    prepare::{ColoredRegion, PreparedImage, Row},
};

#[derive(Debug, Clone)]
pub(crate) struct CapStone {
    pub(crate) corners: [Point; 4],

    pub(crate) center: Point,

    pub(crate) c: Perspective,
}

pub fn capstones_from_image<S>(
    img: &mut PreparedImage<S>,
) -> Result<Vec<CapStone>, crate::qr_code::detector::DetectorError>
where
    S: ImageBuffer,
{
    let mut res = Vec::new();

    for y in 0..img.height() {
        let mut finder = LineScanner::new(img.get_pixel_at(0, y));
        for x in 1..img.width() {
            let linepos = match finder.advance(img.get_pixel_at(x, y)) {
                Some(l) => l,
                None => continue,
            };

            if !is_capstone(img, &linepos, y)? {
                continue;
            }

            let Some(cap) = create_capstone(img, &linepos, y)? else {
                continue;
            };

            res.push(cap);
        }

        if let Some(linepos) = finder.advance(PixelColor::White) {
            if !is_capstone(img, &linepos, y)? {
                continue;
            }

            let Some(cap) = create_capstone(img, &linepos, y)? else {
                continue;
            };

            res.push(cap);
        }
    }
    Ok(res)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct LinePosition {
    left: usize,
    stone: usize,
    right: usize,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct LineScanner {
    lookbehind_buf: [usize; 5],
    last_color: PixelColor,
    run_length: usize,
    color_changes: usize,
    current_position: usize,
}

impl LineScanner {
    fn new(initial_col: PixelColor) -> Self {
        LineScanner {
            lookbehind_buf: [0; 5],
            last_color: initial_col,
            run_length: 1,
            color_changes: 0,
            current_position: 0,
        }
    }

    fn advance(&mut self, color: PixelColor) -> Option<LinePosition> {
        self.current_position += 1;

        if self.last_color == color {
            self.run_length += 1;
            return None;
        }

        self.last_color = color;
        self.lookbehind_buf.rotate_left(1);
        self.lookbehind_buf[4] = self.run_length;
        self.run_length = 1;
        self.color_changes += 1;

        if self.test_for_capstone() {
            Some(LinePosition {
                left: self.current_position - self.lookbehind_buf.iter().sum::<usize>(),
                stone: self.current_position - self.lookbehind_buf[2..].iter().sum::<usize>(),
                right: self.current_position - self.lookbehind_buf[4],
            })
        } else {
            None
        }
    }

    fn test_for_capstone(&self) -> bool {
        if PixelColor::White == self.last_color && self.color_changes >= 5 {
            const CHECK: [usize; 5] = [1, 1, 3, 1, 1];
            let avg = (self.lookbehind_buf[0]
                + self.lookbehind_buf[1]
                + self.lookbehind_buf[3]
                + self.lookbehind_buf[4])
                / 4;
            let err = avg * 3 / 4;
            for (i, expected) in CHECK.iter().enumerate() {
                if self.lookbehind_buf[i] < expected * avg - err
                    || self.lookbehind_buf[i] > expected * avg + err
                {
                    return false;
                }
            }

            true
        } else {
            false
        }
    }
}

fn is_capstone<S>(
    img: &mut PreparedImage<S>,
    linepos: &LinePosition,
    y: usize,
) -> Result<bool, crate::qr_code::detector::DetectorError>
where
    S: ImageBuffer,
{
    let ring_reg = img.get_region((linepos.right, y))?;
    let stone_reg = img.get_region((linepos.stone, y))?;

    if img.get_pixel_at(linepos.left, y) != img.get_pixel_at(linepos.right, y) {
        return Ok(false);
    }

    match (ring_reg, stone_reg) {
        (
            ColoredRegion::Unclaimed {
                color: ring_color,
                pixel_count: ring_count,
                ..
            },
            ColoredRegion::Unclaimed {
                color: stone_color,
                pixel_count: stone_count,
                ..
            },
        ) => {
            if ring_count == 0 {
                return Err(crate::qr_code::detector::DetectorError::InvalidRegionColor);
            }
            let ratio = stone_count as u128 * 100 / ring_count as u128;

            Ok(ring_color != stone_color && 10 < ratio && ratio < 70)
        }
        _ => Ok(false),
    }
}

fn create_capstone<S>(
    img: &mut PreparedImage<S>,
    linepos: &LinePosition,
    y: usize,
) -> Result<Option<CapStone>, crate::qr_code::detector::DetectorError>
where
    S: ImageBuffer,
{
    let start_point = Point {
        x: linepos.right as i32,
        y: y as i32,
    };
    let first_corner_finder = FirstCornerFinder::new(start_point);
    let first_corner_finder =
        img.repaint_and_apply((linepos.right, y), PixelColor::Tmp1, first_corner_finder)?;
    let all_corner_finder = AllCornerFinder::new(start_point, first_corner_finder.best());
    let all_corner_finder =
        img.repaint_and_apply((linepos.right, y), PixelColor::CapStone, all_corner_finder)?;
    let corners = all_corner_finder.best();

    let Some(c) = Perspective::create(&corners, 7.0, 7.0) else {
        return Ok(None);
    };
    let Some(center) = c.map(3.5, 3.5) else {
        return Ok(None);
    };
    Ok(Some(CapStone { c, corners, center }))
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct FirstCornerFinder {
    initial: Point,
    best: Point,
    score: i128,
}

impl FirstCornerFinder {
    fn new(initial: Point) -> Self {
        FirstCornerFinder {
            initial,
            best: Default::default(),
            score: -1,
        }
    }

    fn best(self) -> Point {
        self.best
    }
}

impl AreaFiller for FirstCornerFinder {
    fn update(&mut self, row: Row) {
        let dy = row.y as i128 - i128::from(self.initial.y);
        let l_dx = row.left as i128 - i128::from(self.initial.x);
        let r_dx = row.right as i128 - i128::from(self.initial.x);

        let l_dist = l_dx * l_dx + dy * dy;
        let r_dist = r_dx * r_dx + dy * dy;

        if l_dist > self.score {
            self.score = l_dist;
            self.best = Point {
                x: row.left as i32,
                y: row.y as i32,
            }
        }

        if r_dist > self.score {
            self.score = r_dist;
            self.best = Point {
                x: row.right as i32,
                y: row.y as i32,
            }
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct AllCornerFinder {
    baseline: (i64, i64),
    best: [Point; 4],
    scores: [i128; 4],
}

impl AllCornerFinder {
    fn new(initial: Point, corner: Point) -> Self {
        let baseline = (
            i64::from(corner.x) - i64::from(initial.x),
            i64::from(corner.y) - i64::from(initial.y),
        );

        let parallel_score = i128::from(initial.x) * i128::from(baseline.0)
            + i128::from(initial.y) * i128::from(baseline.1);
        let orthogonal_score = -i128::from(initial.x) * i128::from(baseline.1)
            + i128::from(initial.y) * i128::from(baseline.0);

        AllCornerFinder {
            baseline,
            best: [initial; 4],
            scores: [
                parallel_score,
                orthogonal_score,
                -parallel_score,
                -orthogonal_score,
            ],
        }
    }

    fn best(self) -> [Point; 4] {
        self.best
    }
}

impl AreaFiller for AllCornerFinder {
    fn update(&mut self, row: Row) {
        let l_par_score = row.left as i128 * i128::from(self.baseline.0)
            + row.y as i128 * i128::from(self.baseline.1);
        let l_ort_score = -(row.left as i128) * i128::from(self.baseline.1)
            + row.y as i128 * i128::from(self.baseline.0);
        let l_scores = [l_par_score, l_ort_score, -l_par_score, -l_ort_score];

        let r_par_score = row.right as i128 * i128::from(self.baseline.0)
            + row.y as i128 * i128::from(self.baseline.1);
        let r_ort_score = -(row.right as i128) * i128::from(self.baseline.1)
            + row.y as i128 * i128::from(self.baseline.0);
        let r_scores = [r_par_score, r_ort_score, -r_par_score, -r_ort_score];

        for j in 0..4 {
            if l_scores[j] > self.scores[j] {
                self.scores[j] = l_scores[j];
                self.best[j] = Point {
                    x: row.left as i32,
                    y: row.y as i32,
                }
            }

            if r_scores[j] > self.scores[j] {
                self.scores[j] = r_scores[j];
                self.best[j] = Point {
                    x: row.right as i32,
                    y: row.y as i32,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AllCornerFinder, FirstCornerFinder};
    use crate::qr_code::detector::{
        identify::Point,
        prepare::{AreaFiller, Row},
    };

    #[test]
    fn corner_finder_scores_exceed_i32_without_overflow() {
        let mut first = FirstCornerFinder::new(Point { x: 0, y: 0 });
        first.update(Row {
            left: 0,
            right: 1,
            y: 46_341,
        });
        assert!(first.score > i32::MAX as i128);

        let mut all = AllCornerFinder::new(
            Point {
                x: i32::MAX,
                y: i32::MAX,
            },
            Point {
                x: i32::MIN,
                y: i32::MIN,
            },
        );
        all.update(Row {
            left: i32::MAX as usize,
            right: i32::MAX as usize,
            y: i32::MAX as usize,
        });
        let parallel = -2 * i128::from(i32::MAX) * i128::from(u32::MAX);
        assert_eq!(all.scores, [parallel, 0, -parallel, 0]);
    }
}
