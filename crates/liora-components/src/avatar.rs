//! Avatar module.
//!
//! This public module implements the Liora compact identity image/text fallback component. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use gpui::{
    App, Hsla, IntoElement, RenderOnce, SharedString, StyledImage, ViewElement as Component,
    Window, div, img, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control avatar shape behavior.
pub enum AvatarShape {
    #[default]
    /// Uses circular geometry.
    Circle,
    /// Uses square geometry.
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control avatar size behavior.
pub enum AvatarSize {
    /// Uses compact sizing metrics.
    Small,
    #[default]
    /// Uses the default neutral treatment.
    Default,
    /// Uses expanded sizing metrics.
    Large,
}

/// Fluent native GPUI component for rendering Liora avatar.
pub struct Avatar {
    src: Option<SharedString>,
    embedded: Option<&'static [u8]>,
    icon: Option<IconName>,
    size: AvatarSize,
    shape: AvatarShape,
    alt: Option<SharedString>,
    background: Option<Hsla>,
}

impl Avatar {
    /// Creates `Avatar` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            src: None,
            embedded: None,
            icon: None,
            size: AvatarSize::Default,
            shape: AvatarShape::Circle,
            alt: None,
            background: None,
        }
    }

    /// Sets the image or preview source.
    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self.embedded = None;
        self
    }

    /// Uses encoded image bytes bundled with the application.
    /// Invalid bytes use the same fallback as an unavailable image source.
    pub fn embedded(mut self, bytes: &'static [u8]) -> Self {
        self.embedded = Some(bytes);
        self.src = None;
        self
    }

    /// Selects the icon displayed when no image source is configured
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Selects the size preset for the complete avatar
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Uses the compact size preset.
    pub fn small(mut self) -> Self {
        self.size = AvatarSize::Small;
        self
    }

    /// Uses the large size preset.
    pub fn large(mut self) -> Self {
        self.size = AvatarSize::Large;
        self
    }

    /// Selects the avatar or image shape.
    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    /// Uses square shape or clipping.
    pub fn square(mut self) -> Self {
        self.shape = AvatarShape::Square;
        self
    }

    /// Sets initials used when the image fails or no icon or source is provided.
    /// Labels longer than two grapheme clusters display the first cluster only.
    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    /// Toggles or applies the component background treatment.
    pub fn background(mut self, background: Hsla) -> Self {
        self.background = Some(background);
        self
    }
}

// Preserve short initials, but never wrap a full name or split a joined glyph.
fn avatar_initials(alt: SharedString) -> SharedString {
    use unicode_segmentation::UnicodeSegmentation;
    let trimmed = alt.trim();
    let mut graphemes = trimmed.graphemes(true);
    let first = graphemes.next().unwrap_or_default();
    if graphemes.nth(1).is_some() {
        first.to_owned().into()
    } else if trimmed.len() == alt.len() {
        alt
    } else {
        trimmed.to_owned().into()
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Borrow theme tokens directly instead of cloning the full Theme struct per frame.
        let theme = &cx.global::<Config>().theme;
        let radius_md = theme.radius.md;
        let default_bg = theme.neutral.border;
        let text_1 = theme.neutral.text_1;
        let text_3 = theme.neutral.text_3;

        let size_px = match self.size {
            AvatarSize::Small => px(24.0),
            AvatarSize::Default => px(40.0),
            AvatarSize::Large => px(56.0),
        };

        let radius = match self.shape {
            AvatarShape::Circle => size_px / 2.0,
            AvatarShape::Square => px(radius_md),
        };

        let mut container = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(size_px)
            .rounded(radius)
            .bg(self.background.unwrap_or(default_bg))
            .overflow_hidden();

        // Local bytes share Liora's decoded raster cache and paint synchronously without
        // waiting an extra async ImageCache frame.
        let raster = self
            .embedded
            .and_then(crate::image::load_embedded_render_image);
        let fallback = self.alt.map(|alt| {
            let alt = avatar_initials(alt);
            move || {
                let fallback = div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .whitespace_nowrap()
                    .text_size((size_px * 0.4).min(px(18.)))
                    .text_color(text_1);
                #[cfg(test)]
                let fallback = fallback.debug_selector(|| alt.to_string());
                fallback.child(alt.clone()).into_any_element()
            }
        });
        if let Some(image) = raster {
            container = container.child(crate::image::RasterImageElement {
                image,
                fit: gpui::ObjectFit::Cover,
                grayscale: false,
                radius,
                round: matches!(self.shape, AvatarShape::Circle),
                round_options: crate::image::ImageRoundOptions::without_square_crop(),
            });
        } else if let Some(src) = self.src {
            // GPUI clips the sprite with its own radii, independent of the container background.
            let mut image = img(gpui::ImageSource::from(src))
                .size_full()
                .rounded(radius)
                .object_fit(gpui::ObjectFit::Cover);
            if let Some(fallback) = fallback {
                image = image.with_fallback(fallback);
            }
            container = container.child(image);
        } else if (self.embedded.is_some() || self.icon.is_none())
            && let Some(fallback) = fallback
        {
            container = container.child(fallback());
        } else if let Some(icon) = self.icon {
            container = container.child(Icon::new(icon).size(size_px * 0.6).color(text_3));
        } else {
            // Default icon if nothing provided
            container =
                container.child(Icon::new(IconName::User).size(size_px * 0.6).color(text_3));
        }

        container
    }
}

impl IntoElement for Avatar {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_embedded_image_uses_the_last_source_and_falls_back_without_network() {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                // An invalid local source must replace the old URL before any fetch is scheduled.
                Avatar::new()
                    .src("https://example.invalid/unused")
                    .embedded(b"invalid")
                    .alt("AB")
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Page);
        let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
        view.update(|window, cx| window.draw(cx));
        assert_eq!(
            view.debug_bounds("AB").unwrap().size,
            gpui::size(px(40.), px(40.))
        );
        let avatar = Avatar::new().embedded(b"invalid").src("next");
        assert!(avatar.embedded.is_none());
        assert_eq!(avatar.src.unwrap().as_ref(), "next");
        app.quit();
    }

    #[cfg(debug_assertions)]
    #[test]
    fn avatar_displays_alt_when_image_fails_to_load() {
        struct AvatarProbe;

        impl gpui::Render for AvatarProbe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Avatar::new()
                    .src("https://example.invalid/avatar.png")
                    .alt("AB")
            }
        }

        // GPUI's test context supplies a fake HTTP client that returns 404.
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| AvatarProbe);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        app.run_until_parked();
        window.update(|window, cx| window.draw(cx));

        assert_eq!(
            window.debug_bounds("AB").map(|bounds| bounds.size),
            Some(gpui::size(px(40.0), px(40.0))),
            "failed image should lay out its alt fallback in the avatar"
        );
        app.quit();
    }

    #[cfg(debug_assertions)]
    #[test]
    fn failed_image_fallback_tracks_alt_changes_and_source_removal()
    -> Result<(), Box<dyn std::error::Error>> {
        struct AvatarProbe {
            alt: Option<&'static str>,
        }

        impl gpui::Render for AvatarProbe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                match self.alt {
                    Some(alt) => Avatar::new()
                        .src("https://example.invalid/retained-avatar.png")
                        .alt(alt),
                    None => Avatar::new(),
                }
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| AvatarProbe { alt: None });
        let probe = handle.entity(&app)?;
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);

        // The fake HTTP client returns 404, including when reusing the same source.
        for alt in [Some("AB"), Some("CD"), None, Some("EF")] {
            probe.update(&mut app, |probe, cx| {
                probe.alt = alt;
                cx.notify();
            });
            window.update(|window, cx| window.draw(cx));
            app.run_until_parked();
            window.update(|window, cx| window.draw(cx));

            for candidate in ["AB", "CD", "EF"] {
                assert_eq!(
                    window.debug_bounds(candidate).map(|bounds| bounds.size),
                    (alt == Some(candidate)).then_some(gpui::size(px(40.), px(40.))),
                    "only the current failed-image fallback should remain: {alt:?}"
                );
            }
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn embedded_avatars_share_atlas_pixels_across_shapes_and_sizes() {
        static QOI: &[u8] = b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().flex().children(
                    [AvatarSize::Small, AvatarSize::Default, AvatarSize::Large]
                        .into_iter()
                        .flat_map(|size| {
                            [AvatarShape::Circle, AvatarShape::Square]
                                .map(|shape| Avatar::new().size(size).shape(shape).embedded(QOI))
                        }),
                )
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Page);
        let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
        let image = crate::image::load_embedded_render_image(QOI).unwrap();
        for _ in 0..3 {
            view.update(|window, cx| {
                window.refresh();
                window.draw(cx);
                // All six avatars must paint the decoded source, not private crops.
                assert!(window.has_image_atlas_entry(&image));
            });
            assert!(std::sync::Arc::ptr_eq(
                &image,
                &crate::image::load_embedded_render_image(QOI).unwrap()
            ));
        }
        app.quit();
    }

    #[test]
    fn fallback_preserves_initials_and_complete_graphemes() {
        for (source, expected) in [
            ("AB", "AB"),
            (" 张三丰 ", "张"),
            ("e\u{301}lias", "e\u{301}"),
            ("👩‍💻 Developer", "👩‍💻"),
        ] {
            assert_eq!(avatar_initials(source.into()).as_ref(), expected);
        }
    }

    #[test]
    fn avatar_background_tracks_custom_color() {
        let color = gpui::blue();

        assert_eq!(Avatar::new().background(color).background, Some(color));
    }
}
