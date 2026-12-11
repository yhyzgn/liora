use std::error::Error;

use image::{GrayImage, Luma};
use qrcode::{EcLevel, QrCode, Version};

use super::{DetectorError, PreparedImage, validate_dimensions};

#[test]
fn rejects_empty_image_dimensions() {
    for (width, height) in [(0, 0), (0, 32), (32, 0)] {
        assert!(matches!(
            PreparedImage::prepare(GrayImage::new(width, height)),
            Err(DetectorError::InvalidImageDimensions { .. })
        ));
    }
}

#[test]
fn rejects_dimensions_outside_coordinate_representation() {
    assert!(validate_dimensions(i32::MAX as u32 + 1, 1).is_ok());
    assert!(validate_dimensions(1, i32::MAX as u32 + 1).is_ok());
    assert!(validate_dimensions(i32::MAX as u32 + 2, 1).is_err());
    assert!(validate_dimensions(1, i32::MAX as u32 + 2).is_err());
    assert!(validate_dimensions(5000, 3000).is_ok());
}

#[test]
fn detector_handles_large_vertical_component_geometry_without_overflow() -> Result<(), DetectorError>
{
    let mut image = GrayImage::from_pixel(16, 50_000, Luma([255]));
    for y in 0..50_000 {
        image.put_pixel(1, y, Luma([0]));
        image.put_pixel(7, y, Luma([0]));
    }
    for y in 0..10_000 {
        for x in 3..=5 {
            image.put_pixel(x, y, Luma([0]));
        }
    }
    for x in 1..=7 {
        image.put_pixel(x, 49_999, Luma([0]));
    }

    let mut prepared = PreparedImage::prepare(image)?;
    let _grids = prepared.detect_grids()?;
    Ok(())
}

#[test]
fn decodes_a_symbol_in_a_5000_by_3000_image() -> Result<(), Box<dyn Error>> {
    let payload = "large-image-regression";
    let code = QrCode::with_version(payload.as_bytes(), Version::Normal(2), EcLevel::M)?;
    let tile = code.render::<Luma<u8>>().module_dimensions(10, 10).build();
    let mut canvas = GrayImage::from_pixel(5000, 3000, Luma([255]));
    for (x, y, pixel) in tile.enumerate_pixels() {
        canvas.put_pixel(4400 + x, 2400 + y, *pixel);
    }
    let mut prepared = PreparedImage::prepare(canvas)?;
    let grids = prepared.detect_grids()?;
    assert_eq!(grids.len(), 1);
    let actual: Result<Vec<_>, _> = grids
        .into_iter()
        .map(|grid| rqrr::Grid::new(grid).decode())
        .collect();
    let actual = actual?;
    assert_eq!(actual[0].1, payload);
    Ok(())
}
