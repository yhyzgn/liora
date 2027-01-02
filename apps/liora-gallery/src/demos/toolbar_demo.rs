use gpui::{App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window};
use liora_components::{Space, Tag, Text, Title, Toolbar, ToolbarButton};
use liora_icons_lucide::IconName;

pub fn render(cx: &mut App) -> Entity<ToolbarDemo> {
    cx.new(ToolbarDemo::new)
}

pub struct ToolbarDemo {
    bold: bool,
    italic: bool,
    split: bool,
    last_action: SharedString,
}

impl ToolbarDemo {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            bold: true,
            italic: false,
            split: false,
            last_action: "点击任意工具栏按钮体验分组、切换态与 Liquid Glass 悬浮条".into(),
        }
    }
}

impl Render for ToolbarDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let b_owner = cx.weak_entity();
        let i_owner = cx.weak_entity();
        let s_owner = cx.weak_entity();
        let save_owner = cx.weak_entity();

        Space::new()
            .vertical()
            .gap_xl()
            .child(Title::new("Toolbar 桌面工具栏").h3())
            .child(Text::new(self.last_action.clone()).sm())
            .child(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(
                        Text::new("标准卡片工具栏（含分组分隔符、弹性占位与自定义状态标签）").sm(),
                    )
                    .child(
                        Toolbar::new()
                            .id("gallery-toolbar-card")
                            .button(
                                ToolbarButton::new("tb-bold")
                                    .icon(IconName::Bold)
                                    .active(self.bold)
                                    .on_click(move |_, cx| {
                                        if let Some(d) = b_owner.upgrade() {
                                            d.update(cx, |this, cx| {
                                                this.bold = !this.bold;
                                                this.last_action = format!(
                                                    "Bold = {}",
                                                    if this.bold { "ON" } else { "OFF" }
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .button(
                                ToolbarButton::new("tb-italic")
                                    .icon(IconName::Italic)
                                    .active(self.italic)
                                    .on_click(move |_, cx| {
                                        if let Some(d) = i_owner.upgrade() {
                                            d.update(cx, |this, cx| {
                                                this.italic = !this.italic;
                                                this.last_action = format!(
                                                    "Italic = {}",
                                                    if this.italic { "ON" } else { "OFF" }
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .separator()
                            .button(
                                ToolbarButton::new("tb-split")
                                    .icon(IconName::Columns2)
                                    .label("Split")
                                    .active(self.split)
                                    .on_click(move |_, cx| {
                                        if let Some(d) = s_owner.upgrade() {
                                            d.update(cx, |this, cx| {
                                                this.split = !this.split;
                                                this.last_action = format!(
                                                    "视图模式：{}",
                                                    if this.split { "双栏" } else { "单栏" }
                                                )
                                                .into();
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .spacer()
                            .custom(Tag::new("UTF-8").small())
                            .separator()
                            .button(
                                ToolbarButton::new("tb-save")
                                    .icon(IconName::Save)
                                    .label("保存")
                                    .on_click(move |_, cx| {
                                        if let Some(d) = save_owner.upgrade() {
                                            d.update(cx, |this, cx| {
                                                this.last_action = "已触发保存操作".into();
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
            )
            .child(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Text::new("紧凑型 Liquid Glass 悬浮工具栏").sm())
                    .child(
                        Toolbar::new()
                            .id("gallery-toolbar-glass")
                            .compact()
                            .glass(true)
                            .button(ToolbarButton::new("tg-zoom-out").icon(IconName::ZoomOut))
                            .button(ToolbarButton::new("tg-zoom-in").icon(IconName::ZoomIn))
                            .separator()
                            .button(ToolbarButton::new("tg-rotate-l").icon(IconName::RotateCcw))
                            .button(ToolbarButton::new("tg-rotate-r").icon(IconName::RotateCw))
                            .spacer()
                            .button(
                                ToolbarButton::new("tg-lock")
                                    .icon(IconName::Lock)
                                    .label("只读")
                                    .disabled(true),
                            ),
                    ),
            )
    }
}
