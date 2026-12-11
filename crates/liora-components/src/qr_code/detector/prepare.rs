use std::{cmp, num::NonZeroUsize};

use crate::qr_code::detector::identify::Point;
use lru::LruCache;

pub struct PreparedImage<S> {
    buffer: S,
    cache: LruCache<u8, ColoredRegion>,
}

impl<S> Clone for PreparedImage<S>
where
    S: Clone,
{
    fn clone(&self) -> Self {
        let mut cache = LruCache::new(self.cache.cap());
        for (k, v) in self.cache.iter() {
            cache.put(*k, *v);
        }

        PreparedImage {
            buffer: self.buffer.clone(),
            cache,
        }
    }
}

pub(crate) trait ImageBuffer {
    fn width(&self) -> usize;
    fn height(&self) -> usize;

    fn get_pixel(&self, x: usize, y: usize) -> u8;
    fn set_pixel(&mut self, x: usize, y: usize, val: u8);
}

impl ImageBuffer for image::GrayImage {
    fn width(&self) -> usize {
        self.width() as usize
    }
    fn height(&self) -> usize {
        self.height() as usize
    }
    fn get_pixel(&self, x: usize, y: usize) -> u8 {
        self.get_pixel(x as u32, y as u32).0[0]
    }
    fn set_pixel(&mut self, x: usize, y: usize, val: u8) {
        self.put_pixel(x as u32, y as u32, image::Luma([val]));
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Row {
    pub left: usize,
    pub right: usize,
    pub y: usize,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PixelColor {
    White,
    Black,
    CapStone,
    Alignment,
    Tmp1,
    Discarded(u8),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ColoredRegion {
    Unclaimed {
        color: PixelColor,
        src_x: usize,
        src_y: usize,
        pixel_count: usize,
    },
    CapStone,
    Alignment,
    Tmp1,
}

impl From<u8> for PixelColor {
    fn from(x: u8) -> Self {
        match x {
            0 => PixelColor::White,
            1 => PixelColor::Black,
            2 => PixelColor::CapStone,
            3 => PixelColor::Alignment,
            4 => PixelColor::Tmp1,
            x => PixelColor::Discarded(x - 5),
        }
    }
}

impl From<PixelColor> for u8 {
    fn from(c: PixelColor) -> Self {
        match c {
            PixelColor::White => 0,
            PixelColor::Black => 1,
            PixelColor::CapStone => 2,
            PixelColor::Alignment => 3,
            PixelColor::Tmp1 => 4,
            PixelColor::Discarded(x) => x + 5,
        }
    }
}

impl PartialEq<u8> for PixelColor {
    fn eq(&self, other: &u8) -> bool {
        let rep: u8 = (*self).into();
        rep == *other
    }
}

pub trait AreaFiller {
    fn update(&mut self, row: Row);
}

impl<F> AreaFiller for F
where
    F: FnMut(Row),
{
    fn update(&mut self, row: Row) {
        self(row)
    }
}

struct AreaCounter(usize);

impl AreaFiller for AreaCounter {
    fn update(&mut self, row: Row) {
        self.0 += row.right - row.left + 1;
    }
}

impl<S> PreparedImage<S>
where
    S: ImageBuffer,
{
    pub(crate) fn prepare(mut buf: S) -> Result<Self, crate::qr_code::detector::DetectorError> {
        let w = buf.width();
        let h = buf.height();
        let mut row_average = vec![0usize; w];
        let mut avg_v = 0;
        let mut avg_u = 0;

        let threshold_s = cmp::max(w / 8, 1);

        for y in 0..h {
            row_average.fill(0);

            for x in 0..w {
                let (v, u) = if y % 2 == 0 {
                    (w - 1 - x, x)
                } else {
                    (x, w - 1 - x)
                };
                avg_v = usize::try_from(
                    (avg_v as u128 * (threshold_s - 1) as u128) / threshold_s as u128,
                )
                .map_err(|_| crate::qr_code::detector::DetectorError::ArithmeticOverflow)?
                .checked_add(buf.get_pixel(v, y) as usize)
                .ok_or(crate::qr_code::detector::DetectorError::ArithmeticOverflow)?;
                avg_u = usize::try_from(
                    (avg_u as u128 * (threshold_s - 1) as u128) / threshold_s as u128,
                )
                .map_err(|_| crate::qr_code::detector::DetectorError::ArithmeticOverflow)?
                .checked_add(buf.get_pixel(u, y) as usize)
                .ok_or(crate::qr_code::detector::DetectorError::ArithmeticOverflow)?;
                row_average[v] = row_average[v]
                    .checked_add(avg_v)
                    .ok_or(crate::qr_code::detector::DetectorError::ArithmeticOverflow)?;
                row_average[u] = row_average[u]
                    .checked_add(avg_u)
                    .ok_or(crate::qr_code::detector::DetectorError::ArithmeticOverflow)?;
            }

            for (x, average) in row_average.iter().enumerate() {
                let threshold = (*average as u128 * 95) / (200 * threshold_s as u128);
                let fill = if (buf.get_pixel(x, y) as u128) < threshold {
                    PixelColor::Black
                } else {
                    PixelColor::White
                };
                buf.set_pixel(x, y, fill.into());
            }
        }

        Ok(PreparedImage {
            buffer: buf,
            cache: LruCache::new(NonZeroUsize::MIN.saturating_add(250)),
        })
    }

    pub fn width(&self) -> usize {
        self.buffer.width()
    }

    pub fn height(&self) -> usize {
        self.buffer.height()
    }

    pub(crate) fn get_region(
        &mut self,
        (x, y): (usize, usize),
    ) -> Result<ColoredRegion, crate::qr_code::detector::DetectorError> {
        if x >= self.width() || y >= self.height() {
            return Err(crate::qr_code::detector::DetectorError::InvalidRegionCoordinate { x, y });
        }
        let color: PixelColor = self.buffer.get_pixel(x, y).into();
        match color {
            PixelColor::Discarded(r) => self
                .cache
                .get(&r)
                .copied()
                .ok_or(crate::qr_code::detector::DetectorError::MissingCachedRegion(r)),
            PixelColor::Black => {
                let cache_fill = self.cache.len();
                let reg_idx = if cache_fill == self.cache.cap().get() {
                    let Some((c, reg)) = self.cache.pop_lru() else {
                        return Err(
                            crate::qr_code::detector::DetectorError::MissingCachedRegion(u8::MAX),
                        );
                    };
                    if let ColoredRegion::Unclaimed {
                        src_x,
                        src_y,
                        color,
                        ..
                    } = reg
                    {
                        let _ = self.flood_fill(
                            src_x,
                            src_y,
                            color.into(),
                            PixelColor::Black.into(),
                            |_| (),
                        );
                    }
                    c
                } else {
                    cache_fill as u8
                };
                let next_color = PixelColor::Discarded(reg_idx);
                let count = self
                    .repaint_and_apply((x, y), next_color, AreaCounter(0))?
                    .0;
                let region = ColoredRegion::Unclaimed {
                    color: next_color,
                    src_x: x,
                    src_y: y,
                    pixel_count: count,
                };
                self.cache.put(reg_idx, region);
                Ok(region)
            }
            PixelColor::Tmp1 => Ok(ColoredRegion::Tmp1),
            PixelColor::Alignment => Ok(ColoredRegion::Alignment),
            PixelColor::CapStone => Ok(ColoredRegion::CapStone),
            PixelColor::White => Err(crate::qr_code::detector::DetectorError::InvalidRegionColor),
        }
    }

    pub(crate) fn repaint_and_apply<F>(
        &mut self,
        (x, y): (usize, usize),
        target_color: PixelColor,
        fill: F,
    ) -> Result<F, crate::qr_code::detector::DetectorError>
    where
        F: AreaFiller,
    {
        if x >= self.width() || y >= self.height() {
            return Err(crate::qr_code::detector::DetectorError::InvalidRegionCoordinate { x, y });
        }
        let src = self.buffer.get_pixel(x, y);
        if PixelColor::White == src || target_color == src {
            return Err(crate::qr_code::detector::DetectorError::InvalidRepaint);
        }
        Ok(self.flood_fill(x, y, src, target_color.into(), fill))
    }

    pub fn get_pixel_at_point(&self, p: Point) -> PixelColor {
        let x = p.x.clamp(0, (self.width() - 1) as i32);
        let y = p.y.clamp(0, (self.height() - 1) as i32);
        self.buffer.get_pixel(x as usize, y as usize).into()
    }

    pub fn get_pixel_at(&self, x: usize, y: usize) -> PixelColor {
        self.buffer.get_pixel(x, y).into()
    }

    fn flood_fill<F>(&mut self, x: usize, y: usize, from: u8, to: u8, mut fill: F) -> F
    where
        F: AreaFiller,
    {
        let w = self.width();
        let mut queue = Vec::new();
        queue.push((x, y));

        while let Some((x, y)) = queue.pop() {
            if self.buffer.get_pixel(x, y) == to || self.buffer.get_pixel(x, y) != from {
                continue;
            }

            let mut left = x;
            let mut right = x;

            while left > 0 && self.buffer.get_pixel(left - 1, y) == from {
                left -= 1;
            }
            while right < w - 1 && self.buffer.get_pixel(right + 1, y) == from {
                right += 1
            }

            for idx in left..=right {
                self.buffer.set_pixel(idx, y, to);
            }

            fill.update(Row { left, right, y });

            if y > 0 {
                let mut seeded_previous = false;
                for x in left..=right {
                    let p = self.buffer.get_pixel(x, y - 1);
                    if p == from {
                        if !seeded_previous {
                            queue.push((x, y - 1));
                        }
                        seeded_previous = true;
                    } else {
                        seeded_previous = false;
                    }
                }
            }
            if y < self.height() - 1 {
                let mut seeded_previous = false;
                for x in left..=right {
                    let p = self.buffer.get_pixel(x, y + 1);
                    if p == from {
                        if !seeded_previous {
                            queue.push((x, y + 1));
                        }
                        seeded_previous = true;
                    } else {
                        seeded_previous = false;
                    }
                }
            }
        }
        fill
    }
}
