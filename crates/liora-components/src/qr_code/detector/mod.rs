mod detect;
mod geometry;
mod grouping;
mod identify;
mod prepare;

use image::GrayImage;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum DetectorError {
    InvalidImageDimensions { width: u32, height: u32 },
    InvalidRegionCoordinate { x: usize, y: usize },
    MissingCachedRegion(u8),
    InvalidRegionColor,
    InvalidRepaint,
    InvalidGridMapping,
    ArithmeticOverflow,
}
impl fmt::Display for DetectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidImageDimensions { width, height } => write!(
                f,
                "image dimensions {width}x{height} are incompatible with detector coordinates"
            ),
            Self::InvalidRegionCoordinate { x, y } => {
                write!(f, "region coordinate ({x}, {y}) is outside the image")
            }
            Self::MissingCachedRegion(color) => {
                write!(f, "detector region cache has no entry for {color}")
            }
            Self::InvalidRegionColor => {
                f.write_str("detector cannot treat a white pixel as a region")
            }
            Self::InvalidRepaint => {
                f.write_str("detector cannot repaint a white or unchanged region")
            }
            Self::InvalidGridMapping => {
                f.write_str("accepted grid projection is outside supported coordinates")
            }
            Self::ArithmeticOverflow => f.write_str("detector coordinate arithmetic overflowed"),
        }
    }
}
impl std::error::Error for DetectorError {}

pub struct PreparedImage(prepare::PreparedImage<GrayImage>);
impl PreparedImage {
    pub fn prepare(image: GrayImage) -> Result<Self, DetectorError> {
        validate_dimensions(image.width(), image.height())?;
        Ok(Self(prepare::PreparedImage::prepare(image)?))
    }
    pub fn detect_grids(&mut self) -> Result<Vec<DetectedGrid>, DetectorError> {
        let caps = detect::capstones_from_image(&mut self.0)?;
        let locations = self.0.find_groupings(caps)?;
        let mut grids = Vec::with_capacity(locations.len());
        for location in locations {
            grids.push(location.into_detected_grid(&self.0)?);
        }
        Ok(grids)
    }
}
fn validate_dimensions(width: u32, height: u32) -> Result<(), DetectorError> {
    let max_dimension = i32::MAX as u32 + 1;
    if width == 0 || height == 0 || width > max_dimension || height > max_dimension {
        return Err(DetectorError::InvalidImageDimensions { width, height });
    }
    Ok(())
}

pub struct DetectedGrid {
    size: usize,
    bits: Vec<bool>,
    pub bounds: [rqrr::Point; 4],
}
impl DetectedGrid {
    fn new(size: usize, bits: Vec<bool>, bounds: [identify::Point; 4]) -> Self {
        Self {
            size,
            bits,
            bounds: bounds.map(|p| rqrr::Point { x: p.x, y: p.y }),
        }
    }
}
impl rqrr::BitGrid for DetectedGrid {
    fn size(&self) -> usize {
        self.size
    }
    fn bit(&self, y: usize, x: usize) -> bool {
        y.checked_mul(self.size)
            .and_then(|i| i.checked_add(x))
            .and_then(|i| self.bits.get(i))
            .is_some_and(|bit| *bit)
    }
}

#[cfg(test)]
mod tests;
