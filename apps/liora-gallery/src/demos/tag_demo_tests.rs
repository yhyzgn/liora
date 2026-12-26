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
    let initial = app.read(|cx| demo.read(cx).tags.clone());
    let handle = app.open_window(gpui::size(gpui::px(1000.0), gpui::px(1000.0)), {
        let demo = demo.clone();
        move |_, _| Surface(demo)
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.focus_next(cx);
    });
    let focus = window
        .update(|window, cx| window.focused(cx))
        .ok_or_else(|| std::io::Error::other("tag demo did not focus an interactive element"))?;
    demo.update(&mut window, |_, cx| cx.notify());
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert!(window.update(|window, _| focus.is_focused(window)));
    window.simulate_keystrokes("enter");
    let keystroke =
        window.update(|_, cx| gpui::Keystroke::parse_with_os("enter", cx.platform_info().os))?;
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        window.draw(cx).clear(cx);
    });
    assert_eq!(window.read(|cx| demo.read(cx).tags.clone()), initial[1..]);
    app.quit();
    Ok(())
}
