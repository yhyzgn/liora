use gpui::{App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window, px, rgb};
use liora_components::{Space, Text, Title, Treemap, TreemapItem};

pub fn render(cx: &mut App) -> Entity<TreemapDemo> {
    cx.new(TreemapDemo::new)
}

pub struct TreemapDemo {
    selected: SharedString,
}

impl TreemapDemo {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            selected: "点击任意区块查看详情".into(),
        }
    }
}

impl Render for TreemapDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.weak_entity();
        let items = vec![
            TreemapItem::new("target", "target/", 46.2)
                .subtitle("46.2 GB")
                .color(rgb(0x38bdf8).into()),
            TreemapItem::new("models", "models/", 28.5)
                .subtitle("28.5 GB")
                .color(rgb(0x818cf8).into()),
            TreemapItem::new("docker", "docker/", 19.4)
                .subtitle("19.4 GB")
                .color(rgb(0x34d399).into()),
            TreemapItem::new("media", "media/", 12.8)
                .subtitle("12.8 GB")
                .color(rgb(0xf59e0b).into()),
            TreemapItem::new("logs", "logs/", 6.4)
                .subtitle("6.4 GB")
                .color(rgb(0xf43f5e).into()),
            TreemapItem::new("cache", "cache/", 4.1)
                .subtitle("4.1 GB")
                .color(rgb(0x06b6d4).into()),
        ];

        Space::new()
            .vertical()
            .gap_lg()
            .child(Title::new("Disk & Memory Squarified Treemap").h3())
            .child(Text::new(self.selected.clone()).sm())
            .child(
                Treemap::new(items)
                    .id("gallery-treemap-disk")
                    .width(px(620.0))
                    .height(px(260.0))
                    .on_select(move |index, id, _window, cx| {
                        let id = id.clone();
                        if let Some(demo) = demo.upgrade() {
                            demo.update(cx, |this, cx| {
                                this.selected = format!("已选中区块 #{index}: {id}").into();
                                cx.notify();
                            });
                        }
                    }),
            )
    }
}
