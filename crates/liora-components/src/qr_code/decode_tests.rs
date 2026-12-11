use super::{QrCode, QrCodeError, QrCodeResult};
use image::{DynamicImage, GrayImage, Luma, imageops};
use qrcode::{EcLevel, QrCode as QrEncoder, Version};

type Placement = (u32, u32, i16, u32, u32);

fn assert_layout(name: &str, placements: &[Placement]) -> QrCodeResult<()> {
    let mut image = GrayImage::from_pixel(1024, 1024, Luma([255]));
    let mut expected = Vec::new();
    for (index, &(left, top, version, scale, turns)) in placements.iter().enumerate() {
        let payload = format!("layout-{name}-{index:02}");
        let code =
            QrEncoder::with_version(payload.as_bytes(), Version::Normal(version), EcLevel::M)
                .map_err(|error| QrCodeError::Encode(error.to_string()))?;
        let tile = code
            .render::<Luma<u8>>()
            .module_dimensions(scale, scale)
            .build();
        let tile = match turns {
            1 => imageops::rotate90(&tile),
            2 => imageops::rotate180(&tile),
            3 => imageops::rotate270(&tile),
            _ => tile,
        };
        assert!(left + tile.width() <= image.width());
        assert!(top + tile.height() <= image.height());
        imageops::replace(&mut image, &tile, i64::from(left), i64::from(top));
        expected.push(payload);
    }
    let decoded = QrCode::decode_image(DynamicImage::ImageLuma8(image))?;
    assert_eq!(decoded.len(), placements.len());
    let mut actual = Vec::new();
    for item in decoded {
        let index = expected
            .iter()
            .position(|value| value == item.content.as_ref())
            .ok_or_else(|| QrCodeError::Decode(format!("unexpected payload: {}", item.content)))?;
        assert_eq!(item.version, i32::from(placements[index].2));
        assert_eq!(item.ecc_level, 0);
        actual.push(item.content.to_string());
    }
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn qr_decode_returns_sixteen_distinct_tiled_payloads() -> QrCodeResult<()> {
    let placements: Vec<_> = (0..16)
        .map(|index| ((index % 4) * 256 + 12, (index / 4) * 256 + 12, 2, 7, 0))
        .collect();
    assert_layout("sixteen", &placements)
}

#[test]
fn qr_decode_preserves_all_four_rotations() -> QrCodeResult<()> {
    assert_layout(
        "rotated",
        &[
            (24, 24, 2, 7, 0),
            (550, 24, 2, 7, 1),
            (24, 550, 2, 7, 2),
            (550, 550, 2, 7, 3),
        ],
    )
}

#[test]
fn qr_decode_preserves_mixed_versions_and_sizes() -> QrCodeResult<()> {
    assert_layout(
        "mixed",
        &[
            (20, 20, 2, 5, 0),
            (450, 20, 5, 10, 1),
            (20, 620, 3, 8, 2),
            (650, 650, 2, 5, 3),
        ],
    )
}

#[test]
fn qr_decode_propagates_damaged_symbol_error() -> QrCodeResult<()> {
    let mut image = GrayImage::from_pixel(1024, 1024, Luma([255]));
    for (left, payload, damaged) in [(100, "valid-symbol", false), (600, "damaged-symbol", true)] {
        let code = QrEncoder::with_version(payload.as_bytes(), Version::Normal(5), EcLevel::M)
            .map_err(|error| QrCodeError::Encode(error.to_string()))?;
        let mut tile = code.render::<Luma<u8>>().module_dimensions(8, 8).build();
        if damaged {
            let erased = GrayImage::from_pixel(160, 160, Luma([255]));
            imageops::replace(&mut tile, &erased, 104, 104);
        }
        imageops::replace(&mut image, &tile, left, 100);
    }
    let mut prepared = super::detector::PreparedImage::prepare(image.clone())
        .map_err(|error| QrCodeError::Decode(error.to_string()))?;
    let grids = prepared
        .detect_grids()
        .map_err(|error| QrCodeError::Decode(error.to_string()))?;
    assert_eq!(grids.len(), 2);
    let results: Vec<_> = grids
        .into_iter()
        .map(|grid| rqrr::Grid::new(grid).decode())
        .collect();
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert_eq!(results.iter().filter(|result| result.is_err()).count(), 1);
    assert!(matches!(
        QrCode::decode_image(DynamicImage::ImageLuma8(image)),
        Err(QrCodeError::Decode(_)),
    ));
    Ok(())
}

#[test]
fn qr_decode_preserves_ecc_levels_in_mirrored_symbols() -> QrCodeResult<()> {
    for (level, expected) in [
        (EcLevel::M, 0),
        (EcLevel::L, 1),
        (EcLevel::H, 2),
        (EcLevel::Q, 3),
    ] {
        let payload = format!("mirrored-ecc-{expected}");
        let code = QrEncoder::with_version(payload.as_bytes(), Version::Normal(3), level)
            .map_err(|error| QrCodeError::Encode(error.to_string()))?;
        let image = code.render::<Luma<u8>>().module_dimensions(8, 8).build();
        let decoded =
            QrCode::decode_image(DynamicImage::ImageLuma8(imageops::flip_horizontal(&image)))?;
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].content.as_ref(), payload);
        assert_eq!(decoded[0].ecc_level, expected);
        assert_eq!(decoded[0].version, 3);
    }
    Ok(())
}

#[test]
fn qr_decode_preserves_large_image_support() -> QrCodeResult<()> {
    let payload = "large-image-public-api";
    let code = QrEncoder::with_version(payload.as_bytes(), Version::Normal(2), EcLevel::M)
        .map_err(|error| QrCodeError::Encode(error.to_string()))?;
    let tile = code.render::<Luma<u8>>().module_dimensions(8, 8).build();
    let mut image = GrayImage::from_pixel(5000, 3000, Luma([255]));
    imageops::replace(&mut image, &tile, 4100, 2200);
    let decoded = QrCode::decode_image(DynamicImage::ImageLuma8(image))?;
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].content.as_ref(), payload);
    assert_eq!(decoded[0].version, 2);
    assert_eq!(decoded[0].ecc_level, 0);
    Ok(())
}

#[test]
fn qr_decode_returns_not_found_for_empty_dimensions() {
    for (width, height) in [(0, 0), (0, 32), (32, 0)] {
        assert_eq!(
            QrCode::decode_image(DynamicImage::ImageLuma8(GrayImage::new(width, height))),
            Err(QrCodeError::NotFound),
        );
    }
}
