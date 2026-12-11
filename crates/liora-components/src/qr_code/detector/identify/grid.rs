use std::{cmp, mem};

use crate::qr_code::detector::{
    detect::CapStone,
    geometry,
    identify::{Point, match_capstones::CapStoneGroup},
    prepare::{AreaFiller, ColoredRegion, ImageBuffer, PixelColor, PreparedImage, Row},
};

#[derive(Debug, Clone)]
pub struct SkewedGridLocation {
    pub grid_size: usize,
    pub c: geometry::Perspective,
}

impl SkewedGridLocation {
    pub fn from_group<S>(
        img: &mut PreparedImage<S>,
        mut group: CapStoneGroup,
    ) -> Result<Option<Self>, crate::qr_code::detector::DetectorError>
    where
        S: ImageBuffer,
    {
        let h0 = group.0.center;
        let mut hd = (
            i64::from(group.2.center.x) - i64::from(group.0.center.x),
            i64::from(group.2.center.y) - i64::from(group.0.center.y),
        );

        let cross = (i128::from(group.1.center.x) - i128::from(h0.x)) * -i128::from(hd.1)
            + (i128::from(group.1.center.y) - i128::from(h0.y)) * i128::from(hd.0);
        if cross > 0 {
            mem::swap(&mut group.0, &mut group.2);
            hd.0 = -hd.0;
            hd.1 = -hd.1
        }

        if rotate_capstone(&mut group.0, &h0, &hd).is_none()
            || rotate_capstone(&mut group.1, &h0, &hd).is_none()
            || rotate_capstone(&mut group.2, &h0, &hd).is_none()
        {
            return Ok(None);
        }

        let Some(grid_size) = measure_timing_pattern(img, &group) else {
            return Ok(None);
        };

        let Some(mut align) = geometry::line_intersect(
            &group.0.corners[0],
            &group.0.corners[1],
            &group.2.corners[0],
            &group.2.corners[3],
        ) else {
            return Ok(None);
        };

        if grid_size > 21 {
            let Some(found_align) = find_alignment_pattern(img, align, &group.0, &group.2)? else {
                return Ok(None);
            };
            align = found_align;
            let score =
                -i128::from(hd.1) * i128::from(align.x) + i128::from(hd.0) * i128::from(align.y);
            let finder = LeftMostFinder {
                line_p: hd,
                best: align,
                score,
            };
            let (Ok(align_x), Ok(align_y)) = (usize::try_from(align.x), usize::try_from(align.y))
            else {
                return Ok(None);
            };
            if align_x >= img.width() || align_y >= img.height() {
                return Ok(None);
            }
            let found = img.repaint_and_apply((align_x, align_y), PixelColor::Alignment, finder)?;
            align = found.best;
        }

        if version_from_grid_size(grid_size).is_none() {
            return Ok(None);
        }
        let Some(c) = setup_perspective(img, &group, align, grid_size) else {
            return Ok(None);
        };
        Ok(Some(SkewedGridLocation { grid_size, c }))
    }

    pub(crate) fn into_detected_grid<S>(
        self,
        img: &PreparedImage<S>,
    ) -> Result<crate::qr_code::detector::DetectedGrid, crate::qr_code::detector::DetectorError>
    where
        S: ImageBuffer,
    {
        let [top_left, top_right, bottom_right, bottom_left] = [
            self.c.map(0.0, 0.0),
            self.c.map(self.grid_size as f64 + 1.0, 0.0),
            self.c
                .map(self.grid_size as f64 + 1.0, self.grid_size as f64 + 1.0),
            self.c.map(0.0, self.grid_size as f64 + 1.0),
        ];
        let bounds = [
            top_left.ok_or(crate::qr_code::detector::DetectorError::InvalidGridMapping)?,
            top_right.ok_or(crate::qr_code::detector::DetectorError::InvalidGridMapping)?,
            bottom_right.ok_or(crate::qr_code::detector::DetectorError::InvalidGridMapping)?,
            bottom_left.ok_or(crate::qr_code::detector::DetectorError::InvalidGridMapping)?,
        ];
        let capacity = self
            .grid_size
            .checked_mul(self.grid_size)
            .ok_or(crate::qr_code::detector::DetectorError::ArithmeticOverflow)?;
        let mut bits = Vec::with_capacity(capacity);
        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let point = self
                    .c
                    .map(x as f64 + 0.5, y as f64 + 0.5)
                    .ok_or(crate::qr_code::detector::DetectorError::InvalidGridMapping)?;
                bits.push(PixelColor::White != img.get_pixel_at_point(point));
            }
        }
        Ok(crate::qr_code::detector::DetectedGrid::new(
            self.grid_size,
            bits,
            bounds,
        ))
    }
}

fn version_from_grid_size(grid_size: usize) -> Option<usize> {
    if grid_size < 21 || !(grid_size - 17).is_multiple_of(4) {
        return None;
    }
    let version = (grid_size - 17) / 4;
    (version <= 40).then_some(version)
}

fn alignment_positions(version: usize) -> Option<Vec<usize>> {
    if !(1..=40).contains(&version) {
        return None;
    }
    if version == 1 {
        return Some(Vec::new());
    }
    let size = version.checked_mul(4)?.checked_add(17)?;
    if version <= 6 {
        return Some(vec![6, size - 7]);
    }
    if version == 21 {
        return Some(vec![6, 28, 50, 72, 92]);
    }
    let count = version / 7 + 2;
    let step = if version == 32 {
        26
    } else {
        (version * 4 + count * 2 + 1) / (count * 2 - 2) * 2
    };
    let mut positions = vec![6];
    positions.extend((0..count - 1).rev().map(|index| size - 7 - step * index));
    Some(positions)
}

fn setup_perspective<S>(
    img: &PreparedImage<S>,
    caps: &CapStoneGroup,
    align: Point,
    grid_size: usize,
) -> Option<geometry::Perspective>
where
    S: ImageBuffer,
{
    let initial = geometry::Perspective::create(
        &[
            caps.1.corners[0],
            caps.2.corners[0],
            align,
            caps.0.corners[0],
        ],
        (grid_size - 7) as f64,
        (grid_size - 7) as f64,
    )?;

    jiggle_perspective(img, initial, grid_size)
}

fn rotate_capstone(cap: &mut CapStone, h0: &Point, hd: &(i64, i64)) -> Option<()> {
    let (best_idx, _) = cap.corners.iter().enumerate().min_by_key(|(_, point)| {
        (i128::from(point.x) - i128::from(h0.x)) * -i128::from(hd.1)
            + (i128::from(point.y) - i128::from(h0.y)) * i128::from(hd.0)
    })?;
    cap.corners.rotate_left(best_idx);
    cap.c = geometry::Perspective::create(&cap.corners, 7.0, 7.0)?;
    Some(())
}

fn measure_timing_pattern<S>(img: &PreparedImage<S>, caps: &CapStoneGroup) -> Option<usize>
where
    S: ImageBuffer,
{
    const US: [f64; 3] = [6.5f64, 6.5f64, 0.5f64];
    const VS: [f64; 3] = [0.5f64, 6.5f64, 6.5f64];
    let tpet0 = caps.0.c.map(US[0], VS[0])?;
    let tpet1 = caps.1.c.map(US[1], VS[1])?;
    let tpet2 = caps.2.c.map(US[2], VS[2])?;

    let hscan = timing_scan(img, &tpet1, &tpet2);
    let vscan = timing_scan(img, &tpet1, &tpet0);

    let scan = cmp::max(hscan, vscan);

    if scan == 0 {
        return None;
    }
    let size = scan + 13;
    let ver = (size as f64 - 15.0).floor() as usize / 4;
    Some(ver * 4 + 17)
}

fn timing_scan<S>(img: &PreparedImage<S>, p0: &Point, p1: &Point) -> usize
where
    S: ImageBuffer,
{
    let mut count = 0;
    let mut previous = None;
    for p in geometry::BresenhamScan::new(p0, p1) {
        let pixel = img.get_pixel_at_point(p);
        if let Some(previous) = previous
            && previous != pixel
        {
            count += 1;
        }
        previous = Some(pixel);
    }

    count
}

fn find_alignment_pattern<S>(
    img: &mut PreparedImage<S>,
    mut align_seed: Point,
    c0: &CapStone,
    c2: &CapStone,
) -> Result<Option<Point>, crate::qr_code::detector::DetectorError>
where
    S: ImageBuffer,
{
    let Some((u, v)) = c0.c.unmap(&align_seed) else {
        return Ok(None);
    };
    let Some(a) = c0.c.map(u, v + 1.0) else {
        return Ok(None);
    };
    let Some((u, v)) = c2.c.unmap(&align_seed) else {
        return Ok(None);
    };
    let Some(c) = c2.c.map(u + 1.0, v) else {
        return Ok(None);
    };
    let area = (i128::from(a.x) - i128::from(align_seed.x))
        * -(i128::from(c.y) - i128::from(align_seed.y))
        + (i128::from(a.y) - i128::from(align_seed.y))
            * (i128::from(c.x) - i128::from(align_seed.x));
    let Ok(size_estimate) = usize::try_from(area.unsigned_abs()) else {
        return Ok(None);
    };

    let mut dir = 0;
    let mut step_size: usize = 1;

    while (step_size as u128) * (step_size as u128) < (size_estimate as u128) * 100 {
        const DX_MAP: [i32; 4] = [1, 0, -1, 0];
        const DY_MAP: [i32; 4] = [0, -1, 0, 1];
        for _pass in 0..step_size {
            if let (Ok(x), Ok(y)) = (usize::try_from(align_seed.x), usize::try_from(align_seed.y))
                && x < img.width()
                && y < img.height()
                && PixelColor::White != img.get_pixel_at(x, y)
                && let ColoredRegion::Unclaimed { pixel_count, .. } = img.get_region((x, y))?
                && (pixel_count as u128) >= (size_estimate as u128) / 2
                && (pixel_count as u128) <= (size_estimate as u128) * 2
            {
                return Ok(Some(align_seed));
            }

            let (Some(x), Some(y)) = (
                align_seed.x.checked_add(DX_MAP[dir]),
                align_seed.y.checked_add(DY_MAP[dir]),
            ) else {
                return Ok(None);
            };
            align_seed = Point { x, y };
        }

        dir = (dir + 1) % 4;
        if dir & 1 == 0 {
            let Some(next_step_size) = step_size.checked_add(1) else {
                return Ok(None);
            };
            step_size = next_step_size;
        }
    }
    Ok(None)
}

struct LeftMostFinder {
    line_p: (i64, i64),
    best: Point,
    score: i128,
}

impl AreaFiller for LeftMostFinder {
    fn update(&mut self, row: Row) {
        let left_d = -i128::from(self.line_p.1) * row.left as i128
            + i128::from(self.line_p.0) * row.y as i128;
        let right_d = -i128::from(self.line_p.1) * row.right as i128
            + i128::from(self.line_p.0) * row.y as i128;

        if left_d < self.score {
            self.score = left_d;
            self.best.x = row.left as i32;
            self.best.y = row.y as i32;
        }

        if right_d < self.score {
            self.score = right_d;
            self.best.x = row.right as i32;
            self.best.y = row.y as i32;
        }
    }
}

fn jiggle_perspective<S>(
    img: &PreparedImage<S>,
    mut perspective: geometry::Perspective,
    grid_size: usize,
) -> Option<geometry::Perspective>
where
    S: ImageBuffer,
{
    let mut best = fitness_all(img, &perspective, grid_size)?;
    let mut adjustments: [f64; 8] = [
        perspective.0[0] * 0.02f64,
        perspective.0[1] * 0.02f64,
        perspective.0[2] * 0.02f64,
        perspective.0[3] * 0.02f64,
        perspective.0[4] * 0.02f64,
        perspective.0[5] * 0.02f64,
        perspective.0[6] * 0.02f64,
        perspective.0[7] * 0.02f64,
    ];

    for _pass in 0..5 {
        for i in 0..16 {
            let j = i >> 1;
            let old = perspective.0[j];
            let step = adjustments[j];

            let new = if i & 1 != 0 { old + step } else { old - step };

            perspective.0[j] = new;
            let Some(test) = fitness_all(img, &perspective, grid_size) else {
                perspective.0[j] = old;
                continue;
            };
            if test > best {
                best = test
            } else {
                perspective.0[j] = old
            }
        }

        for adjustment in &mut adjustments {
            *adjustment *= 0.5f64;
        }
    }
    Some(perspective)
}

fn fitness_all<S>(
    img: &PreparedImage<S>,
    perspective: &geometry::Perspective,
    grid_size: usize,
) -> Option<i32>
where
    S: ImageBuffer,
{
    let version = version_from_grid_size(grid_size)?;
    let apat = alignment_positions(version)?;
    let mut score = 0;

    for i in 0..(grid_size as i32 - 14) {
        let expect = if 0 != i & 1 { 1 } else { -1 };
        score += fitness_cell(img, perspective, i + 7, 6)? * expect;
        score += fitness_cell(img, perspective, 6, i + 7)? * expect;
    }

    score += fitness_capstone(img, perspective, 0, 0)?;
    score += fitness_capstone(img, perspective, grid_size as i32 - 7, 0)?;
    score += fitness_capstone(img, perspective, 0, grid_size as i32 - 7)?;

    let ap_count = apat.len();
    for &position in apat.iter().take(ap_count.saturating_sub(1)).skip(1) {
        score += fitness_apat(img, perspective, 6, position as i32)?;
        score += fitness_apat(img, perspective, position as i32, 6)?;
    }
    for i in 1..ap_count {
        for j in 1..ap_count {
            score += fitness_apat(img, perspective, apat[i] as i32, apat[j] as i32)?;
        }
    }
    Some(score)
}

fn fitness_apat<S>(
    img: &PreparedImage<S>,
    perspective: &geometry::Perspective,
    cx: i32,
    cy: i32,
) -> Option<i32>
where
    S: ImageBuffer,
{
    Some(
        fitness_cell(img, perspective, cx, cy)? - fitness_ring(img, perspective, cx, cy, 1)?
            + fitness_ring(img, perspective, cx, cy, 2)?,
    )
}

fn fitness_ring<S>(
    img: &PreparedImage<S>,
    perspective: &geometry::Perspective,
    cx: i32,
    cy: i32,
    radius: i32,
) -> Option<i32>
where
    S: ImageBuffer,
{
    let mut score = 0;
    for i in 0..(radius * 2) {
        score += fitness_cell(img, perspective, cx - radius + i, cy - radius)?;
        score += fitness_cell(img, perspective, cx - radius, cy + radius - i)?;
        score += fitness_cell(img, perspective, cx + radius, cy - radius + i)?;
        score += fitness_cell(img, perspective, cx + radius - i, cy + radius)?;
    }
    Some(score)
}

fn fitness_cell<S>(
    img: &PreparedImage<S>,
    perspective: &geometry::Perspective,
    x: i32,
    y: i32,
) -> Option<i32>
where
    S: ImageBuffer,
{
    const OFFSETS: [f64; 3] = [0.3f64, 0.5f64, 0.7f64];
    let mut score = 0;
    for offset_v in OFFSETS {
        for offset_u in OFFSETS {
            let p = perspective.map(x as f64 + offset_u, y as f64 + offset_v)?;
            if !(p.y < 0 || p.y as usize >= img.height() || p.x < 0 || p.x as usize >= img.width())
            {
                if PixelColor::White != img.get_pixel_at_point(p) {
                    score += 1
                } else {
                    score -= 1
                }
            }
        }
    }
    Some(score)
}

fn fitness_capstone<S>(
    img: &PreparedImage<S>,
    perspective: &geometry::Perspective,
    x: i32,
    y: i32,
) -> Option<i32>
where
    S: ImageBuffer,
{
    Some(
        fitness_cell(img, perspective, x + 3, y + 3)?
            + fitness_ring(img, perspective, x + 3, y + 3, 1)?
            - fitness_ring(img, perspective, x + 3, y + 3, 2)?
            + fitness_ring(img, perspective, x + 3, y + 3, 3)?,
    )
}

#[cfg(test)]
mod tests {
    use super::{SkewedGridLocation, alignment_positions, find_alignment_pattern};
    use crate::qr_code::detector::{
        DetectorError,
        detect::CapStone,
        geometry::Perspective,
        identify::Point,
        prepare::{PixelColor, PreparedImage},
    };
    use image::{GrayImage, Luma};

    #[test]
    fn alignment_search_advances_past_claimed_regions() -> Result<(), DetectorError> {
        for claimed in [
            PixelColor::CapStone,
            PixelColor::Alignment,
            PixelColor::Tmp1,
        ] {
            let mut image = GrayImage::from_pixel(16, 16, Luma([255]));
            image.put_pixel(5, 5, Luma([0]));
            image.put_pixel(7, 5, Luma([0]));
            let mut image = PreparedImage::prepare(image)?;
            let _ = image.repaint_and_apply((5, 5), claimed, |_| ())?;
            let seed = Point { x: 5, y: 5 };
            let cap = CapStone {
                corners: [seed; 4],
                center: seed,
                c: Perspective([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]),
            };
            assert_eq!(
                find_alignment_pattern(&mut image, seed, &cap, &cap)?,
                Some(Point { x: 7, y: 5 }),
                "claimed region: {claimed:?}",
            );
        }
        Ok(())
    }

    #[test]
    fn accepted_grid_with_invalid_projection_returns_an_error() -> Result<(), DetectorError> {
        let image = PreparedImage::prepare(GrayImage::new(1, 1))?;
        for (size, c) in [
            (21, Perspective([f64::NAN; 8])),
            (21, Perspective([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, -2.0, 0.0])),
        ] {
            let location = SkewedGridLocation { grid_size: size, c };
            assert!(matches!(
                location.into_detected_grid(&image),
                Err(DetectorError::InvalidGridMapping)
            ));
        }
        Ok(())
    }

    #[test]
    fn all_alignment_positions_match_published_rqrr_0_11() {
        // Alignment-only expectations from rqrr revision a62fda575254a1de532c8eaf5785c3d74f4eeb1a under LICENSE-rqrr
        const EXPECTED: [[usize; 7]; 40] = [
            [0, 0, 0, 0, 0, 0, 0],
            [6, 18, 0, 0, 0, 0, 0],
            [6, 22, 0, 0, 0, 0, 0],
            [6, 26, 0, 0, 0, 0, 0],
            [6, 30, 0, 0, 0, 0, 0],
            [6, 34, 0, 0, 0, 0, 0],
            [6, 22, 38, 0, 0, 0, 0],
            [6, 24, 42, 0, 0, 0, 0],
            [6, 26, 46, 0, 0, 0, 0],
            [6, 28, 50, 0, 0, 0, 0],
            [6, 30, 54, 0, 0, 0, 0],
            [6, 32, 58, 0, 0, 0, 0],
            [6, 34, 62, 0, 0, 0, 0],
            [6, 26, 46, 66, 0, 0, 0],
            [6, 26, 48, 70, 0, 0, 0],
            [6, 26, 50, 74, 0, 0, 0],
            [6, 30, 54, 78, 0, 0, 0],
            [6, 30, 56, 82, 0, 0, 0],
            [6, 30, 58, 86, 0, 0, 0],
            [6, 34, 62, 90, 0, 0, 0],
            [6, 28, 50, 72, 92, 0, 0],
            [6, 26, 50, 74, 98, 0, 0],
            [6, 30, 54, 78, 102, 0, 0],
            [6, 28, 54, 80, 106, 0, 0],
            [6, 32, 58, 84, 110, 0, 0],
            [6, 30, 58, 86, 114, 0, 0],
            [6, 34, 62, 90, 118, 0, 0],
            [6, 26, 50, 74, 98, 122, 0],
            [6, 30, 54, 78, 102, 126, 0],
            [6, 26, 52, 78, 104, 130, 0],
            [6, 30, 56, 82, 108, 134, 0],
            [6, 34, 60, 86, 112, 138, 0],
            [6, 30, 58, 86, 114, 142, 0],
            [6, 34, 62, 90, 118, 146, 0],
            [6, 30, 54, 78, 102, 126, 150],
            [6, 24, 50, 76, 102, 128, 154],
            [6, 28, 54, 80, 106, 132, 158],
            [6, 32, 58, 84, 110, 136, 162],
            [6, 26, 54, 82, 110, 138, 166],
            [6, 30, 58, 86, 114, 142, 170],
        ];
        for (index, expected) in EXPECTED.iter().enumerate() {
            let expected: Vec<_> = expected
                .iter()
                .copied()
                .take_while(|value| *value != 0)
                .collect();
            assert_eq!(
                alignment_positions(index + 1),
                Some(expected),
                "version {}",
                index + 1
            );
        }
    }
}
