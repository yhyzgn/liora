use gpui::{
    Bounds, Context, Hsla, IntoElement, Modifiers, Quad, Render, ScaledPixels, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px, size,
};
use liora_components::{Button, Card, Row, RowJustify, init_liora};
use liora_core::Config;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

struct StructureSurface;

impl Render for StructureSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(520.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .child(
                div()
                    .w(px(400.0))
                    .debug_selector(|| "card-title".into())
                    .child(
                        Card::new(
                            div()
                                .debug_selector(|| "card-title-body".into())
                                .h(px(24.0))
                                .child("Body"),
                        )
                        .id("card-title-id")
                        .title("Card title")
                        .header(
                            div()
                                .debug_selector(|| "card-title-header".into())
                                .h(px(18.0))
                                .child("Header"),
                        )
                        .footer(
                            div()
                                .debug_selector(|| "card-title-footer".into())
                                .h(px(18.0))
                                .child("Footer"),
                        )
                        .width_lg(),
                    ),
            )
            .child(
                div()
                    .w(px(300.0))
                    .debug_selector(|| "card-header".into())
                    .child(
                        Card::new(
                            div()
                                .debug_selector(|| "card-header-body".into())
                                .h(px(20.0))
                                .child("Body"),
                        )
                        .id("card-header-id")
                        .header(
                            div()
                                .debug_selector(|| "card-header-content".into())
                                .h(px(18.0))
                                .child("Custom header"),
                        )
                        .width_md()
                        .no_shadow(),
                    ),
            )
            .child(
                div()
                    .w(px(480.0))
                    .debug_selector(|| "card-full-width".into())
                    .child(
                        Card::new(
                            div()
                                .debug_selector(|| "card-full-width-body".into())
                                .h(px(20.0))
                                .child("Body"),
                        )
                        .id("card-full-width-id")
                        .width(px(200.0))
                        .full_width()
                        .no_shadow(),
                    ),
            )
            .child(
                div()
                    .w(px(480.0))
                    .debug_selector(|| "card-width-last".into())
                    .child(
                        Card::new(
                            div()
                                .debug_selector(|| "card-width-last-body".into())
                                .h(px(20.0))
                                .child("Body"),
                        )
                        .id("card-width-last-id")
                        .full_width()
                        .width(px(240.0))
                        .no_shadow(),
                    ),
            )
    }
}

struct HoverAndFooterSurface {
    activations: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for HoverAndFooterSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cancel = self.activations.clone();
        let save = self.activations.clone();
        div()
            .flex()
            .items_start()
            .gap_4()
            .p_4()
            .child(
                div()
                    .w(px(240.0))
                    .debug_selector(|| "card-plain".into())
                    .child(
                        Card::new(
                            div()
                                .debug_selector(|| "card-plain-body".into())
                                .h(px(24.0))
                                .child("Plain"),
                        )
                        .id("card-plain-id")
                        .width(px(240.0))
                        .no_shadow(),
                    ),
            )
            .child(
                div()
                    .w(px(240.0))
                    .debug_selector(|| "card-hoverable".into())
                    .child(
                        Card::new(
                            div()
                                .debug_selector(|| "card-hoverable-body".into())
                                .h(px(24.0))
                                .child("Hoverable"),
                        )
                        .id("card-hoverable-id")
                        .width(px(240.0))
                        .hoverable()
                        .footer(
                            Row::new()
                                .justify(RowJustify::End)
                                .child(
                                    div()
                                        .flex()
                                        .debug_selector(|| "card-footer-cancel".into())
                                        .child(
                                            Button::new("Cancel")
                                                .small()
                                                .id("card-cancel")
                                                .on_click(move |_, _, _| {
                                                    cancel.borrow_mut().push("cancel");
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .debug_selector(|| "card-footer-save".into())
                                        .child(
                                            Button::new("Save")
                                                .small()
                                                .primary()
                                                .id("card-save")
                                                .on_click(move |_, _, _| {
                                                    save.borrow_mut().push("save");
                                                }),
                                        ),
                                ),
                        ),
                    ),
            )
    }
}

fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        (window.scale_factor(), window.painted_quads())
    })
}

fn required_bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Bounds<gpui::Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing measured bounds: {selector}").into())
}

fn assert_card_background(
    quads: &[Quad],
    bounds: Bounds<ScaledPixels>,
    theme: &liora_theme::Theme,
    label: &str,
) {
    assert!(
        quads.iter().any(|quad| {
            quad.bounds == bounds && quad.background.as_solid() == Some(theme.neutral.card)
        }),
        "{label} must paint the card background at its measured bounds"
    );
}

fn assert_card_border(
    quads: &[Quad],
    bounds: Bounds<ScaledPixels>,
    scale: f32,
    theme: &liora_theme::Theme,
    color: Hsla,
    label: &str,
) -> Result<(), Box<dyn Error>> {
    let border_width = px(1.0).scale(scale);
    let radius = px(theme.radius.md).scale(scale);
    assert!(
        quads.iter().any(|quad| {
            quad.bounds == bounds
                && quad.border_color == color
                && quad.border_widths.top == border_width
                && quad.border_widths.right == border_width
                && quad.border_widths.bottom == border_width
                && quad.border_widths.left == border_width
                && quad.corner_radii.top_left == radius
                && quad.corner_radii.top_right == radius
                && quad.corner_radii.bottom_right == radius
                && quad.corner_radii.bottom_left == radius
        }),
        "{label} must paint its rounded border at its measured bounds"
    );
    Ok(())
}

fn press(window: &mut VisualTestContext, key: &str) -> TestResult {
    window.simulate_keystrokes(key);
    let parsed = window
        .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
        .map_err(|error| format!("invalid keystroke {key}: {error:?}"))?;
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: parsed }),
            cx,
        );
        window.draw(cx).clear(cx);
    });
    Ok(())
}

#[test]
fn renders_title_header_body_footer_geometry_and_width_variants() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let theme = app.read(|cx| cx.global::<Config>().theme.clone());
    let handle = app.open_window(size(px(600.0), px(700.0)), |_, _| StructureSurface);
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let (scale, quads) = draw(&mut window);

    let title_bounds = required_bounds(&mut window, "card-title")?.scale(scale);
    assert_eq!(title_bounds.size.width, px(400.0).scale(scale));
    assert_card_background(&quads, title_bounds, &theme, "title card");
    assert_card_border(
        &quads,
        title_bounds,
        scale,
        &theme,
        theme.neutral.border,
        "title card",
    )?;
    assert!(
        window.debug_bounds("card-title-header").is_none(),
        "title must take precedence over header"
    );
    let title_body = required_bounds(&mut window, "card-title-body")?.scale(scale);
    let title_footer = required_bounds(&mut window, "card-title-footer")?.scale(scale);
    let padding = px(16.0).scale(scale);
    let root_border = px(1.0).scale(scale);
    assert_eq!(
        title_body.left(),
        title_bounds.left() + root_border + padding
    );
    assert_eq!(
        title_body.right(),
        title_bounds.right() - root_border - padding
    );
    assert_eq!(title_body.size.height, px(24.0).scale(scale));
    let header_line = quads
        .iter()
        .find(|quad| {
            title_bounds.contains(&quad.bounds.center())
                && quad.bounds.left() == title_bounds.left() + root_border
                && quad.bounds.right() == title_bounds.right() - root_border
                && quad.border_color == theme.neutral.border
                && quad.border_widths.top == px(0.0).scale(scale)
                && quad.border_widths.bottom == root_border
                && quad.border_widths.left == px(0.0).scale(scale)
                && quad.border_widths.right == px(0.0).scale(scale)
        })
        .ok_or("title card must paint its header separator")?;
    assert!(header_line.bounds.size.height > px(32.0).scale(scale));
    assert_eq!(title_body.top(), header_line.bounds.bottom() + padding);
    assert_eq!(title_footer.left(), title_body.left());
    assert_eq!(title_footer.right(), title_body.right());
    assert_eq!(title_footer.size.height, px(18.0).scale(scale));
    let footer_background = quads
        .iter()
        .find(|quad| {
            title_bounds.contains(&quad.bounds.center())
                && quad.background.as_solid() == Some(theme.neutral.hover)
        })
        .ok_or("title card must paint its footer background")?;
    assert_eq!(
        footer_background.bounds.left(),
        title_bounds.left() + root_border
    );
    assert_eq!(
        footer_background.bounds.right(),
        title_bounds.right() - root_border
    );
    assert_eq!(
        footer_background.bounds.bottom(),
        title_bounds.bottom() - root_border
    );
    assert_eq!(
        footer_background.bounds.top(),
        title_body.bottom() + padding
    );
    assert_eq!(
        title_footer.bottom(),
        footer_background.bounds.bottom() - padding
    );

    let header_bounds = required_bounds(&mut window, "card-header")?.scale(scale);
    assert_eq!(header_bounds.size.width, px(300.0).scale(scale));
    assert_card_background(&quads, header_bounds, &theme, "header card");
    assert_card_border(
        &quads,
        header_bounds,
        scale,
        &theme,
        theme.neutral.border,
        "header card",
    )?;
    let header_content = required_bounds(&mut window, "card-header-content")?.scale(scale);
    let header_body = required_bounds(&mut window, "card-header-body")?.scale(scale);
    assert_eq!(
        header_content.top(),
        header_bounds.top() + root_border + padding
    );
    assert_eq!(
        header_content.left(),
        header_bounds.left() + root_border + padding
    );
    assert_eq!(header_content.size.height, px(18.0).scale(scale));
    assert_eq!(
        header_body.top(),
        header_content.bottom() + padding + root_border + padding
    );
    assert!(
        !quads.iter().any(|quad| {
            header_bounds.contains(&quad.bounds.center())
                && quad.background.as_solid() == Some(theme.neutral.hover)
        }),
        "header-only card without footer must not paint a footer background"
    );

    let full_width_wrapper = required_bounds(&mut window, "card-full-width")?.scale(scale);
    let full_width_body = required_bounds(&mut window, "card-full-width-body")?.scale(scale);
    let full_width_background = quads
        .iter()
        .find(|quad| {
            full_width_wrapper.contains(&quad.bounds.center())
                && quad.background.as_solid() == Some(theme.neutral.card)
        })
        .ok_or("full-width card must paint its background")?;
    assert_eq!(
        full_width_background.bounds.size.width,
        px(480.0).scale(scale)
    );
    assert_eq!(
        full_width_background.bounds.left(),
        full_width_wrapper.left()
    );
    assert_eq!(
        full_width_body.left(),
        full_width_background.bounds.left() + root_border + padding
    );

    let width_last_wrapper = required_bounds(&mut window, "card-width-last")?.scale(scale);
    let width_last_background = quads
        .iter()
        .find(|quad| {
            width_last_wrapper.contains(&quad.bounds.center())
                && quad.background.as_solid() == Some(theme.neutral.card)
        })
        .ok_or("width-last card must paint its background")?;
    assert_eq!(
        width_last_background.bounds.size.width,
        px(240.0).scale(scale)
    );
    assert_eq!(
        width_last_background.bounds.left(),
        width_last_wrapper.left()
    );

    app.quit();
    Ok(())
}

#[test]
fn hoverable_card_follows_pointer_and_preserves_footer_button_actions() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let theme = app.read(|cx| cx.global::<Config>().theme.clone());
    let activations = Rc::new(RefCell::new(Vec::new()));
    let handle = app.open_window(size(px(600.0), px(320.0)), move |_, _| {
        HoverAndFooterSurface {
            activations: activations.clone(),
        }
    });
    let root = handle.entity(&app)?;
    let activations = app.read(|cx| root.read(cx).activations.clone());
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let (scale, quads) = draw(&mut window);
    let plain_bounds = required_bounds(&mut window, "card-plain")?;
    let hoverable_bounds = required_bounds(&mut window, "card-hoverable")?;
    let plain = plain_bounds.scale(scale);
    let hoverable = hoverable_bounds.scale(scale);
    assert_card_background(&quads, plain, &theme, "plain card");
    assert_card_background(&quads, hoverable, &theme, "hoverable card");
    assert_card_border(
        &quads,
        plain,
        scale,
        &theme,
        theme.neutral.border,
        "plain card initial",
    )?;
    assert_card_border(
        &quads,
        hoverable,
        scale,
        &theme,
        theme.neutral.border,
        "hoverable card initial",
    )?;

    window.simulate_mouse_move(plain_bounds.center(), None, Modifiers::default());
    let (scale, quads) = draw(&mut window);
    let plain = required_bounds(&mut window, "card-plain")?.scale(scale);
    let hoverable_bounds = required_bounds(&mut window, "card-hoverable")?;
    let hoverable = hoverable_bounds.scale(scale);
    assert_card_border(
        &quads,
        plain,
        scale,
        &theme,
        theme.neutral.border,
        "plain card hovered",
    )?;
    assert_card_border(
        &quads,
        hoverable,
        scale,
        &theme,
        theme.neutral.border,
        "hoverable card while plain hovered",
    )?;

    window.simulate_mouse_move(hoverable_bounds.center(), None, Modifiers::default());
    let (scale, quads) = draw(&mut window);
    let plain = required_bounds(&mut window, "card-plain")?.scale(scale);
    let hoverable = required_bounds(&mut window, "card-hoverable")?.scale(scale);
    assert_card_border(
        &quads,
        plain,
        scale,
        &theme,
        theme.neutral.border,
        "plain card while hoverable hovered",
    )?;
    assert_card_border(
        &quads,
        hoverable,
        scale,
        &theme,
        theme.primary.base,
        "hoverable card hovered",
    )?;

    window.simulate_mouse_move(gpui::point(px(2.0), px(2.0)), None, Modifiers::default());
    let (scale, quads) = draw(&mut window);
    let plain = required_bounds(&mut window, "card-plain")?.scale(scale);
    let hoverable = required_bounds(&mut window, "card-hoverable")?.scale(scale);
    assert_card_border(
        &quads,
        plain,
        scale,
        &theme,
        theme.neutral.border,
        "plain card after leaving",
    )?;
    assert_card_border(
        &quads,
        hoverable,
        scale,
        &theme,
        theme.neutral.border,
        "hoverable card after leaving",
    )?;

    let cancel = required_bounds(&mut window, "card-footer-cancel")?;
    let save = required_bounds(&mut window, "card-footer-save")?;
    window.simulate_keystrokes("tab");
    window.update(|window, cx| window.draw(cx).clear(cx));
    press(&mut window, "enter")?;
    assert_eq!(
        &*activations.borrow(),
        &["cancel"],
        "Card must not add itself ahead of footer actions in tab order"
    );
    window.simulate_keystrokes("tab");
    window.update(|window, cx| window.draw(cx).clear(cx));
    press(&mut window, "space")?;
    assert_eq!(&*activations.borrow(), &["cancel", "save"]);
    window.simulate_keystrokes("shift-tab");
    window.update(|window, cx| window.draw(cx).clear(cx));
    press(&mut window, "enter")?;
    assert_eq!(&*activations.borrow(), &["cancel", "save", "cancel"]);
    window.simulate_click(save.center(), Modifiers::none());
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        &*activations.borrow(),
        &["cancel", "save", "cancel", "save"]
    );
    window.simulate_click(cancel.center(), Modifiers::none());
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        &*activations.borrow(),
        &["cancel", "save", "cancel", "save", "cancel"]
    );

    app.quit();
    Ok(())
}
