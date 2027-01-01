//! Preview wrapping image thumbnails.

use gpui::IntoElement;
use liora_components::{Image, Preview, Space};

pub fn preview_image_trigger(bytes: &'static [u8]) -> impl IntoElement {
    Space::new().wrap().gap_md().child(
        Preview::embedded(bytes).child(Image::embedded(bytes).thumbnail().cover().preview(false)),
    )
}
