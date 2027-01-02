//! Emoji and Sticker Picker module.
//!
//! This public module implements a native GPUI emoji and sticker picker with
//! full-color embedded RGBA artwork (zero reliance on OS color-emoji fonts),
//! category tabs, instant bilingual keyword search, a die-cut sticker pack tab,
//! hover preview footer, and click selection callbacks.
//!
//! ## Usage model
//!
//! Store `EmojiPicker` as a `gpui::Entity<EmojiPicker>` inside a popover,
//! composer toolbar, or settings view and register [`EmojiPicker::on_select`]
//! and/or [`EmojiPicker::on_select_sticker`] to receive the chosen asset.
//!
//! ## Design contract
//!
//! Every emoji and sticker tile renders full-color RGBA PNG artwork through
//! [`Image`] (using Liora's in-memory `EmbeddedCache` for instant 0 ms display
//! and the shared pooled HTTP/L1/L2 cache for optional remote sticker packs).
//! Surfaces, pills, hover highlights, and borders derive from `liora-theme`
//! tokens (including `Theme::glass_surface`) so light and dark modes stay crisp.

use crate::{Image, ImageFit, Input};
use gpui::{
    App, AppContext, Context, Entity, IntoElement, MouseButton, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use liora_core::{Config, unique_id};
use liora_theme::GlassSurfaceKind;
use std::rc::Rc;

const EMOJI_GRINNING: &[u8] = include_bytes!("../assets/emoji/grinning.png");
const EMOJI_JOY: &[u8] = include_bytes!("../assets/emoji/joy.png");
const EMOJI_FACEPALM: &[u8] = include_bytes!("../assets/emoji/facepalm.png");
const EMOJI_BLUSH: &[u8] = include_bytes!("../assets/emoji/blush.png");
const EMOJI_WINK: &[u8] = include_bytes!("../assets/emoji/wink.png");
const EMOJI_HEART_EYES: &[u8] = include_bytes!("../assets/emoji/heart_eyes.png");
const EMOJI_STAR_STRUCK: &[u8] = include_bytes!("../assets/emoji/star_struck.png");
const EMOJI_SUNGLASSES: &[u8] = include_bytes!("../assets/emoji/sunglasses.png");
const EMOJI_THINKING: &[u8] = include_bytes!("../assets/emoji/thinking.png");
const EMOJI_SMART: &[u8] = include_bytes!("../assets/emoji/smart.png");
const EMOJI_SALUTE: &[u8] = include_bytes!("../assets/emoji/salute.png");
const EMOJI_SWEAT_SMILE: &[u8] = include_bytes!("../assets/emoji/sweat_smile.png");
const EMOJI_PARTYING: &[u8] = include_bytes!("../assets/emoji/partying.png");
const EMOJI_SLEEPING: &[u8] = include_bytes!("../assets/emoji/sleeping.png");
const EMOJI_CRYING: &[u8] = include_bytes!("../assets/emoji/crying.png");
const EMOJI_MIND_BLOWN: &[u8] = include_bytes!("../assets/emoji/mind_blown.png");

const EMOJI_THUMBS_UP: &[u8] = include_bytes!("../assets/emoji/thumbs_up.png");
const EMOJI_CLAP: &[u8] = include_bytes!("../assets/emoji/clap.png");
const EMOJI_OK_HAND: &[u8] = include_bytes!("../assets/emoji/ok_hand.png");
const EMOJI_PEACE: &[u8] = include_bytes!("../assets/emoji/peace.png");
const EMOJI_WAVE: &[u8] = include_bytes!("../assets/emoji/wave.png");
const EMOJI_HEART_HANDS: &[u8] = include_bytes!("../assets/emoji/heart_hands.png");
const EMOJI_MUSCLE: &[u8] = include_bytes!("../assets/emoji/muscle.png");
const EMOJI_EYES: &[u8] = include_bytes!("../assets/emoji/eyes.png");

const EMOJI_ROCKET: &[u8] = include_bytes!("../assets/emoji/rocket.png");
const EMOJI_LAPTOP: &[u8] = include_bytes!("../assets/emoji/laptop.png");
const EMOJI_PACKAGE: &[u8] = include_bytes!("../assets/emoji/package.png");
const EMOJI_BUG: &[u8] = include_bytes!("../assets/emoji/bug.png");
const EMOJI_MEMO: &[u8] = include_bytes!("../assets/emoji/memo.png");
const EMOJI_TARGET: &[u8] = include_bytes!("../assets/emoji/target.png");
const EMOJI_TROPHY: &[u8] = include_bytes!("../assets/emoji/trophy.png");
const EMOJI_GIFT: &[u8] = include_bytes!("../assets/emoji/gift.png");
const EMOJI_BELL: &[u8] = include_bytes!("../assets/emoji/bell.png");

const EMOJI_SPARKLES: &[u8] = include_bytes!("../assets/emoji/sparkles.png");
const EMOJI_FIRE: &[u8] = include_bytes!("../assets/emoji/fire.png");
const EMOJI_ZAP: &[u8] = include_bytes!("../assets/emoji/zap.png");
const EMOJI_HEART: &[u8] = include_bytes!("../assets/emoji/heart.png");
const EMOJI_CHECK: &[u8] = include_bytes!("../assets/emoji/check.png");
const EMOJI_PARTY: &[u8] = include_bytes!("../assets/emoji/party.png");
const EMOJI_HUNDRED: &[u8] = include_bytes!("../assets/emoji/hundred.png");
const EMOJI_ROSE: &[u8] = include_bytes!("../assets/emoji/rose.png");

const EMOJI_COFFEE: &[u8] = include_bytes!("../assets/emoji/coffee.png");
const EMOJI_SUN: &[u8] = include_bytes!("../assets/emoji/sun.png");
const EMOJI_MOON: &[u8] = include_bytes!("../assets/emoji/moon.png");
const EMOJI_BLOSSOM: &[u8] = include_bytes!("../assets/emoji/blossom.png");
const EMOJI_CLOVER: &[u8] = include_bytes!("../assets/emoji/clover.png");
const EMOJI_WATERMELON: &[u8] = include_bytes!("../assets/emoji/watermelon.png");
const EMOJI_CHEERS: &[u8] = include_bytes!("../assets/emoji/cheers.png");

const STICKER_LGTM: &[u8] = include_bytes!("../assets/emoji/sticker_lgtm.png");
const STICKER_ROGER: &[u8] = include_bytes!("../assets/emoji/sticker_roger.png");
const STICKER_SHIP: &[u8] = include_bytes!("../assets/emoji/sticker_ship.png");
const STICKER_NICE: &[u8] = include_bytes!("../assets/emoji/sticker_nice.png");
const STICKER_THANKS: &[u8] = include_bytes!("../assets/emoji/sticker_thanks.png");
const STICKER_PLUS1: &[u8] = include_bytes!("../assets/emoji/sticker_plus1.png");
const STICKER_666: &[u8] = include_bytes!("../assets/emoji/sticker_666.png");
const STICKER_MVP: &[u8] = include_bytes!("../assets/emoji/sticker_mvp.png");
const STICKER_IDEA: &[u8] = include_bytes!("../assets/emoji/sticker_idea.png");
const STICKER_GOGOGO: &[u8] = include_bytes!("../assets/emoji/sticker_gogogo.png");
const STICKER_OTW: &[u8] = include_bytes!("../assets/emoji/sticker_otw.png");
const STICKER_FIXED: &[u8] = include_bytes!("../assets/emoji/sticker_fixed.png");
const STICKER_COFFEE: &[u8] = include_bytes!("../assets/emoji/sticker_coffee.png");
const STICKER_CHILL: &[u8] = include_bytes!("../assets/emoji/sticker_chill.png");
const STICKER_FIRE: &[u8] = include_bytes!("../assets/emoji/sticker_fire.png");
const STICKER_YAY: &[u8] = include_bytes!("../assets/emoji/sticker_yay.png");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Top-level panel mode displayed by [`EmojiPicker`].
///
/// Users can switch seamlessly between compact full-color emojis and expressive
/// die-cut stickers without leaving the picker surface.
pub enum EmojiPickerMode {
    /// Full-color glossy emoji grid organized by semantic category.
    Emoji,
    /// Expressive die-cut sticker pack grid supporting built-in and host assets.
    Stickers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Semantic category tabs displayed across the top of [`EmojiPicker`] in emoji
/// mode.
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

    /// Returns the representative Unicode emoji glyph for this category.
    ///
    /// Preserved for accessibility metadata and clipboard/text fallbacks.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Smileys => "😀",
            Self::Gestures => "👍",
            Self::Objects => "🚀",
            Self::Symbols => "✨",
            Self::Nature => "🌸",
        }
    }

    /// Returns the embedded full-color PNG artwork for this category tab.
    ///
    /// Ensures category buttons render vivid color icons identically across
    /// Linux, macOS, and Windows regardless of installed system emoji fonts.
    pub fn icon_bytes(self) -> &'static [u8] {
        match self {
            Self::Smileys => EMOJI_GRINNING,
            Self::Gestures => EMOJI_THUMBS_UP,
            Self::Objects => EMOJI_ROCKET,
            Self::Symbols => EMOJI_SPARKLES,
            Self::Nature => EMOJI_BLOSSOM,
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
/// Carries the Unicode glyph string, embedded full-color PNG bytes, searchable
/// English/Chinese keywords, and semantic category.
pub struct EmojiItem {
    /// Unicode emoji glyph string emitted to text composers.
    pub glyph: &'static str,
    /// Human-readable short name shown in the hover preview footer.
    pub name: &'static str,
    /// Space-separated search keywords for instant filtering.
    pub keywords: &'static str,
    /// Category to which this emoji belongs.
    pub category: EmojiCategory,
    /// Embedded full-color RGBA PNG artwork rendered in the picker grid.
    pub icon_bytes: &'static [u8],
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Backing image source for a [`StickerItem`].
///
/// Supports both zero-latency embedded binary assets and remote HTTPS URLs
/// fetched through Liora's pooled image cache.
pub enum StickerSource {
    /// Static embedded PNG/WebP/JPEG bytes decoded once and cached in memory.
    Embedded(&'static [u8]),
    /// Remote HTTP(S) or local file image URL rendered via [`Image::new`].
    Url(SharedString),
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Single sticker asset displayed in [`EmojiPickerMode::Stickers`].
///
/// Hosts can use the built-in die-cut sticker pack or supply custom brand and
/// community sticker packs via [`EmojiPicker::stickers`].
pub struct StickerItem {
    /// Stable unique sticker identifier.
    pub id: SharedString,
    /// Display label shown in the hover preview footer and selection state.
    pub name: SharedString,
    /// Space-separated bilingual search keywords for live filtering.
    pub keywords: SharedString,
    /// Embedded or remote image source rendered inside the sticker tile.
    pub source: StickerSource,
}

impl StickerItem {
    /// Creates a sticker backed by static embedded image bytes.
    ///
    /// Decoded once into Liora's in-memory embedded image cache for instant
    /// display with zero network latency.
    pub fn embedded(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        keywords: impl Into<SharedString>,
        bytes: &'static [u8],
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            keywords: keywords.into(),
            source: StickerSource::Embedded(bytes),
        }
    }

    /// Creates a sticker backed by a remote HTTPS URL or local image path.
    ///
    /// Uses Liora's pooled HTTP client and L1/L2 image cache automatically.
    pub fn url(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        keywords: impl Into<SharedString>,
        url: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            keywords: keywords.into(),
            source: StickerSource::Url(url.into()),
        }
    }
}

const BUILTIN_EMOJIS: &[EmojiItem] = &[
    // Smileys
    EmojiItem {
        glyph: "😀",
        name: "grinning",
        keywords: "smile happy laugh 开心 笑",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_GRINNING,
    },
    EmojiItem {
        glyph: "😂",
        name: "joy",
        keywords: "laugh tears lol 笑哭 大笑",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_JOY,
    },
    EmojiItem {
        glyph: "🤦",
        name: "facepalm",
        keywords: "chuckle facepalm 捂脸 破涕为笑 笑哭",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_FACEPALM,
    },
    EmojiItem {
        glyph: "😊",
        name: "blush",
        keywords: "warm friendly 害羞 微笑",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_BLUSH,
    },
    EmojiItem {
        glyph: "😉",
        name: "wink",
        keywords: "flirt playful 眨眼 调皮",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_WINK,
    },
    EmojiItem {
        glyph: "😍",
        name: "heart eyes",
        keywords: "love adore 喜欢 花痴",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_HEART_EYES,
    },
    EmojiItem {
        glyph: "🤩",
        name: "star struck",
        keywords: "wow excited 惊艳 星星眼",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_STAR_STRUCK,
    },
    EmojiItem {
        glyph: "😎",
        name: "sunglasses",
        keywords: "cool awesome 酷 墨镜",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_SUNGLASSES,
    },
    EmojiItem {
        glyph: "🤔",
        name: "thinking",
        keywords: "hmm ponder 思考 疑问",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_THINKING,
    },
    EmojiItem {
        glyph: "🤓",
        name: "smart",
        keywords: "smart clever glasses 机智 聪明",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_SMART,
    },
    EmojiItem {
        glyph: "🫡",
        name: "salute",
        keywords: "salute roger respect 收到 敬礼",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_SALUTE,
    },
    EmojiItem {
        glyph: "😅",
        name: "sweat smile",
        keywords: "sweat awkward relief 汗 尴尬 苦笑",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_SWEAT_SMILE,
    },
    EmojiItem {
        glyph: "🥳",
        name: "partying",
        keywords: "party celebrate congrats 庆祝 派对",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_PARTYING,
    },
    EmojiItem {
        glyph: "😴",
        name: "sleeping",
        keywords: "sleep tired zzz 睡觉 困",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_SLEEPING,
    },
    EmojiItem {
        glyph: "😭",
        name: "crying",
        keywords: "cry sad sob 流泪 大哭",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_CRYING,
    },
    EmojiItem {
        glyph: "🤯",
        name: "mind blown",
        keywords: "shock amazed exploded 震惊 炸裂",
        category: EmojiCategory::Smileys,
        icon_bytes: EMOJI_MIND_BLOWN,
    },
    // Gestures
    EmojiItem {
        glyph: "👍",
        name: "thumbs up",
        keywords: "ok good approve 赞 同意 点赞",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_THUMBS_UP,
    },
    EmojiItem {
        glyph: "👏",
        name: "clap",
        keywords: "applause bravo 鼓掌 厉害",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_CLAP,
    },
    EmojiItem {
        glyph: "👌",
        name: "ok hand",
        keywords: "perfect fine 好的 没问题",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_OK_HAND,
    },
    EmojiItem {
        glyph: "✌️",
        name: "victory",
        keywords: "peace yeah win 耶 比耶",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_PEACE,
    },
    EmojiItem {
        glyph: "👋",
        name: "waving hand",
        keywords: "hello hi bye 你好 再见 挥手",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_WAVE,
    },
    EmojiItem {
        glyph: "🫶",
        name: "heart hands",
        keywords: "love support 比心 感谢",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_HEART_HANDS,
    },
    EmojiItem {
        glyph: "💪",
        name: "flexed biceps",
        keywords: "strong power fight 加油 力量",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_MUSCLE,
    },
    EmojiItem {
        glyph: "👀",
        name: "eyes",
        keywords: "look watch review 围观 查看 盯",
        category: EmojiCategory::Gestures,
        icon_bytes: EMOJI_EYES,
    },
    // Objects
    EmojiItem {
        glyph: "🚀",
        name: "rocket",
        keywords: "launch ship fast 发布 火箭 起飞",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_ROCKET,
    },
    EmojiItem {
        glyph: "💻",
        name: "laptop",
        keywords: "code dev computer 电脑 开发",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_LAPTOP,
    },
    EmojiItem {
        glyph: "📦",
        name: "package",
        keywords: "box release crate 包 发布",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_PACKAGE,
    },
    EmojiItem {
        glyph: "🐛",
        name: "bug",
        keywords: "defect issue debug 缺陷 虫子",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_BUG,
    },
    EmojiItem {
        glyph: "📝",
        name: "memo",
        keywords: "note doc write 文档 笔记",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_MEMO,
    },
    EmojiItem {
        glyph: "🎯",
        name: "direct hit",
        keywords: "target goal 目标 精准",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_TARGET,
    },
    EmojiItem {
        glyph: "🏆",
        name: "trophy",
        keywords: "award win champion 奖杯 冠军 优秀",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_TROPHY,
    },
    EmojiItem {
        glyph: "🎁",
        name: "gift",
        keywords: "present surprise 礼物 红包",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_GIFT,
    },
    EmojiItem {
        glyph: "🔔",
        name: "bell",
        keywords: "alert notify ping 提醒 通知",
        category: EmojiCategory::Objects,
        icon_bytes: EMOJI_BELL,
    },
    // Symbols
    EmojiItem {
        glyph: "✨",
        name: "sparkles",
        keywords: "magic new shine 闪光 新功能",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_SPARKLES,
    },
    EmojiItem {
        glyph: "🔥",
        name: "fire",
        keywords: "hot lit trending 火 热门",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_FIRE,
    },
    EmojiItem {
        glyph: "⚡",
        name: "high voltage",
        keywords: "fast perf speed 性能 闪电",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_ZAP,
    },
    EmojiItem {
        glyph: "❤️",
        name: "red heart",
        keywords: "love like 爱心 红心",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_HEART,
    },
    EmojiItem {
        glyph: "✅",
        name: "check mark",
        keywords: "done pass ok 完成 通过 已完成",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_CHECK,
    },
    EmojiItem {
        glyph: "🎉",
        name: "party popper",
        keywords: "tada congrats 礼花 恭喜 庆祝",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_PARTY,
    },
    EmojiItem {
        glyph: "💯",
        name: "hundred",
        keywords: "100 perfect score 满分 完美",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_HUNDRED,
    },
    EmojiItem {
        glyph: "🌹",
        name: "rose",
        keywords: "flower thanks 玫瑰 鲜花 感谢",
        category: EmojiCategory::Symbols,
        icon_bytes: EMOJI_ROSE,
    },
    // Nature
    EmojiItem {
        glyph: "☕",
        name: "hot beverage",
        keywords: "coffee tea break 咖啡 休息",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_COFFEE,
    },
    EmojiItem {
        glyph: "☀️",
        name: "sun",
        keywords: "light bright day 太阳 浅色",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_SUN,
    },
    EmojiItem {
        glyph: "🌙",
        name: "crescent moon",
        keywords: "dark night 月亮 深色",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_MOON,
    },
    EmojiItem {
        glyph: "🌸",
        name: "cherry blossom",
        keywords: "flower spring 樱花 花朵",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_BLOSSOM,
    },
    EmojiItem {
        glyph: "🍀",
        name: "four leaf clover",
        keywords: "luck green 幸运草 绿叶",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_CLOVER,
    },
    EmojiItem {
        glyph: "🍉",
        name: "watermelon",
        keywords: "melon gossip 吃瓜 西瓜 围观",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_WATERMELON,
    },
    EmojiItem {
        glyph: "🍻",
        name: "cheers",
        keywords: "beer drink celebrate 干杯 聚餐",
        category: EmojiCategory::Nature,
        icon_bytes: EMOJI_CHEERS,
    },
];

fn builtin_stickers() -> Vec<StickerItem> {
    vec![
        StickerItem::embedded(
            "roger",
            "收到 ROGER!",
            "roger got it ack copy 收到 明白 好的",
            STICKER_ROGER,
        ),
        StickerItem::embedded(
            "lgtm",
            "LGTM!",
            "lgtm approve pass ok 通过 没问题",
            STICKER_LGTM,
        ),
        StickerItem::embedded(
            "thanks",
            "辛苦了 THANKS",
            "thanks appreciate gratitude 感谢 辛苦了 谢谢",
            STICKER_THANKS,
        ),
        StickerItem::embedded(
            "plus-1",
            "附议 +1",
            "plus1 agree me too +1 同意 附议",
            STICKER_PLUS1,
        ),
        StickerItem::embedded(
            "ship-it",
            "SHIP IT",
            "ship release launch rocket 发布 上线",
            STICKER_SHIP,
        ),
        StickerItem::embedded(
            "666",
            "666 AWESOME",
            "666 awesome pro skilled 厉害 牛 太强了",
            STICKER_666,
        ),
        StickerItem::embedded(
            "nice",
            "NICE!",
            "nice awesome star great 棒 赞",
            STICKER_NICE,
        ),
        StickerItem::embedded(
            "mvp",
            "MVP!",
            "mvp best winner crown 最佳 大佬 强",
            STICKER_MVP,
        ),
        StickerItem::embedded(
            "gogogo",
            "冲呀 GO GO!",
            "go rush start charge 冲 冲呀 加油",
            STICKER_GOGOGO,
        ),
        StickerItem::embedded(
            "on-way",
            "马上来 ON WAY",
            "otw coming soon omw 马上来 在路上 稍等",
            STICKER_OTW,
        ),
        StickerItem::embedded(
            "idea",
            "IDEA!",
            "idea tip lightbulb 灵感 好主意",
            STICKER_IDEA,
        ),
        StickerItem::embedded(
            "fixed",
            "已修复 FIXED",
            "fixed resolved bug patch 已修复 解决",
            STICKER_FIXED,
        ),
        StickerItem::embedded(
            "break",
            "咖啡 BREAK",
            "coffee tea rest break 咖啡 休息",
            STICKER_COFFEE,
        ),
        StickerItem::embedded(
            "chill",
            "放松 CHILL",
            "chill relax calm 摸鱼 放松 下班",
            STICKER_CHILL,
        ),
        StickerItem::embedded(
            "on-fire",
            "火力全开 ON FIRE",
            "fire hot fast lit 火力全开 热门",
            STICKER_FIRE,
        ),
        StickerItem::embedded(
            "yay",
            "YAY!",
            "yay celebrate party tada 庆祝 耶",
            STICKER_YAY,
        ),
    ]
}

/// Stateful native GPUI emoji and sticker picker with full-color embedded RGBA
/// artwork, category tabs, instant bilingual keyword search, hover preview
/// footer, and Liquid Glass panel styling.
pub struct EmojiPicker {
    id: SharedString,
    mode: EmojiPickerMode,
    category: EmojiCategory,
    query: String,
    hovered_emoji: Option<EmojiItem>,
    hovered_sticker: Option<StickerItem>,
    selected: Option<SharedString>,
    selected_sticker: Option<StickerItem>,
    stickers: Vec<StickerItem>,
    search_input: Entity<Input>,
    _search_subscription: Subscription,
    on_select: Option<Rc<dyn Fn(&EmojiItem, &mut Window, &mut App) + 'static>>,
    on_select_sticker: Option<Rc<dyn Fn(&StickerItem, &mut Window, &mut App) + 'static>>,
}

impl EmojiPicker {
    /// Creates an `EmojiPicker` initialized on [`EmojiPickerMode::Emoji`] and
    /// [`EmojiCategory::Smileys`] with an integrated live-filtering search
    /// input and the built-in glossy die-cut sticker pack.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let picker = cx.weak_entity();
        let search_input = cx.new(|cx| {
            Input::new("", cx)
                .placeholder("搜索表情或贴纸 (如 rocket / lgtm / 开心)…")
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
            mode: EmojiPickerMode::Emoji,
            category: EmojiCategory::Smileys,
            query: String::new(),
            hovered_emoji: None,
            hovered_sticker: None,
            selected: None,
            selected_sticker: None,
            stickers: builtin_stickers(),
            search_input,
            _search_subscription,
            on_select: None,
            on_select_sticker: None,
        }
    }

    /// Returns the built-in glossy die-cut sticker catalog so hosts can extend
    /// it with additional custom or remote sticker packs.
    pub fn builtin_stickers() -> Vec<StickerItem> {
        builtin_stickers()
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Supply unique IDs when mounting multiple pickers in one view.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the initially active panel mode (Emoji or Stickers).
    ///
    /// Defaults to [`EmojiPickerMode::Emoji`].
    pub fn mode(mut self, mode: EmojiPickerMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the initially active category tab in emoji mode.
    ///
    /// Defaults to [`EmojiCategory::Smileys`].
    pub fn category(mut self, category: EmojiCategory) -> Self {
        self.category = category;
        self
    }

    /// Replaces the sticker catalog with a custom set of [`StickerItem`]s.
    ///
    /// Combine with [`EmojiPicker::builtin_stickers`] to append custom stickers
    /// alongside the default pack.
    pub fn stickers(mut self, stickers: impl IntoIterator<Item = StickerItem>) -> Self {
        self.stickers = stickers.into_iter().collect();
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

    /// Registers a callback invoked whenever the user clicks a sticker tile.
    ///
    /// The entity borrow is released before invoking `callback`.
    pub fn on_select_sticker(
        mut self,
        callback: impl Fn(&StickerItem, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_sticker = Some(Rc::new(callback));
        self
    }

    /// Returns the most recently selected emoji glyph, if any.
    ///
    /// Updated automatically on emoji tile activation.
    pub fn selected(&self) -> Option<&SharedString> {
        self.selected.as_ref()
    }

    /// Returns the most recently selected sticker item, if any.
    ///
    /// Updated automatically on sticker tile activation.
    pub fn selected_sticker(&self) -> Option<&StickerItem> {
        self.selected_sticker.as_ref()
    }

    /// Returns the currently active panel mode.
    ///
    /// Reflects user clicks on the top Emoji / Stickers switcher.
    pub fn current_mode(&self) -> EmojiPickerMode {
        self.mode
    }

    /// Switches the active panel mode programmatically and schedules a repaint.
    ///
    /// Clears transient hover previews so the footer matches the new tab.
    pub fn set_mode(&mut self, mode: EmojiPickerMode, cx: &mut Context<Self>) {
        self.mode = mode;
        self.hovered_emoji = None;
        self.hovered_sticker = None;
        cx.notify();
    }

    /// Filters the built-in emoji catalog by the current search query (across
    /// all categories) or by the active [`EmojiCategory`] when the query is
    /// empty.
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

    /// Filters the configured sticker catalog by the current search query.
    ///
    /// Returns all stickers when the search query is empty.
    pub fn visible_stickers(&self) -> Vec<StickerItem> {
        let q = self.query.trim().to_ascii_lowercase();
        if q.is_empty() {
            self.stickers.clone()
        } else {
            self.stickers
                .iter()
                .filter(|item| {
                    item.name.to_ascii_lowercase().contains(&q)
                        || item.keywords.to_ascii_lowercase().contains(&q)
                        || item.id.to_ascii_lowercase().contains(&q)
                })
                .cloned()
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

    fn select_sticker(
        owner: &gpui::WeakEntity<Self>,
        sticker: StickerItem,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(entity) = owner.upgrade() else {
            return;
        };
        let cb = entity.update(cx, |this, cx| {
            this.selected_sticker = Some(sticker.clone());
            cx.notify();
            this.on_select_sticker.clone()
        });
        if let Some(cb) = cb {
            cb(&sticker, window, cx);
        }
    }
}

fn emoji_image(bytes: &'static [u8], size_px: f32) -> impl IntoElement {
    // Render embedded full-color RGBA artwork directly through Liora's native
    // Image pipeline so vivid color emojis appear identically on every OS
    // without depending on platform emoji font fallback.
    Image::embedded(bytes)
        .width(px(size_px))
        .height(px(size_px))
        .fit(ImageFit::Contain)
        .bordered(false)
}

fn sticker_image(source: &StickerSource, size_px: f32) -> impl IntoElement {
    match source {
        StickerSource::Embedded(bytes) => Image::embedded(bytes)
            .width(px(size_px))
            .height(px(size_px))
            .fit(ImageFit::Contain)
            .bordered(false),
        StickerSource::Url(url) => Image::new(url.clone())
            .width(px(size_px))
            .height(px(size_px))
            .fit(ImageFit::Contain)
            .bordered(false),
    }
}

impl Render for EmojiPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let glass = theme.glass_surface(GlassSurfaceKind::Popover);
        let active_mode = self.mode;
        let active_category = self.category;
        let searching = !self.query.trim().is_empty();
        let owner = cx.weak_entity();

        // Top segmented switcher between full-color Emojis and die-cut Stickers.
        let emoji_mode_owner = owner.clone();
        let sticker_mode_owner = owner.clone();
        let mode_bar = div()
            .p(px(3.0))
            .rounded(px(theme.radius.md))
            .bg(theme.neutral.body)
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .child(
                div()
                    .id(SharedString::from(format!("{}-mode-emoji", self.id)))
                    .flex_1()
                    .h(px(28.0))
                    .rounded(px(theme.radius.sm))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap_1p5()
                    .cursor_pointer()
                    .text_size(px(theme.font_size.xs))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .when(active_mode == EmojiPickerMode::Emoji, |s| {
                        s.bg(theme.neutral.card)
                            .text_color(theme.neutral.text_1)
                            .border_1()
                            .border_color(theme.neutral.border)
                    })
                    .when(active_mode != EmojiPickerMode::Emoji, |s| {
                        s.text_color(theme.neutral.text_2)
                            .hover(|h| h.bg(theme.neutral.hover))
                    })
                    .on_click(move |event, _window, cx| {
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            if let Some(entity) = emoji_mode_owner.upgrade() {
                                entity.update(cx, |this, cx| {
                                    this.set_mode(EmojiPickerMode::Emoji, cx);
                                });
                            }
                        }
                    })
                    .child(emoji_image(EMOJI_GRINNING, 15.0))
                    .child("表情 Emoji"),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{}-mode-stickers", self.id)))
                    .flex_1()
                    .h(px(28.0))
                    .rounded(px(theme.radius.sm))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap_1p5()
                    .cursor_pointer()
                    .text_size(px(theme.font_size.xs))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .when(active_mode == EmojiPickerMode::Stickers, |s| {
                        s.bg(theme.neutral.card)
                            .text_color(theme.neutral.text_1)
                            .border_1()
                            .border_color(theme.neutral.border)
                    })
                    .when(active_mode != EmojiPickerMode::Stickers, |s| {
                        s.text_color(theme.neutral.text_2)
                            .hover(|h| h.bg(theme.neutral.hover))
                    })
                    .on_click(move |event, _window, cx| {
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            if let Some(entity) = sticker_mode_owner.upgrade() {
                                entity.update(cx, |this, cx| {
                                    this.set_mode(EmojiPickerMode::Stickers, cx);
                                });
                            }
                        }
                    })
                    .child(emoji_image(EMOJI_SPARKLES, 15.0))
                    .child("贴纸 Stickers"),
            );

        let category_tabs = if active_mode == EmojiPickerMode::Emoji {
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
                        .h(px(32.0))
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
                        .child(emoji_image(cat.icon_bytes(), 20.0)),
                );
            }
            Some(tabs)
        } else {
            None
        };

        let grid = match active_mode {
            EmojiPickerMode::Emoji => {
                let items = self.visible_items();
                if items.is_empty() {
                    div()
                        .h(px(148.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(theme.font_size.sm))
                        .text_color(theme.neutral.text_3)
                        .child("未找到匹配的表情")
                        .into_any_element()
                } else {
                    let mut g = div()
                        .id(SharedString::from(format!("{}-emoji-scroll", self.id)))
                        .w_full()
                        .max_h(px(210.0))
                        .overflow_y_scroll()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_1p5()
                        .py_1();
                    for item in items {
                        let select_owner = owner.clone();
                        let hover_owner = owner.clone();
                        let is_selected = self.selected.as_deref() == Some(item.glyph);
                        g = g.child(
                            div()
                                .id(SharedString::from(format!("{}-{}", self.id, item.name)))
                                .w(px(38.0))
                                .h(px(38.0))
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
                                                this.hovered_emoji = Some(item);
                                            } else if this.hovered_emoji == Some(item) {
                                                this.hovered_emoji = None;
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
                                .child(emoji_image(item.icon_bytes, 26.0)),
                        );
                    }
                    g.into_any_element()
                }
            }
            EmojiPickerMode::Stickers => {
                let stickers = self.visible_stickers();
                if stickers.is_empty() {
                    div()
                        .h(px(148.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(theme.font_size.sm))
                        .text_color(theme.neutral.text_3)
                        .child("未找到匹配的贴纸")
                        .into_any_element()
                } else {
                    let mut g = div()
                        .id(SharedString::from(format!("{}-sticker-scroll", self.id)))
                        .w_full()
                        .max_h(px(228.0))
                        .overflow_y_scroll()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .py_1();
                    for sticker in stickers {
                        let select_owner = owner.clone();
                        let hover_owner = owner.clone();
                        let sticker_for_hover = sticker.clone();
                        let sticker_for_click = sticker.clone();
                        let is_selected = self
                            .selected_sticker
                            .as_ref()
                            .is_some_and(|s| s.id == sticker.id);
                        g = g.child(
                            div()
                                .id(SharedString::from(format!(
                                    "{}-sticker-{}",
                                    self.id, sticker.id
                                )))
                                .w(px(68.0))
                                .h(px(68.0))
                                .rounded(px(theme.radius.lg))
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
                                        let candidate = sticker_for_hover.clone();
                                        entity.update(cx, |this, cx| {
                                            if *hovered {
                                                this.hovered_sticker = Some(candidate);
                                            } else if this
                                                .hovered_sticker
                                                .as_ref()
                                                .is_some_and(|s| s.id == candidate.id)
                                            {
                                                this.hovered_sticker = None;
                                            }
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_click(move |event, window, cx| {
                                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                                    {
                                        Self::select_sticker(
                                            &select_owner,
                                            sticker_for_click.clone(),
                                            window,
                                            cx,
                                        );
                                    }
                                })
                                .child(sticker_image(&sticker.source, 58.0)),
                        );
                    }
                    g.into_any_element()
                }
            }
        };

        let footer = match active_mode {
            EmojiPickerMode::Emoji => {
                let preview = self.hovered_emoji.or_else(|| {
                    self.selected
                        .as_deref()
                        .and_then(|g| BUILTIN_EMOJIS.iter().copied().find(|i| i.glyph == g))
                });
                div()
                    .pt_1p5()
                    .border_t_1()
                    .border_color(theme.neutral.divider)
                    .h(px(30.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .when_some(preview, |s, item| {
                        s.child(emoji_image(item.icon_bytes, 20.0)).child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.neutral.text_2)
                                .child(format!(":{}:", item.name)),
                        )
                    })
                    .when(preview.is_none(), |s| {
                        s.child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.neutral.text_3)
                                .child(format!("{} · 点击选择表情", active_category.label())),
                        )
                    })
            }
            EmojiPickerMode::Stickers => {
                let preview = self
                    .hovered_sticker
                    .as_ref()
                    .or(self.selected_sticker.as_ref());
                div()
                    .pt_1p5()
                    .border_t_1()
                    .border_color(theme.neutral.divider)
                    .h(px(30.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .when_some(preview, |s, sticker| {
                        s.child(sticker_image(&sticker.source, 22.0)).child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.neutral.text_2)
                                .child(format!("贴纸 · {}", sticker.name)),
                        )
                    })
                    .when(preview.is_none(), |s| {
                        s.child(
                            div()
                                .text_size(px(theme.font_size.xs))
                                .text_color(theme.neutral.text_3)
                                .child("贴纸包 · 点击发送立体贴纸"),
                        )
                    })
            }
        };

        div()
            .id(self.id.clone())
            .w(px(332.0))
            .p_3()
            .rounded(px(glass.radius))
            .border_1()
            .border_color(glass.border)
            .bg(glass.background)
            .shadow(glass.shadows)
            .flex()
            .flex_col()
            .gap_2()
            .child(mode_bar)
            .child(self.search_input.clone())
            .when_some(category_tabs, |s, tabs| s.child(tabs))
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
            assert!(items.iter().all(|i| !i.icon_bytes.is_empty()));
        });

        picker.update(&mut app, |p, cx| p.set_query("rocket", cx));
        picker.read_with(&app, |p, _| {
            let items = p.visible_items();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].glyph, "🚀");
        });

        picker.update(&mut app, |p, cx| p.set_query("吃瓜", cx));
        picker.read_with(&app, |p, _| {
            let items = p.visible_items();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].glyph, "🍉");
        });

        picker.update(&mut app, |p, cx| p.set_query("捂脸", cx));
        picker.read_with(&app, |p, _| {
            let items = p.visible_items();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].name, "facepalm");
        });
    }

    #[test]
    fn emoji_picker_supports_stickers_mode_and_bilingual_search() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let picker = app.new(|cx| EmojiPicker::new(cx).mode(EmojiPickerMode::Stickers));

        picker.read_with(&app, |p, _| {
            assert_eq!(p.current_mode(), EmojiPickerMode::Stickers);
            assert_eq!(p.visible_stickers().len(), 16);
        });

        picker.update(&mut app, |p, cx| p.set_query("收到", cx));
        picker.read_with(&app, |p, _| {
            let stickers = p.visible_stickers();
            assert_eq!(stickers.len(), 1);
            assert_eq!(stickers[0].id.as_ref(), "roger");
        });

        picker.update(&mut app, |p, cx| p.set_query("666", cx));
        picker.read_with(&app, |p, _| {
            let stickers = p.visible_stickers();
            assert_eq!(stickers.len(), 1);
            assert_eq!(stickers[0].id.as_ref(), "666");
        });

        picker.update(&mut app, |p, cx| p.set_query("上线", cx));
        picker.read_with(&app, |p, _| {
            let stickers = p.visible_stickers();
            assert_eq!(stickers.len(), 1);
            assert_eq!(stickers[0].id.as_ref(), "ship-it");
        });
    }

    #[test]
    fn emoji_picker_renders_cleanly_in_light_and_dark_themes_for_emoji_and_stickers() {
        for mode in [EmojiPickerMode::Emoji, EmojiPickerMode::Stickers] {
            for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
                let mut app = gpui::TestAppContext::single();
                app.update(|cx| {
                    liora_core::init_liora(cx, theme.clone());
                    crate::init_liora(cx);
                });
                let handle = app.add_window(|_, cx| EmojiPicker::new(cx).mode(mode));
                let mut window = VisualTestContext::from_window(handle.into(), &app);
                window.update(|window, cx| {
                    window.draw(cx);
                    assert!(!window.painted_quads().is_empty());
                });
                app.quit();
            }
        }
    }
}
