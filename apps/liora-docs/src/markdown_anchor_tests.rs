use super::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Page([Entity<LiveDemoHost>; 2]);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new(
            "Docs sibling Anchors",
            div()
                .flex()
                .size_full()
                .children(self.0.iter().map(|host| div().w_1_2().child(host.clone()))),
        )
        .mode(liora_components::WindowFrameMode::System)
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| window.draw(cx));
}

fn next_panel(
    window: &mut VisualTestContext,
    scroll: &ScrollHandle,
    first: bool,
) -> TestResult<Bounds<Pixels>> {
    window.update(|window, cx| {
        let color = cx.global::<Config>().theme.neutral.hover;
        let viewport = scroll.bounds();
        let threshold = viewport.top() + if first { px(-1.0) } else { px(30.0) };
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background.as_solid() == Some(color))
            .map(|quad| {
                gpui::Bounds::new(
                    gpui::point(
                        px(quad.bounds.left().0 / scale),
                        px(quad.bounds.top().0 / scale),
                    ),
                    gpui::size(
                        px(quad.bounds.size.width.0 / scale),
                        px(quad.bounds.size.height.0 / scale),
                    ),
                )
            })
            .filter(|bounds| {
                bounds.size.height >= px(160.0)
                    && bounds.left() >= viewport.left()
                    && bounds.right() <= viewport.right() + px(1.0)
                    && bounds.top() > threshold
            })
            .min_by(|left, right| left.top().partial_cmp(&right.top()).unwrap())
            .ok_or_else(|| "next authored target panel was not painted in its own viewport".into())
    })
}

#[test]
fn registered_docs_anchor_callers_keep_same_href_focus_and_scroll_ownership() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let registered = DOC_PAGES
        .iter()
        .find(|page| page.title == "Anchor")
        .ok_or("registered Anchor page")?;
    let document = MarkdownDocument::parse(registered.markdown);
    for components in [
        ["AnchorBasic", "AnchorNested"],
        ["AnchorNested", "AnchorTargets"],
    ] {
        let page = app.new(|cx| DocsPageView::new(registered.markdown, cx));
        let hosts = components.map(|component| {
            assert!(document.blocks().iter().any(|block| matches!(block, Block::LiveDemo { component: value } if value.as_ref() == component)));
            page.read_with(&app, |page, cx| page.live_demos.iter()
                .find(|host| host.read(cx).component.as_ref() == component)
                .expect("retained registered Anchor host").clone())
        });
        let scrolls = hosts
            .each_ref()
            .map(|host| host.read_with(&app, |host, cx| host.demo.read(cx).scroll_handle.clone()));
        let handle = app.add_window(move |_, _| Page(hosts));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.simulate_resize(gpui::size(px(1400.0), px(600.0)));
        draw(&mut window);
        window.update(|window, cx| window.focus_next(cx));
        let mut focuses = Vec::new();
        for (owner, component) in components.into_iter().enumerate() {
            let count = if component == "AnchorBasic" { 2 } else { 4 };
            for index in 0..count {
                draw(&mut window);
                let focus = window
                    .update(|window, cx| window.focused(cx).map(|focus| focus.downgrade()))
                    .ok_or("focused authored Anchor link")?;
                assert!(
                    !focuses.contains(&focus),
                    "same href in different caller hosts must not alias focus"
                );
                focuses.push(focus);
                let target = next_panel(&mut window, &scrolls[owner], index == 0)?;
                let before = scrolls[owner].offset();
                let other = scrolls[1 - owner].offset();
                let expected = px(f32::from(
                    before.y + scrolls[owner].bounds().top() + px(20.0) - target.top(),
                )
                .min(0.0));
                // Send the press separately so the pre-release scroll check is meaningful.
                window.simulate_event(gpui::KeyDownEvent {
                    keystroke: gpui::Keystroke::parse("enter")?,
                    is_held: false,
                    prefer_character_input: false,
                });
                assert_eq!(scrolls[owner].offset(), before, "jump waits for key-up");
                window.update(|window, cx| -> TestResult {
                    let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
                    window.dispatch_event(
                        gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                        cx,
                    );
                    window.draw(cx);
                    Ok(())
                })?;
                assert!(
                    (scrolls[owner].offset().y - expected).abs() < px(1.0),
                    "{component} link {index} must use its own newly painted target geometry"
                );
                assert_eq!(
                    scrolls[1 - owner].offset(),
                    other,
                    "same-href sibling caller must not scroll"
                );
                window.simulate_keystrokes("tab");
            }
        }
        window.update(|window, _| window.remove_window());
    }
    app.quit();
    Ok(())
}
