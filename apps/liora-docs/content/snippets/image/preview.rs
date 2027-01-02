//! Enable native preview overlay for clickable remote and embedded images.

use gpui::IntoElement;
use liora_components::{Image, Space};

pub fn preview_image(local: &'static [u8]) -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_md()
        .child(
            Image::new("https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg")
                .thumbnail()
                .cover()
                .preview(true),
        )
        .child(
            Image::new("https://fuss10.elemecdn.com/a/3f/3302e58f9a181d2509f3dc0fa68b0jpeg.jpeg")
                .thumbnail()
                .cover()
                .preview(true),
        )
        .child(Image::embedded(local).thumbnail().cover().preview(true))
}
