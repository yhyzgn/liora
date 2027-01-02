#[path = "support/paint.rs"]
mod paint;

use gpui::{
    AnyElement, App, Bounds, Context, Element, IntoElement, Modifiers, Pixels, Quad, Render,
    RenderOnce, Role, TestAppContext, VisualTestContext, Window, div, prelude::*, px, rgb, size,
};
use liora_components::{
    Accessible, Avatar, Badge, Button, Card, Container, Paragraph, SelectableTextGroup, Shell,
    Sidebar, SidebarCollapseMode, Space, StatusBar, StatusBarItem, Text, Title, TitleBar,
    WindowFrameMode, init_liora,
};
use liora_core::Config;
use liora_theme::Theme;
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Content = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Surface(Content);

impl Render for Surface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn mount(
    content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (TestAppContext, VisualTestContext) {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.open_window(size(px(800.), px(700.)), |_, _| Surface(Box::new(content)));
    let window = VisualTestContext::from_window(handle.into(), &app);
    (app, window)
}

fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        (window.scale_factor(), paint::painted_fills(window))
    })
}

fn bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Bounds<Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing painted child: {selector}").into())
}

fn slot(selector: &'static str) -> gpui::Div {
    div().size_full().debug_selector(move || selector.into())
}

#[test]
fn avatars_paint_size_shape_and_theme_background() -> TestResult {
    let (app, mut window) = mount(|_, _| {
        Space::new()
            .gap_md()
            .children([
                Avatar::new().small(),
                Avatar::new(),
                Avatar::new().large(),
                Avatar::new().square().background(rgb(0x12ab34).into()),
            ])
            .into_any_element()
    });
    for theme in [Theme::light(), Theme::dark(), Theme::light()] {
        app.update(|cx| cx.global_mut::<Config>().theme = theme.clone());
        let (scale, quads) = draw(&mut window);
        let mut frames: Vec<_> = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(theme.neutral.border))
            .collect();
        frames.sort_by(|a, b| a.bounds.left().0.total_cmp(&b.bounds.left().0));
        assert_eq!(frames.len(), 3);
        for (frame, edge) in frames.iter().zip([24., 40., 56.]) {
            assert_eq!(
                frame.bounds.size,
                size(px(edge).scale(scale), px(edge).scale(scale))
            );
            assert_eq!(frame.corner_radii.top_left, px(edge / 2.).scale(scale));
        }
        assert_eq!(
            frames[1].bounds.left() - frames[0].bounds.right(),
            px(12.).scale(scale)
        );
        assert_eq!(
            frames[2].bounds.left() - frames[1].bounds.right(),
            px(12.).scale(scale)
        );
        let square = quads
            .iter()
            .find(|q| q.background.as_solid() == Some(rgb(0x12ab34).into()))
            .ok_or("missing square avatar")?;
        assert_eq!(
            square.bounds.size,
            size(px(40.).scale(scale), px(40.).scale(scale))
        );
        assert_eq!(
            square.corner_radii.top_left,
            px(theme.radius.md).scale(scale)
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn container_repositions_aside_and_preserves_header_footer_and_main_padding() -> TestResult {
    let right = Rc::new(Cell::new(false));
    let state = right.clone();
    let (app, mut window) = mount(move |_, _| {
        let container = Container::new()
            .header(slot("header"))
            .header_height(px(40.))
            .footer(slot("footer"))
            .footer_height(px(30.))
            .aside(slot("aside"))
            .aside_width(px(120.))
            .main_padding(px(10.))
            .child(slot("main"));
        div()
            .w(px(500.))
            .h(px(300.))
            .child(if state.get() {
                container.aside_right()
            } else {
                container
            })
            .into_any_element()
    });
    for side in [false, true, false] {
        right.set(side);
        draw(&mut window);
        let header = bounds(&mut window, "header")?;
        let footer = bounds(&mut window, "footer")?;
        let aside = bounds(&mut window, "aside")?;
        let main = bounds(&mut window, "main")?;
        assert_eq!(header.size.width, px(468.));
        assert_eq!(footer.size.width, px(468.));
        assert_eq!(aside.top(), px(40.));
        assert_eq!(aside.bottom(), px(270.));
        // A right-hand aside places its 1 px divider on its inner left seam (x = 380..381).
        assert_eq!(aside.left(), px(if side { 381. } else { 0. }));
        assert_eq!(main.left(), px(if side { 10. } else { 130. }));
        assert_eq!(main.top(), px(50.));
        assert_eq!(main.bottom(), px(260.));
        assert_eq!(main.size.width, px(360.));
        assert!(header.bottom() <= main.top());
        assert!(main.bottom() <= footer.top());
    }
    app.quit();
    Ok(())
}

#[test]
fn card_header_precedence_and_footer_paint_follow_public_builders() -> TestResult {
    let titled = Rc::new(Cell::new(true));
    let state = titled.clone();
    let (app, mut window) = mount(move |_, _| {
        let card = Card::new(div().h(px(25.)).debug_selector(|| "body".into()))
            .header(div().h(px(20.)).debug_selector(|| "custom-header".into()))
            .footer(div().h(px(15.)).debug_selector(|| "footer".into()))
            .width(px(300.))
            .no_shadow();
        div()
            .text_bg(rgb(0xff00ff))
            .child(if state.get() {
                card.title("Title wins")
            } else {
                card
            })
            .into_any_element()
    });
    for has_title in [true, false, true] {
        titled.set(has_title);
        let (scale, quads) = draw(&mut window);
        let body = bounds(&mut window, "body")?;
        let footer = bounds(&mut window, "footer")?;
        assert_eq!(body.size.width, px(266.));
        assert_eq!(body.size.height, px(25.));
        assert!(footer.top() > body.bottom());
        assert_eq!(window.debug_bounds("custom-header").is_none(), has_title);
        let labels: Vec<_> = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(rgb(0xff00ff).into()))
            .collect();
        assert_eq!(labels.len(), usize::from(has_title));
        if has_title {
            assert!(labels[0].bounds.bottom() < body.top().scale(scale));
        } else {
            assert!(bounds(&mut window, "custom-header")?.bottom() < body.top());
        }
        let theme = app.update(|cx| cx.global::<Config>().theme.clone());
        // A common frame covers both slots. Its inset border stays aligned with either header.
        let body = body.scale(scale);
        let footer = footer.scale(scale);
        let frame = quads
            .iter()
            .find(|q| {
                q.background.as_solid() == Some(theme.neutral.card)
                    && q.bounds.contains(&body.center())
                    && q.bounds.contains(&footer.center())
            })
            .ok_or("missing shared card surface")?;
        let border = px(1.).scale(scale);
        assert!(
            quads
                .iter()
                .filter(|q| q.background.as_solid() == Some(theme.neutral.border))
                .map(|q| q.bounds.intersect(&q.content_mask.bounds))
                .any(|line| line.top() > body.bottom()
                    && line.bottom() < footer.top()
                    && line.left() == frame.bounds.left() + border
                    && line.right() == frame.bounds.right() - border
                    && line.size.height == border)
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn accessible_badge_child_keeps_actions_and_layout_when_marker_is_hidden() -> TestResult {
    let clicks = Rc::new(Cell::new(0));
    let hidden = Rc::new(Cell::new(false));
    let count = clicks.clone();
    let state = hidden.clone();
    let (app, mut window) = mount(move |window, cx| {
        let count = count.clone();
        let wrapper = Accessible::new(
            "notifications",
            Badge::new(
                div().debug_selector(|| "action".into()).child(
                    Button::new("Open")
                        .id("open")
                        .on_click(move |_, _, _| count.set(count.get() + 1)),
                ),
            )
            .id("count")
            .value("100")
            .max(99)
            .hidden(state.get()),
        )
        .role(Role::Group)
        .label("Notifications")
        .description("Open unread notifications")
        .render(window, cx)
        .into_element();
        assert_eq!(wrapper.a11y_role(), Some(Role::Group));
        let mut node = gpui::accesskit::Node::new(Role::Group);
        wrapper.write_a11y_info(&mut node);
        assert_eq!(node.label(), Some("Notifications"));
        assert_eq!(node.description(), Some("Open unread notifications"));
        assert_eq!(node.author_id(), Some("notifications"));
        wrapper.into_any_element()
    });
    let mut original = None;
    for (index, is_hidden) in [false, true, false].into_iter().enumerate() {
        hidden.set(is_hidden);
        let (_, quads) = draw(&mut window);
        let action = bounds(&mut window, "action")?;
        assert_eq!(*original.get_or_insert(action), action);
        let danger = app.update(|cx| cx.global::<Config>().theme.danger.base);
        assert_eq!(
            quads
                .iter()
                .filter(|q| q.background.as_solid() == Some(danger))
                .count(),
            usize::from(!is_hidden)
        );
        window.simulate_click(action.center(), Modifiers::none());
        assert_eq!(clicks.get(), index + 1);
    }
    app.quit();
    Ok(())
}

#[test]
fn public_text_and_title_levels_paint_typographic_geometry() -> TestResult {
    let (app, mut window) = mount(|_, _| {
        div()
            .text_bg(rgb(0xff00ff))
            .child(Space::new().vertical().gap_sm().children([
                Title::new("Heading 1").h1().selectable(false),
                Title::new("Heading 2").h2().selectable(false),
                Title::new("Heading 3").h3().selectable(false),
                Title::new("Heading 4").h4().selectable(false),
                Title::new("Heading 5").h5().selectable(false),
                Title::new("Heading 6").h6().selectable(false),
            ]))
            .child(Text::new("Decorative text").selectable(false).size(px(18.)))
            .child(Title::new("Decorative heading").h3().selectable(false))
            .into_any_element()
    });
    let (scale, quads) = draw(&mut window);
    let mut labels: Vec<_> = quads
        .iter()
        .filter(|q| q.background.as_solid() == Some(rgb(0xff00ff).into()))
        .collect();
    labels.sort_by(|a, b| a.bounds.top().0.total_cmp(&b.bounds.top().0));
    assert_eq!(labels.len(), 8);
    for pair in labels[..6].windows(2) {
        assert!(pair[0].bounds.size.height >= pair[1].bounds.size.height);
        assert!(pair[0].bounds.bottom() < pair[1].bounds.top());
    }
    let theme = app.update(|cx| cx.global::<Config>().theme.clone());
    assert!(
        (labels[0].bounds.size.height.0 - (theme.font_size.xl + 4.) * 1.35 * scale).abs() <= scale
    );
    assert!((labels[5].bounds.size.height.0 - theme.font_size.sm * 1.35 * scale).abs() <= scale);
    assert!((labels[6].bounds.size.height.0 - 18. * 1.6 * scale).abs() <= scale);
    app.quit();
    Ok(())
}

#[test]
fn copy_joins_grouped_heading_paragraph_and_text_but_excludes_other_groups() -> TestResult {
    let (app, mut window) = mount(|_, _| {
        div()
            .flex()
            .flex_col()
            .children(["draft", "published", "locked"].map(|id| {
                div().id(id).debug_selector(move || id.into()).child(
                    SelectableTextGroup::new()
                        .id("notes")
                        .selectable(id != "locked")
                        .separator(" | ")
                        .title(Title::new(id).h2())
                        .paragraph(
                            Paragraph::new()
                                .child(Text::new("中文"))
                                .child(Text::new(" résumé").bold()),
                        )
                        .text(Text::new("End")),
                )
            }))
            .into_any_element()
    });
    for id in ["locked", "draft", "published", "draft"] {
        draw(&mut window);
        let area = bounds(&mut window, id)?;
        app.update(|cx| {
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                gpui::ClipboardItem::new_string("sentinel".into()),
            )
        });
        window.simulate_click(
            area.origin + gpui::point(px(5.), px(10.)),
            Modifiers::none(),
        );
        window.simulate_keystrokes("ctrl-a ctrl-c");
        let expected = if id == "locked" {
            "sentinel".to_owned()
        } else {
            format!("{id} | 中文 résumé | End")
        };
        assert_eq!(
            app.read(|cx| cx
                .read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())),
            Some(expected)
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn shell_reflows_on_sidebar_collapse_and_retires_custom_title_actions() -> TestResult {
    let mode = Rc::new(Cell::new(SidebarCollapseMode::Full));
    let clicks = Rc::new(Cell::new(0));
    let state = mode.clone();
    let count = clicks.clone();
    let (app, mut window) = mount(move |_, _| {
        let count = count.clone();
        let custom = !matches!(state.get(), SidebarCollapseMode::Hidden);
        Shell::new(slot("main"))
            .mode(WindowFrameMode::from_custom(custom))
            .titlebar(
                TitleBar::new()
                    .height_units(40.)
                    .window_controls(false)
                    .action(div().size(px(24.)).debug_selector(|| "title-action".into())),
            )
            .sidebar(
                Sidebar::new()
                    .expanded_width_units(200.)
                    .collapsed_width_units(60.)
                    .collapse_mode(state.get())
                    .child(slot("navigation")),
            )
            .footer_height_units(36.)
            .footer(
                StatusBar::new().left_item(
                    StatusBarItem::new("Sync")
                        .pill()
                        .background(rgb(0x2468ac).into())
                        .on_click(move |_, _| count.set(count.get() + 1)),
                ),
            )
            .into_any_element()
    });
    use SidebarCollapseMode::{Full, Hidden, IconsOnly};
    for (i, (mode_value, left)) in [(Full, 200.), (IconsOnly, 60.), (Hidden, 0.), (Full, 200.)]
        .into_iter()
        .enumerate()
    {
        mode.set(mode_value);
        let (scale, quads) = draw(&mut window);
        let main = bounds(&mut window, "main")?;
        assert_eq!(main.left(), px(left));
        assert_eq!(main.right(), px(800.));
        assert_eq!(main.bottom(), px(664.));
        if left == 0. {
            assert_eq!(main.top(), px(0.));
            assert!(window.debug_bounds("title-action").is_none());
        } else {
            assert_eq!(main.top(), px(40.));
            assert!(bounds(&mut window, "title-action")?.bottom() <= main.top());
            assert!(bounds(&mut window, "navigation")?.right() <= main.left());
        }
        let sync = quads
            .iter()
            .find(|q| q.background.as_solid() == Some(rgb(0x2468ac).into()))
            .ok_or("missing Sync item")?;
        assert!(sync.bounds.top() >= main.bottom().scale(scale));
        let center = sync.bounds.center();
        window.simulate_click(
            gpui::point(px(center.x.0 / scale), px(center.y.0 / scale)),
            Modifiers::none(),
        );
        assert_eq!(clicks.get(), i + 1);
    }
    app.quit();
    Ok(())
}
