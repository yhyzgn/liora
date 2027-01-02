//! Radio Group module.
//!
//! This public module implements the Liora radio group control for single-choice option sets. It keeps the reusable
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
    AnyElement, App, Context, FocusHandle, Focusable, Hsla, KeyBinding, MouseButton, Pixels,
    Render, Rgba, SharedString, Window, prelude::*, px,
};
use liora_core::Config;
use std::rc::Rc;

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Hsla {
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
    .into()
}

gpui::actions!(
    radio_group,
    [
        #[doc = "Keyboard action that moves radio-group focus to the previous option."]
        RadioGroupUp,
        #[doc = "Keyboard action that moves radio-group focus to the next option."]
        RadioGroupDown
    ]
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control radio group layout behavior.
pub enum RadioGroupLayout {
    #[default]
    /// Lays out content in the vertical direction.
    Vertical,
    /// Lays out content in the horizontal direction.
    Horizontal,
    /// Uses button rendering for `RadioGroupLayout`.
    Button,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control radio group size behavior.
pub enum RadioGroupSize {
    /// Uses expanded sizing metrics.
    Large,
    #[default]
    /// Uses the default neutral treatment.
    Default,
    /// Uses compact sizing metrics.
    Small,
}

impl RadioGroupSize {
    fn height(self) -> Pixels {
        match self {
            RadioGroupSize::Large => px(38.0),
            RadioGroupSize::Default => px(32.0),
            RadioGroupSize::Small => px(24.0),
        }
    }

    fn padding_x(self) -> Pixels {
        match self {
            RadioGroupSize::Large => px(18.0),
            RadioGroupSize::Default => px(14.0),
            RadioGroupSize::Small => px(10.0),
        }
    }

    fn text_size(self, theme: &liora_theme::Theme) -> Pixels {
        match self {
            RadioGroupSize::Large => px(theme.font_size.md),
            RadioGroupSize::Default => px(theme.font_size.md),
            RadioGroupSize::Small => px(theme.font_size.sm),
        }
    }
}

#[derive(Clone, Debug, Default)]
/// Fluent native GPUI component for rendering Liora radio option style.
pub struct RadioOptionStyle {
    /// Base background color used in the normal state.
    pub bg: Option<Hsla>,
    /// Background color for the selected state.
    pub selected_bg: Option<Hsla>,
    /// Background color used while the control is hovered.
    pub hover_bg: Option<Hsla>,
    /// Foreground text color for the normal state.
    pub text_color: Option<Hsla>,
    /// Foreground text color for the selected state.
    pub selected_text_color: Option<Hsla>,
    /// Border color for the normal state.
    pub border_color: Option<Hsla>,
    /// Border color for the selected state.
    pub selected_border_color: Option<Hsla>,
    /// Corner radius applied to the rendered control.
    pub radius: Option<Pixels>,
    /// Horizontal padding applied inside the control.
    pub padding_x: Option<Pixels>,
    /// Vertical padding applied inside the control.
    pub padding_y: Option<Pixels>,
    /// Gap between adjacent child elements.
    pub gap: Option<Pixels>,
    /// Whether the selection indicator is rendered.
    pub show_indicator: Option<bool>,
    /// Whether a selected-state icon is rendered.
    pub show_selected_icon: Option<bool>,
}

impl RadioOptionStyle {
    /// Creates `RadioOptionStyle` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the bg used by the rendered component.
    pub fn bg(mut self, color: Hsla) -> Self {
        self.bg = Some(color);
        self
    }

    /// Sets the background color used by selected options.
    pub fn selected_bg(mut self, color: Hsla) -> Self {
        self.selected_bg = Some(color);
        self
    }

    /// Sets the background color shown while an option is hovered.
    pub fn hover_bg(mut self, color: Hsla) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Applies the foreground text color.
    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Sets the foreground color used by selected options.
    pub fn selected_text_color(mut self, color: Hsla) -> Self {
        self.selected_text_color = Some(color);
        self
    }

    /// Sets the default border color.
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Sets the selected-state border color.
    pub fn selected_border_color(mut self, color: Hsla) -> Self {
        self.selected_border_color = Some(color);
        self
    }

    /// Sets the corner radius used by the rendered frame.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Sets radius using raw pixel units.
    pub fn radius_px(self, radius: f32) -> Self {
        self.radius(px(radius))
    }

    /// Sets radius using design-system unit values.
    pub fn radius_units(self, radius: f32) -> Self {
        self.radius_px(radius)
    }

    /// Sets inner padding on all sides of the component.
    pub fn padding(mut self, x: impl Into<Pixels>, y: impl Into<Pixels>) -> Self {
        self.padding_x = Some(x.into());
        self.padding_y = Some(y.into());
        self
    }

    /// Sets padding using raw pixel units.
    pub fn padding_px(self, x: f32, y: f32) -> Self {
        self.padding(px(x), px(y))
    }

    /// Sets padding using design-system unit values.
    pub fn padding_units(self, x: f32, y: f32) -> Self {
        self.padding_px(x, y)
    }

    /// Sets the spacing between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = Some(gap.into());
        self
    }

    /// Sets gap using raw pixel units.
    pub fn gap_px(self, gap: f32) -> Self {
        self.gap(px(gap))
    }

    /// Sets gap using design-system unit values.
    pub fn gap_units(self, gap: f32) -> Self {
        self.gap_px(gap)
    }

    /// Configures whether indicator is visible in the rendered component.
    pub fn show_indicator(mut self, show: bool) -> Self {
        self.show_indicator = Some(show);
        self
    }

    /// Configures whether selected icon is visible in the rendered component.
    pub fn show_selected_icon(mut self, show: bool) -> Self {
        self.show_selected_icon = Some(show);
        self
    }
}

/// Fluent native GPUI component for rendering Liora radio group.
pub struct RadioGroup {
    selected: usize,
    disabled: bool,
    options: Vec<SharedString>,
    layout: RadioGroupLayout,
    size: RadioGroupSize,
    stretch: bool,
    option_style: Option<RadioOptionStyle>,
    option_renderer: Option<Box<dyn Fn(RadioOptionRenderContext) -> AnyElement + 'static>>,
    focus_handle: FocusHandle,
    on_change: Option<Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>>,
}

#[derive(Clone, Debug)]
/// Fluent native GPUI component for rendering Liora radio option render context.
pub struct RadioOptionRenderContext {
    /// Stable item index used by render callbacks and keyboard navigation.
    pub index: usize,
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Whether the item is currently selected.
    pub selected: bool,
    /// Whether user interaction is disabled for this item.
    pub disabled: bool,
    /// Whether this radio option currently owns keyboard focus.
    pub focused: bool,
}

impl RadioGroup {
    /// Creates `RadioGroup` with default theme-driven styling and no optional callbacks attached.
    /// Clamps an out-of-range index to the final option; an empty group remains unselected.
    pub fn new(
        options: Vec<impl Into<SharedString>>,
        selected: usize,
        cx: &mut Context<Self>,
    ) -> Self {
        let options: Vec<SharedString> = options.into_iter().map(Into::into).collect();
        let selected = selected.min(options.len().saturating_sub(1));
        Self {
            selected,
            disabled: false,
            options,
            layout: RadioGroupLayout::Vertical,
            size: RadioGroupSize::Default,
            stretch: false,
            option_style: None,
            option_renderer: None,
            focus_handle: cx.focus_handle().tab_stop(true),
            on_change: None,
        }
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.focus_handle = self.focus_handle.tab_stop(!d);
        self
    }

    /// Selects the layout used by the component.
    pub fn layout(mut self, layout: RadioGroupLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Uses vertical orientation or gradient direction.
    pub fn vertical(mut self) -> Self {
        self.layout = RadioGroupLayout::Vertical;
        self
    }

    /// Uses horizontal orientation or gradient direction.
    pub fn horizontal(mut self) -> Self {
        self.layout = RadioGroupLayout::Horizontal;
        self
    }

    /// Adds the supplied button to the component.
    pub fn button(mut self) -> Self {
        self.layout = RadioGroupLayout::Button;
        self
    }

    /// Sets an explicit icon size while preserving the default color behavior.
    pub fn size(mut self, size: RadioGroupSize) -> Self {
        self.size = size;
        self
    }

    /// Uses the large size preset.
    pub fn large(mut self) -> Self {
        self.size = RadioGroupSize::Large;
        self
    }

    /// Uses the compact size preset.
    pub fn small(mut self) -> Self {
        self.size = RadioGroupSize::Small;
        self
    }

    /// Lets items stretch to fill the available cross-axis space.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// Makes the component occupy the available inline width.
    pub fn block(self, block: bool) -> Self {
        self.stretch(block)
    }

    /// Applies a reusable style preset to rendered options.
    pub fn option_style(mut self, style: RadioOptionStyle) -> Self {
        self.option_style = Some(style);
        self
    }

    /// Performs the option renderer operation used by this component.
    pub fn option_renderer(
        mut self,
        renderer: impl Fn(RadioOptionRenderContext) -> AnyElement + 'static,
    ) -> Self {
        self.option_renderer = Some(Box::new(renderer));
        self
    }

    /// Switches option rendering to card-style controls.
    pub fn card_options(mut self) -> Self {
        self.option_style = Some(
            RadioOptionStyle::new()
                .radius(px(10.0))
                .padding(px(12.0), px(8.0)),
        );
        self
    }

    /// Returns whether stretched is currently true for this value.
    pub fn is_stretched(&self) -> bool {
        self.stretch
    }

    /// Performs the layout kind operation used by this component.
    pub fn layout_kind(&self) -> RadioGroupLayout {
        self.layout
    }

    /// Applies the predefined size kind sizing preset.
    pub fn size_kind(&self) -> RadioGroupSize {
        self.size
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, cb: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::new("up", RadioGroupUp, None),
            KeyBinding::new("down", RadioGroupDown, None),
            KeyBinding::new("left", RadioGroupUp, None),
            KeyBinding::new("right", RadioGroupDown, None),
        ]);
    }

    fn up(&self, _: &RadioGroupUp) -> Option<usize> {
        self.selected.checked_sub(1)
    }

    fn down(&self, _: &RadioGroupDown) -> Option<usize> {
        let next = self.selected + 1;
        (next < self.options.len()).then_some(next)
    }

    fn selection_listener<E>(
        owner: gpui::WeakEntity<Self>,
        target: impl Fn(&Self, &E) -> Option<usize> + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        move |event, window, cx| {
            let Some(group) = owner.upgrade() else {
                return;
            };
            let change = group.update(cx, |this, cx| {
                let idx = target(this, event)?;
                if this.disabled || idx == this.selected {
                    return None;
                }
                this.selected = idx;
                cx.notify();
                this.on_change.clone().map(|callback| (callback, idx))
            });
            // The callback may synchronously read or update this group.
            if let Some((callback, idx)) = change {
                callback(idx, window, cx);
            }
        }
    }

    fn option_click(
        owner: gpui::WeakEntity<Self>,
        idx: usize,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        Self::selection_listener(owner, move |_, event| {
            matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                .then_some(idx)
        })
    }

    fn render_radio_indicator(
        &self,
        checked: bool,
        border: Hsla,
        dot_color: Hsla,
        show_selected_icon: bool,
    ) -> impl IntoElement {
        let mut circle = gpui::div()
            .flex_none()
            .w(px(16.0))
            .h(px(16.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_center();

        if checked && show_selected_icon {
            circle = circle.child(
                gpui::div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(4.0))
                    .bg(dot_color),
            );
        }

        circle
    }

    fn render_option_content(
        &self,
        idx: usize,
        label: SharedString,
        checked: bool,
        focused: bool,
    ) -> AnyElement {
        if let Some(renderer) = &self.option_renderer {
            renderer(RadioOptionRenderContext {
                index: idx,
                label,
                selected: checked,
                disabled: self.disabled,
                focused,
            })
        } else {
            gpui::div().child(label).into_any_element()
        }
    }

    fn render_styled_option(
        &self,
        idx: usize,
        label: SharedString,
        checked: bool,
        focused: bool,
        style: RadioOptionStyle,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let disabled = self.disabled;
        let selected_bg = style
            .selected_bg
            .unwrap_or(theme.primary.base.opacity(0.12));
        let bg = if checked {
            selected_bg
        } else {
            style.bg.unwrap_or(theme.neutral.card)
        };
        let hover_bg = style.hover_bg.unwrap_or(theme.neutral.hover);
        let border = if checked || (focused && checked) {
            style.selected_border_color.unwrap_or(theme.primary.base)
        } else {
            style.border_color.unwrap_or(theme.neutral.border)
        };
        let text_color = if disabled {
            theme.neutral.text_disabled
        } else if checked {
            style.selected_text_color.unwrap_or(theme.primary.base)
        } else {
            style.text_color.unwrap_or(theme.neutral.text_1)
        };
        let show_indicator = style.show_indicator.unwrap_or(true);
        let show_selected_icon = style.show_selected_icon.unwrap_or(true);

        let mut item = gpui::div()
            .id(("liora-radio-group-option", idx))
            .role(gpui::Role::RadioButton)
            .aria_label(label.clone())
            .aria_toggled(checked.into())
            .when(disabled, |item| {
                item.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(style.gap.unwrap_or(px(8.0)))
            .px(style.padding_x.unwrap_or(px(12.0)))
            .py(style.padding_y.unwrap_or(px(8.0)))
            .rounded(style.radius.unwrap_or(px(theme.radius.md)))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_size(self.size.text_size(&theme))
            .text_color(text_color);

        if !disabled {
            item = item.cursor_pointer().hover(move |s| {
                if checked {
                    s.cursor_pointer()
                } else {
                    s.cursor_pointer().bg(hover_bg)
                }
            });
            item = item.on_click(Self::option_click(cx.weak_entity(), idx));
        } else {
            item = item.cursor_not_allowed();
        }

        if show_indicator {
            item = item.child(self.render_radio_indicator(
                checked,
                border,
                theme.primary.base,
                show_selected_icon,
            ));
        }

        item.child(self.render_option_content(idx, label, checked, focused))
    }

    fn render_button_group(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let radius = px(theme.radius.md);
        let height = self.size.height();
        let padding_x = self.size.padding_x();
        let text_size = self.size.text_size(&theme);

        let mut group = gpui::div()
            .id(("liora-radio-group", cx.entity().entity_id()))
            .role(gpui::Role::RadioGroup)
            .flex()
            .items_center()
            .rounded(radius)
            .border_1()
            .border_color(theme.neutral.border)
            .relative()
            .overflow_hidden()
            .when(self.stretch, |s| s.w_full())
            .when(!self.stretch, |s| s.items_start())
            .on_action(Self::selection_listener(cx.weak_entity(), Self::up))
            .on_action(Self::selection_listener(cx.weak_entity(), Self::down));

        if !self.disabled {
            group = group.track_focus(&self.focus_handle).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| window.focus(&this.focus_handle, cx)),
            );
        }

        for (idx, label) in self.options.iter().enumerate() {
            let checked = idx == self.selected;
            let is_first = idx == 0;
            let label = label.clone();
            let style = self.option_style.clone().unwrap_or_default();
            let bg = if checked {
                style.selected_bg.unwrap_or(theme.primary.base)
            } else {
                style.bg.unwrap_or(theme.neutral.card)
            };
            let text_color = if self.disabled {
                theme.neutral.text_disabled
            } else if checked {
                // Compute a WCAG-legible foreground for opaque fills such as dark-mode primary green.
                style
                    .selected_text_color
                    .unwrap_or_else(|| crate::filled_foreground_or(bg, theme.neutral.inverted))
            } else {
                style.text_color.unwrap_or(theme.neutral.text_1)
            };
            let mut item = gpui::div()
                .id(("liora-radio-group-option", idx))
                .role(gpui::Role::RadioButton)
                .aria_label(label.clone())
                .aria_toggled(checked.into())
                .when(self.disabled, |item| {
                    item.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
                })
                .h(height)
                .px(style.padding_x.unwrap_or(padding_x))
                .flex()
                .items_center()
                .justify_center()
                .when(self.stretch, |s| s.flex_1())
                .gap(style.gap.unwrap_or(px(8.0)))
                .bg(bg)
                .text_size(text_size)
                .text_color(text_color);

            if checked && style.show_selected_icon.unwrap_or(false) {
                item = item.child(
                    gpui::div()
                        .w(px(7.0))
                        .h(px(7.0))
                        .rounded(px(4.0))
                        .bg(text_color),
                );
            }
            item = item.child(self.render_option_content(idx, label, checked, false));

            if !is_first {
                item = item
                    .border_l_1()
                    .border_color(style.border_color.unwrap_or(theme.neutral.border));
            }
            if !self.disabled {
                let hover_bg = style.hover_bg.unwrap_or(theme.neutral.hover);
                item = item.cursor_pointer().hover(move |s| {
                    if checked {
                        s.cursor_pointer()
                    } else {
                        s.cursor_pointer().bg(hover_bg)
                    }
                });
                item = item.on_click(Self::option_click(cx.weak_entity(), idx));
            } else {
                item = item.cursor_not_allowed();
            }
            group = group.child(item);
        }

        // The rounded button strip clips descendants, so keep its outline inside the clip.
        group.when(
            !self.disabled && crate::keyboard_focus_visible(&self.focus_handle, window),
            |group| group.child(group_outline(theme.primary.base, radius, px(0.))),
        )
    }
}

// A transparent center keeps the selection visible even when a group spans the whole row.
fn group_outline(color: Hsla, radius: Pixels, inset: Pixels) -> gpui::Div {
    gpui::div()
        .absolute()
        .inset(inset)
        .rounded(radius)
        .border_2()
        .border_color(color)
}

impl Focusable for RadioGroup {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RadioGroup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.layout == RadioGroupLayout::Button {
            return self.render_button_group(window, cx).into_any_element();
        }

        let theme = cx.global::<Config>().theme.clone();
        let focused = self.focus_handle.is_focused(window);
        let option_style = self.option_style.clone();
        let sz = 16.0;
        let inner_sz = 8.0;

        let mut col = gpui::div()
            .id(("liora-radio-group", cx.entity().entity_id()))
            .role(gpui::Role::RadioGroup)
            .relative()
            .flex()
            .when(self.layout == RadioGroupLayout::Vertical, |s| {
                s.flex_col().gap_2()
            })
            .when(self.layout == RadioGroupLayout::Horizontal, |s| {
                s.flex_row().gap_4().items_center()
            })
            .on_action(Self::selection_listener(cx.weak_entity(), Self::up))
            .on_action(Self::selection_listener(cx.weak_entity(), Self::down));

        if !self.disabled {
            col = col.track_focus(&self.focus_handle).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| window.focus(&this.focus_handle, cx)),
            );
        }
        for (idx, label) in self.options.iter().enumerate() {
            let checked = idx == self.selected;
            if let Some(style) = option_style.clone() {
                col = col.child(self.render_styled_option(
                    idx,
                    label.clone(),
                    checked,
                    focused,
                    style,
                    cx,
                ));
                continue;
            }

            if self.option_renderer.is_some() {
                col = col.child(self.render_styled_option(
                    idx,
                    label.clone(),
                    checked,
                    focused,
                    RadioOptionStyle::default(),
                    cx,
                ));
                continue;
            }

            let (border_color, dot_color) = if self.disabled {
                (theme.neutral.border, theme.neutral.text_disabled)
            } else if checked {
                (theme.primary.base, theme.primary.base)
            } else {
                (theme.neutral.border, rgba(0, 0, 0, 0.0))
            };

            let label_text = label.clone();
            let mut row = gpui::div()
                .id(("liora-radio-group-option", idx))
                .role(gpui::Role::RadioButton)
                .aria_label(label.clone())
                .aria_toggled(checked.into())
                .when(self.disabled, |row| {
                    row.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
                })
                .flex()
                .flex_row()
                .items_center()
                .gap_2();
            if !self.disabled {
                row = row.cursor_pointer();
            } else {
                row = row.cursor_not_allowed();
            }

            let circle = gpui::div()
                .flex_none()
                .w(px(sz))
                .h(px(sz))
                .rounded(px(sz / 2.0))
                .border_1()
                .border_color(border_color)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    gpui::div()
                        .w(px(inner_sz))
                        .h(px(inner_sz))
                        .rounded(px(inner_sz / 2.0))
                        .bg(dot_color),
                );

            row = row.child(circle);
            row = row.child(
                gpui::div()
                    .text_size(px(theme.font_size.md))
                    .text_color(theme.neutral.text_1)
                    .child(label_text),
            );

            if !self.disabled {
                row = row.on_click(Self::option_click(cx.weak_entity(), idx));
            }

            col = col.child(row);
        }

        col.when(
            !self.disabled && crate::keyboard_focus_visible(&self.focus_handle, window),
            |col| {
                col.child(group_outline(
                    theme.primary.base,
                    px(theme.radius.md),
                    px(-3.),
                ))
            },
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn radio_option_style_supports_layout_and_selected_style() {
        let style = RadioOptionStyle::new()
            .selected_bg(gpui::blue())
            .selected_text_color(gpui::white())
            .padding(px(14.0), px(10.0))
            .radius(px(12.0))
            .show_indicator(false);

        assert_eq!(style.selected_bg, Some(gpui::blue()));
        assert_eq!(style.padding_x, Some(px(14.0)));
        assert_eq!(style.show_indicator, Some(false));
    }

    fn assert_option_pointer_contract(
        variant: u8,
        disabled: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{AppContext, Entity, Modifiers, VisualTestContext, point};

        struct Surface(Entity<RadioGroup>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div().w_full().h_full().p_4().child(self.0.clone())
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let group = app.new(|cx| {
            let owner = cx.weak_entity();
            let mut group = RadioGroup::new(vec!["First", "Second", "Third"], 1, cx).on_change(
                move |selected, window, cx| {
                    let group = owner
                        .upgrade()
                        .expect("the mounted RadioGroup must be alive");
                    assert!(group.read(cx).focus_handle(cx).is_focused(window));
                    observed.borrow_mut().push(selected);
                },
            );
            match variant {
                1 => group = group.horizontal().option_style(RadioOptionStyle::new()),
                2 => group = group.button(),
                3 => {
                    group = group.horizontal().option_renderer(|option| {
                        let selector = match option.index {
                            0 => "radio-first",
                            1 => "radio-second",
                            _ => "radio-third",
                        };
                        gpui::div()
                            .debug_selector(move || selector.into())
                            .w(px(72.0))
                            .h(px(22.0))
                            .child(option.label)
                            .into_any_element()
                    });
                }
                _ => {}
            }
            group.disabled(disabled)
        });
        let retained = group.clone();
        let handle = app.add_window(move |_, _| Surface(retained));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let (first, second) = if variant == 0 {
            (point(px(24.0), px(24.0)), point(px(24.0), px(48.0)))
        } else if variant == 3 {
            (
                window
                    .debug_bounds("radio-first")
                    .ok_or("painted first custom radio content")?
                    .center(),
                window
                    .debug_bounds("radio-second")
                    .ok_or("painted second custom radio content")?
                    .center(),
            )
        } else {
            (point(px(24.0), px(24.0)), point(px(120.0), px(24.0)))
        };
        let outside = point(px(700.0), px(240.0));

        window.simulate_mouse_down(outside, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(first, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        group.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        assert!(
            changes.borrow().is_empty(),
            "variant {variant}: outside press"
        );

        window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        group.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        assert!(
            changes.borrow().is_empty(),
            "variant {variant}: outside release"
        );

        window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(second, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(second, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        group.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        assert!(
            changes.borrow().is_empty(),
            "variant {variant}: crossed options"
        );

        window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(first, MouseButton::Right, Modifiers::none());
        draw(&mut window);
        group.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        assert!(
            changes.borrow().is_empty(),
            "variant {variant}: non-primary release"
        );

        window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        let expected = if disabled { 1 } else { 0 };
        group.read_with(&app, |group, _| assert_eq!(group.selected, expected));
        assert_eq!(
            *changes.borrow(),
            if disabled { vec![] } else { vec![0] },
            "variant {variant}: matching click invokes its callback once"
        );
        if !disabled {
            let focus = group.read_with(&app, |group, cx| group.focus_handle(cx));
            window.update(|window, _| assert!(focus.is_focused(window)));
            window.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            window.simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
            draw(&mut window);
            group.read_with(&app, |group, _| assert_eq!(group.selected, 0));
            assert_eq!(*changes.borrow(), [0], "variant {variant}: repeated click");
            // The entire group has one keyboard stop, including custom and button layouts.
            let has_outline = |window: &mut VisualTestContext| {
                window.update(|window, cx| {
                    window.painted_quads().iter().any(|quad| {
                        quad.border_widths.top.0 == 2. * window.scale_factor()
                            && quad.border_color == cx.global::<Config>().theme.primary.base
                            && quad.background.is_transparent()
                    })
                })
            };
            assert!(!has_outline(&mut window));
            press(&mut window, "right");
            assert!(
                has_outline(&mut window),
                "missing outline in variant {variant}"
            );
            group.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        }
        app.quit();
        Ok(())
    }

    fn draw(window: &mut gpui::VisualTestContext) {
        window.update(|window, cx| window.draw(cx));
    }

    fn press(window: &mut gpui::VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
    }

    #[test]
    fn radio_group_pointer_requires_matching_press_in_all_render_modes()
    -> Result<(), Box<dyn std::error::Error>> {
        for variant in 0..4 {
            assert_option_pointer_contract(variant, false)?;
        }
        Ok(())
    }

    #[test]
    fn disabled_radio_group_variants_ignore_pointer_input() -> Result<(), Box<dyn std::error::Error>>
    {
        for variant in 0..4 {
            assert_option_pointer_contract(variant, true)?;
        }
        Ok(())
    }

    #[test]
    fn radio_group_has_one_tab_stop_and_preserves_arrow_boundaries() {
        for variant in 0..4 {
            use gpui::{AppContext, Entity, FocusHandle, VisualTestContext};

            struct Stop {
                id: &'static str,
                focus_handle: FocusHandle,
            }
            impl Stop {
                fn new(id: &'static str, cx: &mut Context<Self>) -> Self {
                    Self {
                        id,
                        focus_handle: cx.focus_handle().tab_stop(true),
                    }
                }
            }
            impl Focusable for Stop {
                fn focus_handle(&self, _cx: &App) -> FocusHandle {
                    self.focus_handle.clone()
                }
            }
            impl Render for Stop {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    gpui::div()
                        .id(self.id)
                        .track_focus(&self.focus_handle)
                        .w(px(40.0))
                        .h(px(24.0))
                }
            }
            struct Surface {
                before: Entity<Stop>,
                group: Entity<RadioGroup>,
                disabled: Entity<RadioGroup>,
                after: Entity<Stop>,
            }
            impl Render for Surface {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    gpui::div()
                        .id("radio-group-test-parent")
                        .on_key_down(|event, window, cx| {
                            let modifiers = event.keystroke.modifiers;
                            if event.keystroke.key == "tab"
                                && !modifiers.control
                                && !modifiers.alt
                                && !modifiers.platform
                                && !modifiers.function
                            {
                                if modifiers.shift {
                                    window.focus_prev(cx);
                                } else {
                                    window.focus_next(cx);
                                }
                                cx.stop_propagation();
                            }
                        })
                        .flex()
                        .gap_4()
                        .child(self.before.clone())
                        .child(self.group.clone())
                        .child(self.disabled.clone())
                        .child(self.after.clone())
                }
            }

            let mut app = gpui::TestAppContext::single();
            app.update(crate::init_liora);
            let changes = Rc::new(RefCell::new(Vec::new()));
            let observed = changes.clone();
            let handle = app.add_window(move |_, cx| Surface {
                before: cx.new(|cx| Stop::new("radio-group-before", cx)),
                group: cx.new(|cx| {
                    let owner = cx.weak_entity();
                    let expected_layout = if variant == 1 {
                        RadioGroupLayout::Button
                    } else {
                        RadioGroupLayout::Vertical
                    };
                    let group = RadioGroup::new(vec!["A", "B", "C"], 1, cx).on_change(
                        move |selected, window, cx| {
                            let group = owner
                                .upgrade()
                                .expect("the mounted RadioGroup must be alive");
                            let group = group.read(cx);
                            assert!(group.focus_handle(cx).is_focused(window));
                            assert_eq!(group.layout_kind(), expected_layout);
                            observed.borrow_mut().push(selected);
                        },
                    );
                    match variant {
                        1 => group.button(),
                        2 => group.option_style(RadioOptionStyle::new()),
                        3 => group.option_renderer(|option| {
                            gpui::div().child(option.label).into_any_element()
                        }),
                        _ => group,
                    }
                }),
                disabled: cx.new(|cx| {
                    let group =
                        RadioGroup::new(vec!["Disabled A", "Disabled B"], 0, cx).disabled(true);
                    match variant {
                        1 => group.button(),
                        2 => group.option_style(RadioOptionStyle::new()),
                        3 => group.option_renderer(|option| {
                            gpui::div().child(option.label).into_any_element()
                        }),
                        _ => group,
                    }
                }),
                after: cx.new(|cx| Stop::new("radio-group-after", cx)),
            });
            let root = handle.root(&mut app).unwrap();
            let (before, group, disabled, after) = root.read_with(&app, |surface, _| {
                (
                    surface.before.clone(),
                    surface.group.clone(),
                    surface.disabled.clone(),
                    surface.after.clone(),
                )
            });
            let before_focus = before.read_with(&app, |stop, cx| stop.focus_handle(cx));
            let group_focus = group.read_with(&app, |group, cx| group.focus_handle(cx));
            let disabled_focus = disabled.read_with(&app, |group, cx| group.focus_handle(cx));
            let after_focus = after.read_with(&app, |stop, cx| stop.focus_handle(cx));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            draw(&mut window);
            window.update(|window, cx| window.focus(&before_focus, cx));
            draw(&mut window);
            press(&mut window, "tab");
            window.update(|window, _| {
                assert!(group_focus.is_focused(window));
                assert!(!disabled_focus.is_focused(window));
            });
            press(&mut window, "right");
            press(&mut window, "left");
            press(&mut window, "up");
            press(&mut window, "up");
            group.read_with(&app, |group, _| assert_eq!(group.selected, 0));
            assert_eq!(*changes.borrow(), [2, 1, 0]);
            press(&mut window, "tab");
            window.update(|window, _| {
                assert!(!group_focus.is_focused(window));
                assert!(!disabled_focus.is_focused(window));
                assert!(after_focus.is_focused(window));
            });
            press(&mut window, "shift-tab");
            window.update(|window, _| assert!(group_focus.is_focused(window)));
            press(&mut window, "shift-tab");
            window.update(|window, _| assert!(before_focus.is_focused(window)));
            app.quit();
        }
    }
    #[test]
    fn radio_group_forward_arrows_do_not_wrap_after_the_last_option() {
        use gpui::{AppContext, Entity, VisualTestContext};

        struct Surface(Entity<RadioGroup>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div().child(self.0.clone())
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            Surface(cx.new(|cx| {
                RadioGroup::new(vec!["First", "Last"], 1, cx)
                    .on_change(move |selected, _, _| observed.borrow_mut().push(selected))
            }))
        });
        let root = handle.root(&mut app).unwrap();
        let group = root.read_with(&app, |surface, _| surface.0.clone());
        let focus = group.read_with(&app, |group, cx| group.focus_handle(cx));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        window.update(|window, cx| window.focus(&focus, cx));
        draw(&mut window);

        press(&mut window, "down");
        press(&mut window, "right");
        group.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        assert!(changes.borrow().is_empty());
        app.quit();
    }

    #[test]
    fn radio_group_clamps_invalid_selection_and_empty_groups_ignore_arrows() {
        use gpui::{AppContext, Entity, VisualTestContext};

        struct Surface {
            bounded: Entity<RadioGroup>,
            empty: Entity<RadioGroup>,
        }
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div()
                    .flex()
                    .gap_4()
                    .child(self.bounded.clone())
                    .child(self.empty.clone())
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let bounded_changes = Rc::new(RefCell::new(Vec::new()));
        let empty_changes = Rc::new(RefCell::new(Vec::new()));
        let bounded_observed = bounded_changes.clone();
        let empty_observed = empty_changes.clone();
        let handle = app.add_window(move |_, cx| Surface {
            bounded: cx.new(|cx| {
                RadioGroup::new(vec!["A", "B"], usize::MAX, cx)
                    .on_change(move |selected, _, _| bounded_observed.borrow_mut().push(selected))
            }),
            empty: cx.new(|cx| {
                RadioGroup::new(Vec::<&str>::new(), usize::MAX, cx)
                    .on_change(move |selected, _, _| empty_observed.borrow_mut().push(selected))
            }),
        });
        let root = handle.root(&mut app).unwrap();
        let (bounded, empty) = root.read_with(&app, |surface, _| {
            (surface.bounded.clone(), surface.empty.clone())
        });
        let bounded_focus = bounded.read_with(&app, |group, cx| group.focus_handle(cx));
        let empty_focus = empty.read_with(&app, |group, cx| group.focus_handle(cx));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        bounded.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        empty.read_with(&app, |group, _| assert_eq!(group.selected, 0));

        window.update(|window, cx| window.focus(&bounded_focus, cx));
        draw(&mut window);
        window.update(|window, _| assert!(bounded_focus.is_focused(window)));
        press(&mut window, "right");
        press(&mut window, "left");
        press(&mut window, "up");
        press(&mut window, "right");
        bounded.read_with(&app, |group, _| assert_eq!(group.selected, 1));
        assert_eq!(*bounded_changes.borrow(), [0, 1]);

        window.update(|window, cx| window.focus(&empty_focus, cx));
        draw(&mut window);
        window.update(|window, _| assert!(empty_focus.is_focused(window)));
        press(&mut window, "right");
        press(&mut window, "down");
        press(&mut window, "left");
        press(&mut window, "up");
        empty.read_with(&app, |group, _| assert_eq!(group.selected, 0));
        assert!(empty_changes.borrow().is_empty());
        app.quit();
    }

    #[test]
    fn dark_theme_button_group_uses_high_contrast_foreground_on_primary_fill() {
        let dark = liora_theme::Theme::dark();
        let light = liora_theme::Theme::light();
        // Dark-mode primary (#63E2B7) is bright and requires dark foreground text,
        // while light-mode primary (#107A4A) requires white foreground text.
        assert_eq!(
            crate::filled_foreground_or(dark.primary.base, dark.neutral.inverted),
            gpui::black()
        );
        assert_eq!(
            crate::filled_foreground_or(light.primary.base, light.neutral.inverted),
            gpui::white()
        );
    }
}
