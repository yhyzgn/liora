//! Remote HTTPS images share a pooled keep-alive client plus L1 in-memory and
//! L2 persistent disk caches. Built-in loading feedback can be toggled with
//! `loading(bool)` and customized via `loading_style(ImageLoadingStyle)`.

use gpui::IntoElement;
use liora_components::{Image, ImageLoadingStyle, Space};

pub fn basic_images(local: &'static [u8]) -> impl IntoElement {
    let remote_urls = [
        "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg",
        "https://fuss10.elemecdn.com/a/3f/3302e58f9a181d2509f3dc0fa68b0jpeg.jpeg",
        "https://fuss10.elemecdn.com/1/34/19aa98b1fcb2781c4fba33d850549jpeg.jpeg",
    ];

    Space::new()
        .wrap()
        .gap_md()
        .child(
            Image::new(remote_urls[0])
                .thumbnail()
                .cover()
                .loading(true)
                .loading_style(ImageLoadingStyle::Spinner)
                .preview(true),
        )
        .child(
            Image::new(remote_urls[1])
                .thumbnail()
                .cover()
                .loading_style(ImageLoadingStyle::Skeleton)
                .preview(true),
        )
        .child(
            Image::new(remote_urls[2])
                .thumbnail()
                .cover()
                .loading_style(ImageLoadingStyle::Pulse)
                .preview(true),
        )
        .child(Image::embedded(local).thumbnail().contain())
}
