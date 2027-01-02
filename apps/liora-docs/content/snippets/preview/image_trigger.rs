//! The outer preview handles wheel zoom around the pointer and floating HUD controls.
//! Disable the nested thumbnail preview to keep a single overlay owner.

use gpui::IntoElement;
use liora_components::{Image, Preview, Space};

pub fn preview_image_trigger(bytes: &'static [u8]) -> impl IntoElement {
    let snow = "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg";
    let coast = "https://fuss10.elemecdn.com/0/6f/e35ff375812e6b0020b6b4e8f9583jpeg.jpeg";

    Space::new()
        .wrap()
        .gap_md()
        .child(Preview::new(snow).child(Image::new(snow).thumbnail().cover().preview(false)))
        .child(Preview::new(coast).child(Image::new(coast).thumbnail().cover().preview(false)))
        .child(
            Preview::embedded(bytes)
                .child(Image::embedded(bytes).thumbnail().cover().preview(false)),
        )
}
