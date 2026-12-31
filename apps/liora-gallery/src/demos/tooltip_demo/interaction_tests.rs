use super::*;
use gpui::{KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, px, size};
use liora_components::{AppWindowFrame, PortalLayer, WindowFrameMode};
use liora_core::ActiveTooltip;

struct Page(Option<AnyView>);

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_tooltip_in_window(window, cx);
        AppWindowFrame::new(
            "Tooltip caller",
            Space::new().children(self.0.clone()).child(PortalLayer),
        )
        .mode(WindowFrameMode::System)
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.draw(cx);
    });
    window.run_until_parked_with_frame();
    window.update(|window, cx| {
        window.draw(cx);
    });
}

fn press(window: &mut VisualTestContext, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let keystroke = window.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os))?;
    window.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    window.simulate_event(KeyUpEvent { keystroke });
    draw(window);
    Ok(())
}

fn content(window: &mut VisualTestContext) -> Option<String> {
    window.update(|_, cx| {
        cx.global::<ActiveTooltip>()
            .0
            .first()
            .map(|tip| tip.content.to_string())
    })
}

#[test]
fn real_tooltip_factory_focus_traversal_escape_and_unmount_retire_help()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let handle = app.open_window(size(px(1000.0), px(1000.0)), |_, cx| Page(Some(render(cx))));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    assert_eq!(content(&mut window), None);
    window.update(|window, cx| window.focus_next(cx));
    draw(&mut window);
    assert_eq!(
        content(&mut window).as_deref(),
        Some("Keyboard and hover help")
    );
    assert!(window.debug_bounds("liora-tooltip-panel").is_some());
    let first = window
        .update(|window, cx| window.focused(cx))
        .ok_or("missing tooltip trigger focus")?;
    press(&mut window, "escape")?;
    assert_eq!(content(&mut window), None);
    assert!(window.update(|window, _| first.is_focused(window)));
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    draw(&mut window);
    assert_eq!(
        content(&mut window),
        None,
        "continuous focus stays dismissed"
    );
    press(&mut window, "tab")?;
    assert_eq!(content(&mut window).as_deref(), Some("Prompt info"));
    assert!(!window.update(|window, _| first.is_focused(window)));
    press(&mut window, "shift-tab")?;
    assert!(window.update(|window, _| first.is_focused(window)));
    assert_eq!(
        content(&mut window).as_deref(),
        Some("Keyboard and hover help")
    );
    handle.update(&mut app, |page, _, cx| {
        page.0 = None;
        cx.notify();
    })?;
    draw(&mut window);
    assert_eq!(content(&mut window), None);
    assert!(window.debug_bounds("liora-tooltip-panel").is_none());
    press(&mut window, "escape")?;
    assert_eq!(content(&mut window), None);
    app.quit();
    Ok(())
}
