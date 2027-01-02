//! Emoji Picker module.
//!
//! This public module implements a native GPUI emoji picker with category tabs,
//! instant keyword search, hover preview footer, and click selection callbacks.
//!
//! ## Usage model
//!
//! Store `EmojiPicker` as a `gpui::Entity<EmojiPicker>` inside a popover,
//! composer toolbar, or settings view and register [`EmojiPicker::on_select`]
//! to receive the chosen emoji string and metadata.
//!
//! ## Design contract
//!
//! Surfaces, category pills, hover highlights, and borders derive from
//! `liora-theme` tokens (including `Theme::glass_surface`) so light and dark
//! modes stay crisp and legible without hardcoded light fills.

use crate::Input;
use gpui::{
    App, AppContext, Context, Entity, IntoElement, MouseButton, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use liora_core::{Config, unique_id};
use liora_theme::GlassSurfaceKind;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Semantic category tabs displayed across the top of [`EmojiPicker`].
///
/// Users can filter the emoji grid by category or search across all categories.
pub enum EmojiCategory {
    /// Expressive faces and emotions.
    Smileys,
    /// Hand gestures and people reactions.
    Gestures,
    /// Everyday work, dev, and desk objects.
    Objects,
    /// Status indicators, hearts, and common UI symbols.
    Symbols,
    /// Weather, plants, and nature icons.
    Nature,
}

impl EmojiCategory {
    const ALL: [Self; 5] = [
        Self::Smileys,
        Self::Gestures,
        Self::Objects,
        Self::Symbols,
        Self::Nature,
    ];

    /// Returns the representative icon glyph shown on the category tab button.
    ///
    /// Keeps category switching compact and language-neutral.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Smileys => "😀",
            Self::Gestures => "👍",
            Self::Objects => "💻",
            Self::Symbols => "✨",
            Self::Nature => "🌿",
        }
    }

    /// Returns the readable display title for this category.
    ///
    /// Shown in accessibility labels and section headers.
    pub fn label(self) -> &'static str {
        match self {
            Self::Smileys => "表情",
            Self::Gestures => "手势",
            Self::Objects => "物品",
            Self::Symbols => "符号",
            Self::Nature => "自然",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Single emoji entry stored inside the built-in [`EmojiPicker`] catalog.
///
/// Carries the rendered glyph, searchable English/Chinese keywords, and category.
pub struct EmojiItem {
    /// Unicode emoji glyph string.
    pub glyph: &'static str,
    /// Human-readable short name shown in the hover preview footer.
    pub name: &'static str,
    /// Space-separated search keywords for instant filtering.
    pub keywords: &'static str,
    /// Category to which this emoji belongs.
    pub category: EmojiCategory,
}

const BUILTIN_EMOJIS: &[EmojiItem] = &[
    // Smileys
    EmojiItem {
        glyph: "😀",
        name: "grinning",
        keywords: "smile happy laugh 开心 笑",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😄",
        name: "smile",
        keywords: "happy joy grin 大笑 微笑",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😂",
        name: "joy",
        keywords: "laugh tears lol 笑哭",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "🥹",
        name: "holding back tears",
        keywords: "touched proud 感动",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😊",
        name: "blush",
        keywords: "warm friendly 害羞 微笑",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😉",
        name: "wink",
        keywords: "flirt playful 眨眼",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😍",
        name: "heart eyes",
        keywords: "love adore 喜欢 花痴",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "🤩",
        name: "star struck",
        keywords: "wow excited 惊艳 星星眼",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "🤔",
        name: "thinking",
        keywords: "hmm ponder 思考",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😎",
        name: "sunglasses",
        keywords: "cool awesome 酷",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "🥳",
        name: "partying",
        keywords: "celebrate party 庆祝 派对",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😴",
        name: "sleeping",
        keywords: "tired zzz 睡觉",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "🤯",
        name: "mind blown",
        keywords: "shock amazed 震撼",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😭",
        name: "crying",
        keywords: "sad sob 哭",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "😅",
        name: "sweat smile",
        keywords: "awkward relief 汗 尴尬",
        category: EmojiCategory::Smileys,
    },
    EmojiItem {
        glyph: "🫡",
        name: "salute",
        keywords: "respect roger 敬礼 收到",
        category: EmojiCategory::Smileys,
    },
    // Gestures
    EmojiItem {
        glyph: "👍",
        name: "thumbs up",
        keywords: "ok good approve 赞 同意",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "👎",
        name: "thumbs down",
        keywords: "no dislike 踩",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "👏",
        name: "clap",
        keywords: "applause bravo 鼓掌",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "🙌",
        name: "raising hands",
        keywords: "hooray celebrate 欢呼",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "🙏",
        name: "folded hands",
        keywords: "thanks please 感谢 拜托",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "🤝",
        name: "handshake",
        keywords: "deal agree 合作 握手",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "👌",
        name: "ok hand",
        keywords: "perfect fine 好的",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "✌️",
        name: "victory",
        keywords: "peace win 耶",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "💪",
        name: "flexed biceps",
        keywords: "strong power 加油",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "👀",
        name: "eyes",
        keywords: "look review watch 围观 查看",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "👋",
        name: "waving hand",
        keywords: "hello hi bye 你好 再见",
        category: EmojiCategory::Gestures,
    },
    EmojiItem {
        glyph: "🫶",
        name: "heart hands",
        keywords: "love support 比心",
        category: EmojiCategory::Gestures,
    },
    // Objects
    EmojiItem {
        glyph: "💻",
        name: "laptop",
        keywords: "code dev computer 电脑 开发",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🚀",
        name: "rocket",
        keywords: "launch ship fast 发布 火箭",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "📦",
        name: "package",
        keywords: "box release crate 包 发布",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🔧",
        name: "wrench",
        keywords: "fix tool config 修复 工具",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🐛",
        name: "bug",
        keywords: "defect issue debug 缺陷",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "📝",
        name: "memo",
        keywords: "note doc write 文档 笔记",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "📁",
        name: "folder",
        keywords: "directory files 文件夹",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🔍",
        name: "magnifying glass",
        keywords: "search find 搜索",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🔒",
        name: "locked",
        keywords: "security private 安全 锁",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🔔",
        name: "bell",
        keywords: "alert notify 通知 提醒",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "📊",
        name: "bar chart",
        keywords: "metrics stats data 图表 统计",
        category: EmojiCategory::Objects,
    },
    EmojiItem {
        glyph: "🎯",
        name: "direct hit",
        keywords: "target goal 目标",
        category: EmojiCategory::Objects,
    },
    // Symbols
    EmojiItem {
        glyph: "✨",
        name: "sparkles",
        keywords: "magic new shine 闪光 新功能",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "🔥",
        name: "fire",
        keywords: "hot lit trending 火 热门",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "⚡",
        name: "high voltage",
        keywords: "fast perf speed 性能 闪电",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "❤️",
        name: "red heart",
        keywords: "love like 爱心",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "✅",
        name: "check mark",
        keywords: "done pass ok 完成 通过",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "❌",
        name: "cross mark",
        keywords: "fail error close 错误 关闭",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "⚠️",
        name: "warning",
        keywords: "caution alert 警告",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "💡",
        name: "light bulb",
        keywords: "idea tip 灵感 提示",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "🎉",
        name: "party popper",
        keywords: "tada congrats 礼花 恭喜",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "⭐",
        name: "star",
        keywords: "favorite rating 收藏 星星",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "💬",
        name: "speech balloon",
        keywords: "chat comment 评论 对话",
        category: EmojiCategory::Symbols,
    },
    EmojiItem {
        glyph: "🏷️",
        name: "label",
        keywords: "tag badge 标签",
        category: EmojiCategory::Symbols,
    },
    // Nature
    EmojiItem {
        glyph: "🌿",
        name: "herb",
        keywords: "leaf green nature 绿叶",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "🌸",
        name: "cherry blossom",
        keywords: "flower spring 樱花",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "☀️",
        name: "sun",
        keywords: "light bright day 太阳 浅色",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "🌙",
        name: "crescent moon",
        keywords: "dark night 月亮 深色",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "🌈",
        name: "rainbow",
        keywords: "color spectrum 彩虹",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "🌊",
        name: "water wave",
        keywords: "ocean flow 海浪",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "☕",
        name: "hot beverage",
        keywords: "coffee tea break 咖啡",
        category: EmojiCategory::Nature,
    },
    EmojiItem {
        glyph: "🍀",
        name: "four leaf clover",
        keywords: "luck green 幸运草",
        category: EmojiCategory::Nature,
    },
];

/// Stateful native GPUI emoji picker with category tabs, instant keyword
/// search, hover preview footer, and Liquid Glass panel styling.
pub struct EmojiPicker {
    id: SharedString,
    category: EmojiCategory,
    query: String,
    hovered: Option<EmojiItem>,
    selected: Option<SharedString>,
    search_input: Entity<Input>,
    _search_subscription: Subscription,
    on_select: Option<Rc<dyn Fn(&EmojiItem, &mut Window, &mut App) + 'static>>,
}

impl EmojiPicker {
    /// Creates an `EmojiPicker` initialized on [`EmojiCategory::Smileys`] with
    /// an integrated live-filtering search input.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let picker = cx.weak_entity();
        let search_input = cx.new(|cx| {
            Input::new("", cx)
                .placeholder("搜索表情 (如 rocket / 赞 / 开心)…")
                .on_change(move |value, cx| {
                    if let Some(picker) = picker.upgrade() {
                        picker.update(cx, |this, cx| {
                            this.query = value.to_string();
                            cx.notify();
                        });
                    }
                })
        });
        let _search_subscription = cx.observe(&search_input, |_, _, cx| cx.notify());
        Self {
            id: unique_id("emoji-picker"),
            category: EmojiCategory::Smileys,
            query: String::new(),
            hovered: None,
            selected: None,
            search_input,
            _search_subscription,
            on_select: None,
        }
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Supply unique IDs when mounting multiple pickers in one view.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the initially active category tab.
    ///
    /// Defaults to [`EmojiCategory::Smileys`].
    pub fn category(mut self, category: EmojiCategory) -> Self {
        self.category = category;
        self
    }

    /// Registers a callback invoked whenever the user clicks an emoji tile.
    ///
    /// The entity borrow is released before invoking `callback`.
    pub fn on_select(
        mut self,
        callback: impl Fn(&EmojiItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    /// Returns the most recently selected emoji glyph, if any.
    ///
    /// Updated automatically on tile activation.
    pub fn selected(&self) -> Option<&SharedString> {
        self.selected.as_ref()
    }

    /// Filters the built-in catalog by the current search query (across all
    /// categories) or by the active [`EmojiCategory`] when the query is empty.
    pub fn visible_items(&self) -> Vec<EmojiItem> {
        let q = self.query.trim().to_ascii_lowercase();
        if q.is_empty() {
            BUILTIN_EMOJIS
                .iter()
                .copied()
                .filter(|item| item.category == self.category)
                .collect()
        } else {
            BUILTIN_EMOJIS
                .iter()
                .copied()
                .filter(|item| {
                    item.name.to_ascii_lowercase().contains(&q)
                        || item.keywords.to_ascii_lowercase().contains(&q)
                        || item.glyph == q
                })
                .collect()
        }
    }

    /// Programmatically updates the search query and refreshes the grid.
    ///
    /// Useful for host integrations and automated filtering tests.
    pub fn set_query(&mut self, query: impl Into<String>, cx: &mut Context<Self>) {
        self.query = query.into();
        cx.notify();
    }

    fn select_item(
        owner: &gpui::WeakEntity<Self>,
        item: EmojiItem,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(entity) = owner.upgrade() else {
            return;
        };
        let cb = entity.update(cx, |this, cx| {
            this.selected = Some(item.glyph.into());
            cx.notify();
            this.on_select.clone()
        });
        if let Some(cb) = cb {
            cb(&item, window, cx);
        }
    }
}

#[cfg(target_os = "macos")]
const PRIMARY_EMOJI_FONT: &str = "Apple Color Emoji";
#[cfg(target_os = "windows")]
const PRIMARY_EMOJI_FONT: &str = "Segoe UI Emoji";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const PRIMARY_EMOJI_FONT: &str = "Noto Color Emoji";

fn emoji_glyph_el(glyph: &'static str, size_px: f32, color: gpui::Hsla) -> gpui::Div {
    // Select the native OS color emoji font directly so bundled UI fonts
    // (such as MiSans on Linux) never swallow emoji glyphs.
    div()
        .text_size(px(size_px))
        .line_height(px(size_px + 4.0))
        .text_color(color)
        .font_family(PRIMARY_EMOJI_FONT)
        .child(glyph)
}

impl Render for EmojiPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let glass = theme.glass_surface(GlassSurfaceKind::Popover);
        let items = self.visible_items();
        let active_category = self.category;
        let searching = !self.query.trim().is_empty();
        let owner = cx.weak_entity();

        let mut tabs = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_1()
            .pb_1()
            .border_b_1()
            .border_color(theme.neutral.divider);

        for cat in EmojiCategory::ALL {
            let is_active = !searching && cat == active_category;
            let cat_owner = owner.clone();
            tabs = tabs.child(
                div()
                    .id(SharedString::from(format!("{}-cat-{}", self.id, cat.label())))
                    .flex_1()
                    .h(px(30.0))
                    .rounded(px(theme.radius.md))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(is_active, |s| {
                        s.bg(theme.primary.base.opacity(0.16))
                            .border_1()
                            .border_color(theme.primary.base.opacity(0.45))
                    })
                    .when(!is_active, |s| s.hover(|h| h.bg(theme.neutral.hover)))
                    .on_click(move |event, _window, cx| {
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            if let Some(entity) = cat_owner.upgrade() {
                                entity.update(cx, |this, cx| {
                                    this.category = cat;
                                    this.query.clear();
                                    cx.notify();
                                });
                            }
                        }
                    })
                    .child(emoji_glyph_el(cat.icon(), 16.0, theme.neutral.text_1)),
            );
        }

        let grid = if items.is_empty() {
            div()
                .h(px(156.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(theme.font_size.sm))
                .text_color(theme.neutral.text_3)
                .child("未找到匹配的表情")
        } else {
            // Use explicit flex-wrap rows so 8 tiles always lay out cleanly with
            // non-zero height inside flex-col containers.
            let mut g = div().w_full().flex().flex_row().flex_wrap().gap_1().py_1();
            for item in items {
                let select_owner = owner.clone();
                let hover_owner = owner.clone();
                let is_selected = self.selected.as_deref() == Some(item.glyph);
                g = g.child(
                    div()
                        .id(SharedString::from(format!("{}-{}", self.id, item.name)))
                        .w(px(33.0))
                        .h(px(33.0))
                        .rounded(px(theme.radius.md))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .when(is_selected, |s| {
                            s.bg(theme.primary.base.opacity(0.18))
                                .border_1()
                                .border_color(theme.primary.base.opacity(0.5))
                        })
                        .hover(|s| s.bg(theme.neutral.hover))
                        .on_hover(move |hovered, _window, cx| {
                            if let Some(entity) = hover_owner.upgrade() {
                                entity.update(cx, |this, cx| {
                                    if *hovered {
                                        this.hovered = Some(item);
                                    } else if this.hovered == Some(item) {
                                        this.hovered = None;
                                    }
                                    cx.notify();
                                });
                            }
                        })
                        .on_click(move |event, window, cx| {
                            if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                            {
                                Self::select_item(&select_owner, item, window, cx);
                            }
                        })
                        .child(emoji_glyph_el(item.glyph, 19.0, theme.neutral.text_1)),
                );
            }
            g
        };

        let preview = self
            .hovered
            .map(|item| (item.glyph, item.name))
            .or_else(|| {
                self.selected
                    .as_deref()
                    .and_then(|g| BUILTIN_EMOJIS.iter().find(|i| i.glyph == g))
                    .map(|i| (i.glyph, i.name))
            });

        let footer = div()
            .pt_1p5()
            .border_t_1()
            .border_color(theme.neutral.divider)
            .h(px(28.0))
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .when_some(preview, |s, (glyph, name)| {
                s.child(emoji_glyph_el(glyph, 16.0, theme.neutral.text_1))
                    .child(
                        div()
                            .text_size(px(theme.font_size.xs))
                            .text_color(theme.neutral.text_2)
                            .child(format!(":{name}:")),
                    )
            })
            .when(preview.is_none(), |s| {
                s.child(
                    div()
                        .text_size(px(theme.font_size.xs))
                        .text_color(theme.neutral.text_3)
                        .child(format!("{} · 点击选择表情", active_category.label())),
                )
            });

        div()
            .id(self.id.clone())
            .w(px(320.0))
            .p_3()
            .rounded(px(glass.radius))
            .border_1()
            .border_color(glass.border)
            .bg(glass.background)
            .shadow(glass.shadows)
            .flex()
            .flex_col()
            .gap_2()
            .child(self.search_input.clone())
            .child(tabs)
            .child(grid)
            .child(footer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, VisualTestContext};

    #[test]
    fn emoji_picker_filters_by_category_and_bilingual_keywords() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let picker = app.new(EmojiPicker::new);

        picker.read_with(&app, |p, _| {
            let items = p.visible_items();
            assert!(!items.is_empty());
            assert!(items.iter().all(|i| i.category == EmojiCategory::Smileys));
        });

        picker.update(&mut app, |p, cx| p.set_query("rocket", cx));
        picker.read_with(&app, |p, _| {
            let items = p.visible_items();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].glyph, "🚀");
        });

        picker.update(&mut app, |p, cx| p.set_query("咖啡", cx));
        picker.read_with(&app, |p, _| {
            let items = p.visible_items();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].glyph, "☕");
        });
    }

    #[test]
    fn emoji_picker_renders_cleanly_in_light_and_dark_themes() {
        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| {
                liora_core::init_liora(cx, theme.clone());
                crate::init_liora(cx);
            });
            let handle = app.add_window(|_, cx| EmojiPicker::new(cx));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                assert!(!window.painted_quads().is_empty());
            });
            app.quit();
        }
    }
}
