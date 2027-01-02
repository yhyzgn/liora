//! Treemap proportional-area visualization example.

use gpui::{IntoElement, px, rgb};
use liora_components::{Treemap, TreemapItem};

pub fn treemap_basic() -> impl IntoElement {
    Treemap::new([
        TreemapItem::new("target", "target/", 46.2)
            .subtitle("46.2 GB")
            .color(rgb(0x38bdf8).into()),
        TreemapItem::new("models", "models/", 28.5)
            .subtitle("28.5 GB")
            .color(rgb(0x818cf8).into()),
        TreemapItem::new("docker", "docker/", 19.4)
            .subtitle("19.4 GB")
            .color(rgb(0x34d399).into()),
        TreemapItem::new("logs", "logs/", 6.4)
            .subtitle("6.4 GB")
            .color(rgb(0xf59e0b).into()),
    ])
    .id("docs-treemap-basic")
    .width(px(480.0))
    .height(px(200.0))
}
