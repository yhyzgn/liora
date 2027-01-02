use super::*;

#[test]
fn dynamic_tags_retain_focus_on_redraw_and_remove_only_the_activated_item()
-> Result<(), Box<dyn std::error::Error>> {
    struct Surface(Entity<TagDemo>);
    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.clone()
        }
    }
    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let demo = app
        .update(render)
        .downcast::<TagDemo>()
        .map_err(|_| std::io::Error::other("tag demo rendered a different view type"))?;
    // Duplicate labels and wrapping must not confuse the surviving tab stops.
    demo.update(&mut app, |demo, _| {
        demo.tags = (0..100)
            .map(|_| (liora_core::unique_id("gallery-tag"), "same".to_string()))
            .collect();
    });
    let initial = app.read(|cx| demo.read(cx).tags.clone());
    let handle = app.open_window(gpui::size(gpui::px(1000.0), gpui::px(1000.0)), {
        let demo = demo.clone();
        move |_, _| Surface(demo)
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus_next(cx);
    });
    let focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or_else(|| std::io::Error::other("tag demo did not focus an interactive element"))?;
    demo.update(&mut window, |_, cx| cx.notify());
    window.update(|window, cx| window.draw(cx));
    assert!(window.update(|window, _| focus.is_focused(window)));
    let mut press = |key: &str| -> Result<(), Box<dyn std::error::Error>> {
        window.simulate_keystrokes(key);
        let keystroke =
            window.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))?;
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
        Ok(())
    };
    for removed in 1..=initial.len() {
        press(if removed % 2 == 0 { "space" } else { "enter" })?;
        app.read(|cx| assert_eq!(demo.read(cx).tags, initial[removed..]));
    }
    // The New Tag button follows the final closer in tab order.
    press("enter")?;
    assert!(window.read(|cx| demo.read(cx).is_input_visible));
    app.quit();
    Ok(())
}

#[test]
fn submitted_tag_is_added_once_and_the_editor_does_not_retain_the_demo()
-> Result<(), Box<dyn std::error::Error>> {
    use gpui::Focusable;

    let mut app = gpui::TestAppContext::single();
    app.update(liora_components::init_liora);
    let demo = app
        .update(render)
        .downcast::<TagDemo>()
        .map_err(|_| std::io::Error::other("unexpected tag demo view"))?;
    let input = demo.read_with(&app, |demo, _| demo.input.clone());
    let owner = demo.downgrade();
    let handle = app.open_window(
        gpui::size(gpui::px(1000.0), gpui::px(1000.0)),
        move |_, _| {
            // Keep the demo under the same parent/child ownership as the Gallery page.
            struct Surface(Entity<TagDemo>);
            impl Render for Surface {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    self.0.clone()
                }
            }
            Surface(demo)
        },
    );
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        // Pass the three close buttons and activate the New Tag button.
        for _ in 0..4 {
            window.focus_next(cx);
        }
    });
    window.simulate_keystrokes("enter");
    window.update(|window, cx| {
        let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        window.draw(cx);
        assert!(input.focus_handle(cx).is_focused(window));
    });
    window.simulate_input("  中文  ");
    window.simulate_keystrokes("enter");
    window.update(|window, cx| window.draw(cx));
    owner.read_with(&app, |demo, _| {
        assert!(!demo.is_input_visible);
        assert_eq!(demo.tags.len(), 4);
        assert_eq!(demo.tags[3].1, "中文");
    })?;
    assert_eq!(input.read_with(&app, |editor, _| editor.value()), "");

    // Keep the editor alive across window removal to catch a strong callback cycle.
    window.update(|window, _| window.remove_window());
    drop(window);
    app.run_until_parked();
    assert!(owner.upgrade().is_none());
    drop(input);
    app.quit();
    Ok(())
}
