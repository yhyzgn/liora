//! Toolbar module.
//!
//! This public module implements a native desktop action toolbar supporting
//! icon/text buttons, active toggle states, vertical group separators, flexible
//! spacers, embedded custom controls, and optional Liquid Glass floating chrome.
//!
//! ## Usage model
//!
//! Construct `Toolbar::new()` inline inside any GPUI `Render` method and chain
//! `.button(...)`, `.separator()`, `.spacer()`, and `.custom(...)` to assemble
//! editor, viewer, or table action bars.
//!
//! ## Design contract
//!
//! Surfaces, separators, active states, and hover highlights derive from
//! `liora-theme` tokens (including `Theme::glass_surface`) so both light and
//! dark modes stay crisp and balanced without hardcoded light fills.

use gpui::{
    AnyElement, App, IntoElement, MouseButton, RenderOnce, Role, SharedString, Window, div,
    prelude::*, px,
};
use liora_core::{Config, unique_id};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use liora_theme::GlassSurfaceKind;
use std::rc::Rc;

/// Action or toggle button rendered inside a [`Toolbar`].
///
/// Supports icon-only, label-only, or icon+label layouts with active toggle
/// styling, disabled protection, and primary-button click handling.
pub struct ToolbarButton {
    id: SharedString,
    icon: Option<IconName>,
    label: Option<SharedString>,
    active: bool,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App) + 'static>>,
}

impl ToolbarButton {
    /// Creates a toolbar button with a stable element `id`.
    ///
    /// Chain [`Self::icon`], [`Self::label`], [`Self::active`], or [`Self::on_click`].
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: None,
            active: false,
            disabled: false,
            on_click: None,
        }
    }

    /// Sets the leading Lucide icon displayed inside the button.
    ///
    /// Can be used alone for compact icon toolbars or paired with [`Self::label`].
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the text label displayed inside the button.
    ///
    /// Omit for compact icon-only action buttons.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Marks the button as toggled/active (for example bold formatting or split view).
    ///
    /// Active buttons display a translucent primary accent wash and border.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Disables pointer interaction and renders muted foreground tokens.
    ///
    /// Disabled buttons ignore primary clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked when the button is clicked with the primary mouse button.
    ///
    /// Ignored when [`Self::disabled`] is `true`.
    pub fn on_click(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }
}

/// Element slot placed inside a [`Toolbar`].
///
/// Combines action buttons, visual dividers, flexible spacers, and arbitrary
/// embedded GPUI elements into a single ordered strip.
pub enum ToolbarItem {
    /// Interactive action or toggle button.
    Button(ToolbarButton),
    /// Subtle vertical 1px divider separating logical action groups.
    Separator,
    /// Flexible empty spacer pushing subsequent items to the trailing edge.
    Spacer,
    /// Arbitrary native GPUI element (such as a search input or segmented control).
    Custom(AnyElement),
}

/// Native desktop action toolbar container.
///
/// Organizes buttons, group separators, flexible spacers, and custom controls
/// into a cohesive horizontal bar with optional Liquid Glass floating chrome.
#[derive(IntoElement)]
pub struct Toolbar {
    id: SharedString,
    items: Vec<ToolbarItem>,
    compact: bool,
    glass: bool,
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

impl Toolbar {
    /// Creates an empty desktop `Toolbar` with standard height and card surface.
    ///
    /// Use [`Self::glass`] for floating Liquid Glass HUD bars or [`Self::compact`]
    /// for dense editor chrome.
    pub fn new() -> Self {
        Self {
            id: unique_id("toolbar"),
            items: Vec::new(),
            compact: false,
            glass: false,
        }
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Supply unique IDs when rendering multiple toolbars in one view.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Enables compact density (`32px` height and tighter horizontal padding).
    ///
    /// Well suited for code editors, diff headers, and inspector panels.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Applies the translucent Liquid Glass floating surface with specular rim
    /// and layered elevation shadows.
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Appends a [`ToolbarButton`] to the toolbar.
    ///
    /// Shorthand for `.item(ToolbarItem::Button(button))`.
    pub fn button(mut self, button: ToolbarButton) -> Self {
        self.items.push(ToolbarItem::Button(button));
        self
    }

    /// Appends a vertical visual separator between action groups.
    ///
    /// Shorthand for `.item(ToolbarItem::Separator)`.
    pub fn separator(mut self) -> Self {
        self.items.push(ToolbarItem::Separator);
        self
    }

    /// Appends a flexible spacer that pushes trailing items to the right edge.
    ///
    /// Shorthand for `.item(ToolbarItem::Spacer)`.
    pub fn spacer(mut self) -> Self {
        self.items.push(ToolbarItem::Spacer);
        self
    }

    /// Embeds an arbitrary GPUI element inline inside the toolbar.
    ///
    /// Useful for embedding `Input`, `Segmented`, `Select`, or status tags.
    pub fn custom(mut self, element: impl IntoElement) -> Self {
        self.items
            .push(ToolbarItem::Custom(element.into_any_element()));
        self
    }

    /// Appends a single [`ToolbarItem`] variant.
    ///
    /// Preserves insertion order across all item variants.
    pub fn item(mut self, item: ToolbarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`ToolbarItem`] entries in order.
    ///
    /// Useful when building toolbars dynamically from host descriptors.
    pub fn items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let bar_height = if self.compact { px(34.0) } else { px(42.0) };
        let btn_height = if self.compact { px(26.0) } else { px(30.0) };
        let icon_size = if self.compact { px(14.0) } else { px(15.0) };
        let sep_height = if self.compact { px(16.0) } else { px(18.0) };

        let mut bar = div()
            .id(self.id.clone())
            .role(Role::Toolbar)
            .w_full()
            .h(bar_height)
            .px_2()
            .flex()
            .flex_row()
            .items_center()
            .gap_1();

        if self.glass {
            let glass = theme.glass_surface(GlassSurfaceKind::Popover);
            bar = bar
                .rounded(px(glass.radius))
                .border_1()
                .border_color(glass.border)
                .bg(glass.background)
                .shadow(glass.shadows);
        } else {
            bar = bar
                .rounded(px(theme.radius.lg))
                .border_1()
                .border_color(theme.neutral.border)
                .bg(theme.neutral.card);
        }

        for item in self.items {
            match item {
                ToolbarItem::Separator => {
                    bar = bar.child(
                        div()
                            .mx_1()
                            .w(px(1.0))
                            .h(sep_height)
                            .bg(theme.neutral.divider),
                    );
                }
                ToolbarItem::Spacer => {
                    bar = bar.child(div().flex_1());
                }
                ToolbarItem::Custom(el) => {
                    bar = bar.child(el);
                }
                ToolbarItem::Button(btn) => {
                    let fg = if btn.disabled {
                        theme.neutral.text_disabled
                    } else if btn.active {
                        theme.primary.base
                    } else {
                        theme.neutral.text_1
                    };
                    let icon_only = btn.icon.is_some() && btn.label.is_none();
                    let mut el = div()
                        .id(btn.id.clone())
                        .role(Role::Button)
                        .h(btn_height)
                        .when(icon_only, |s| s.w(btn_height))
                        .when(!icon_only, |s| s.px_2p5())
                        .rounded(px(theme.radius.md))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .text_size(px(theme.font_size.sm))
                        .text_color(fg)
                        .when(btn.active && !btn.disabled, |s| {
                            s.bg(theme.primary.base.opacity(0.14))
                                .border_1()
                                .border_color(theme.primary.base.opacity(0.35))
                        });

                    if !btn.disabled {
                        el = el.cursor_pointer().hover(|s| s.bg(theme.neutral.hover));
                        if let Some(on_click) = btn.on_click {
                            el = el.on_click(move |event, window, cx| {
                                if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                                {
                                    on_click(window, cx);
                                }
                            });
                        }
                    } else {
                        el = el.cursor_not_allowed();
                    }

                    if let Some(icon) = btn.icon {
                        el = el.child(Icon::new(icon).size(icon_size).color(fg));
                    }
                    if let Some(label) = btn.label {
                        el = el.child(div().whitespace_nowrap().child(label));
                    }
                    bar = bar.child(el);
                }
            }
        }

        bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::VisualTestContext;

    #[test]
    fn toolbar_renders_card_and_glass_variants_in_light_and_dark() {
        struct Surface {
            glass: bool,
        }
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Toolbar::new()
                    .id("test-toolbar")
                    .glass(self.glass)
                    .button(ToolbarButton::new("bold").icon(IconName::Bold).active(true))
                    .button(ToolbarButton::new("italic").icon(IconName::Italic))
                    .separator()
                    .button(
                        ToolbarButton::new("save")
                            .icon(IconName::Save)
                            .label("Save"),
                    )
                    .spacer()
                    .button(
                        ToolbarButton::new("locked")
                            .icon(IconName::Lock)
                            .disabled(true),
                    )
            }
        }

        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            for glass in [false, true] {
                let mut app = gpui::TestAppContext::single();
                app.update(|cx| liora_core::init_liora(cx, theme.clone()));
                let handle = app.add_window(|_, _| Surface { glass });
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
