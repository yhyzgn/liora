use super::*;
use gpui::{TestAppContext, VisualTestContext};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Page(Entity<DocsPageView>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new("Alert Docs lifecycle", self.0.clone())
            .mode(liora_components::WindowFrameMode::System)
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| window.draw(cx).clear(cx));
}

fn release(window: &mut VisualTestContext, key: &str) -> TestResult {
    window.update(|window, cx| -> TestResult {
        let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        window.draw(cx).clear(cx);
        Ok(())
    })
}

#[test]
fn dismissed_docs_alert_stays_dismissed_after_virtualization_and_keyboard_restore() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let document = MarkdownDocument::parse(ALERT_DOC);
    let row = document.blocks().iter().position(|block| {
        matches!(block, Block::LiveDemo { component } if component.as_ref() == "AlertClosable")
    }).ok_or("registered AlertClosable row")?;
    let page = app.new(|cx| DocsPageView::new(ALERT_DOC, cx));
    let list = page.read_with(&app, |page, _| page.virtual_list.clone());
    list.update(&mut app, |list, _| list.set_overdraw(px(0.0)));
    let state = list.read_with(&app, |list, _| list.list_state());
    let handle = app.add_window(move |_, _| Page(page));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.simulate_resize(gpui::size(px(1200.0), px(650.0)));
    draw(&mut window);
    let show_row = |window: &mut VisualTestContext, item_ix| {
        window.update(|window, cx| {
            state.scroll_to(gpui::ListOffset {
                item_ix,
                offset_in_item: px(0.0),
            });
            window.draw(cx).clear(cx);
        });
    };
    show_row(&mut window, row);
    let initial = state.bounds_for_item(row).ok_or("initial Alert row")?;
    let second = window
        .debug_bounds("alert-close")
        .ok_or("second Alert close")?;
    assert!(state.viewport_bounds().contains(&second.center()));
    window.simulate_click(second.center(), gpui::Modifiers::none());
    draw(&mut window);
    let dismissed = state.bounds_for_item(row).ok_or("dismissed Alert row")?;
    let first = window
        .debug_bounds("alert-close")
        .ok_or("first Alert remains")?;
    assert!(first.top() < second.top());
    assert!(dismissed.size.height < initial.size.height);

    show_row(&mut window, 0);
    assert!(
        window.debug_bounds("alert-close").is_none(),
        "the live row must actually leave the rendered range"
    );
    show_row(&mut window, row);
    assert_eq!(
        window.debug_bounds("alert-close"),
        Some(first),
        "recycling must not reset the dismissed sibling"
    );
    assert_eq!(
        state
            .bounds_for_item(row)
            .ok_or("returned Alert row")?
            .size
            .height,
        dismissed.size.height
    );

    window.update(|window, cx| {
        window.blur(cx);
        window.focus_next(cx);
        window.draw(cx).clear(cx);
    });
    window.simulate_keystrokes("tab enter");
    assert_eq!(
        state
            .bounds_for_item(row)
            .ok_or("held Enter Alert row")?
            .size
            .height,
        dismissed.size.height,
        "Restore must wait for key-up"
    );
    release(&mut window, "enter")?;
    assert_eq!(
        state
            .bounds_for_item(row)
            .ok_or("restored Alert row")?
            .size
            .height,
        initial.size.height
    );
    assert_eq!(window.debug_bounds("alert-close"), Some(second));

    window.simulate_keystrokes("tab");
    draw(&mut window);
    window.simulate_keystrokes("tab space");
    assert_eq!(
        state
            .bounds_for_item(row)
            .ok_or("held Space Alert row")?
            .size
            .height,
        initial.size.height
    );
    release(&mut window, "space")?;
    assert_eq!(window.debug_bounds("alert-close"), Some(first));
    assert_eq!(
        state
            .bounds_for_item(row)
            .ok_or("closed again Alert row")?
            .size
            .height,
        dismissed.size.height
    );
    app.quit();
    Ok(())
}
