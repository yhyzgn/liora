//! Native cache, image policy, streaming and continuous-selection smoke.
//! Run: cargo run -p liora-gallery --example markdown_smoke --locked
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn main() {
    use gpui::{
        AppContext, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput,
        WindowOptions, point, px,
    };
    use liora_components::{MarkdownImage, MarkdownNavigationRequested, MarkdownView, init_liora};
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    // Complete the native key cycle so Button receives its activation on release.
    fn activate(key: &'static str, window: &mut gpui::Window, cx: &mut gpui::App) {
        let keystroke = Keystroke::parse(key).unwrap();
        window.dispatch_keystroke(keystroke.clone(), cx);
        window.dispatch_event(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
    }

    gpui_platform::headless().run(|cx| {
        init_liora(cx);
        let resolutions = Rc::new(Cell::new(0));
        let view = cx.new(|cx| {
            let mut view = MarkdownView::new("# Title\n\nFirst **paragraph**.\n\n![first](private-path) ![second](private-path)\n\n| Left | Center | Right |\n| :--- | :---: | ---: |\n| L | C | R |\n\n```rust\nlet value", cx);
            view.set_show_toc(true, cx);
            view
        });
        let ids = view.read(cx).document().block_ids().collect::<Vec<_>>();
        let navigations = Rc::new(RefCell::new(Vec::<MarkdownNavigationRequested>::new()));
        let navigation_subscription = cx.subscribe(&view, {
            let navigations = navigations.clone();
            move |_, event: &MarkdownNavigationRequested, _| navigations.borrow_mut().push(event.clone())
        });
        let root = view.clone();
        let opening = cx.open_window(WindowOptions { show: false, focus: false, ..Default::default() }, move |_, _| root);
        let executor = cx.background_executor().clone();
        // Draw the initial document before streaming more source into the view.
        cx.spawn(async move |cx| {
            let window = opening.await.unwrap();
            // Keep navigation events observable after the launch callback returns.
            let _subscription = navigation_subscription;
            cx.update(|cx| {
                cx.update_window(window.into(), |_, window, cx| window.draw(cx)).unwrap();
                view.update(cx, |view, cx| {
                    view.append(" = ", cx);
                    view.append("42;", cx);
                    view.append("\n```\n\nFinal paragraph.", cx);
                    view.append("\n\n[Safe](https://example.com) [Blocked](javascript:alert%281%29)", cx);
                    assert_eq!(view.document().parse_count(), 1, "append must not parse per token");
                });
                cx.update_window(window.into(), |_, window, cx| window.draw(cx)).unwrap();
                assert_eq!(view.read(cx).document().parse_count(), 2);
                assert_eq!(view.read(cx).document().block_ids().take(ids.len()).collect::<Vec<_>>(), ids);
                cx.update_window(window.into(), |_, window, cx| window.draw(cx)).unwrap();
                assert_eq!(view.read(cx).document().parse_count(), 2, "clean renders reuse the parse cache");

                view.update(cx, |view, cx| {
                    let resolutions = resolutions.clone();
                    view.set_image_resolver(move |destination| {
                        resolutions.set(resolutions.get() + 1);
                        assert_eq!(destination, "private-path");
                        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/local.jpeg");
                        assert!(fixture.is_file(), "native image smoke requires the real Gallery fixture");
                        Some(MarkdownImage::File(fixture))
                    }, cx);
                });
                for _ in 0..2 {
                    cx.update_window(window.into(), |_, window, cx| window.draw(cx)).unwrap();
                }
                assert_eq!(resolutions.get(), 1, "policy decisions are cached across renders");
                view.update(cx, |view, cx| view.clear_image_resolver(cx));
                cx.update_window(window.into(), |_, window, cx| {
                    window.draw(cx);
                    window.blur(cx);
                    window.focus_next(cx);
                    let toggle_focus = window.focused(cx).expect("selection control is a native tab stop");
                    activate("enter", window, cx);
                    assert!(view.read(cx).continuous_selection(), "Enter must activate the focused toggle");
                    window.draw(cx);
                    assert!(toggle_focus.is_focused(window), "toggle focus survives rerender");
                    activate("space", window, cx);
                    assert!(!view.read(cx).continuous_selection(), "Space must activate the focused toggle");
                    window.draw(cx);
                    window.focus_next(cx);
                    activate("enter", window, cx);
                    window.focus_next(cx);
                    let copy_focus = window.focused(cx).expect("code copy is a native tab stop");
                    window.focus_next(cx);
                    let link_focus = window.focused(cx).expect("safe Open URL control is a native tab stop");
                    assert!(!toggle_focus.is_focused(window));
                    assert!(!copy_focus.is_focused(window));
                    activate("enter", window, cx);
                    activate("space", window, cx);
                    window.draw(cx);
                    assert!(link_focus.is_focused(window), "Open URL focus survives rerender");
                    window.focus_next(cx);
                    assert!(toggle_focus.is_focused(window), "unsafe links must not install activation controls");
                    // Headless cannot observe external URL launching; only the safe URL is activated.
                    // The first native control switches to one continuous selectable document.
                    let position = point(px(24.0), px(12.0));
                    window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position, click_count: 1, ..Default::default() }), cx);
                    window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position, click_count: 1, ..Default::default() }), cx);
                    assert!(view.read(cx).continuous_selection(), "the visible control must change selection mode");
                    window.draw(cx);
                    let position = point(px(24.0), px(52.0));
                    window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position, click_count: 1, ..Default::default() }), cx);
                    window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position, click_count: 1, ..Default::default() }), cx);
                    window.dispatch_keystroke(Keystroke::parse("ctrl-a").unwrap(), cx);
                    window.dispatch_keystroke(Keystroke::parse("ctrl-c").unwrap(), cx);
                    // Dispatch only: actual cross-block selection/copy payload is covered by the real-display smoke.
                    // Official headless clipboard is a no-op; system copy requires a real display backend.
                }).unwrap();
            });
            // Navigation subscriptions run once the enclosing app update completes.
            assert_eq!(navigations.borrow().last().expect("native TOC navigation event").fragment.as_ref(), "title");
            assert_eq!(resolutions.get(), 1, "revoking policy must not invoke it again");
            println!("PASS: Markdown native render, batched parse, stable IDs, deny-by-default images, keyboard toggle/focus and selection key dispatch (clipboard unverified)");
            executor.timer(std::time::Duration::from_millis(10)).await;
            cx.update(|cx| cx.quit());
        }).detach();
    });
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn main() {
    eprintln!("markdown_smoke requires the GPUI Linux/FreeBSD headless backend");
}
