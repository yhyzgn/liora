use super::*;
use gpui::{InputEvent, MouseMoveEvent, TestAppContext, VisualTestContext, point, size};

fn drain(app: &TestAppContext) {
    // Refresh all subscribed windows without forcing an unscheduled redraw.
    app.run_until_parked_with_frame();
}

fn advance(app: &TestAppContext, millis: u64) {
    app.advance_clock(Duration::from_millis(millis));
    drain(app);
}

#[test]
fn replaced_manager_does_not_expire_its_successor_notifications() {
    let app = TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| show_notification("old", None, NotificationType::Info, cx));
    drain(&app);
    advance(&app, 1000);
    let current = app.update(|cx| {
        let current = cx.new(|_| NotificationManager::new());
        cx.set_global(NotificationManagerGlobal(current.clone()));
        show_notification("new", None, NotificationType::Success, cx);
        current
    });
    drain(&app);
    advance(&app, 3000);
    assert_eq!(
        current.read_with(&app, |value, _| value.notifications.len()),
        1
    );
    advance(&app, 1000);
    assert_eq!(
        current.read_with(&app, |value, _| value.notifications.len()),
        0
    );
    app.quit();
}

fn show(app: &mut TestAppContext, title: &'static str) -> Entity<NotificationManager> {
    app.update(|cx| {
        show_notification(title, None, NotificationType::Info, cx);
        cx.global::<NotificationManagerGlobal>().0.clone()
    })
}

fn titles(manager: &Entity<NotificationManager>, app: &TestAppContext) -> Vec<SharedString> {
    manager.read_with(app, |value, _| {
        value
            .notifications
            .iter()
            .map(|entry| entry.item.title.clone())
            .collect()
    })
}

#[test]
fn stacked_notifications_expire_independently() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "first");
    drain(&app);
    advance(&app, 1000);
    show(&mut app, "second");
    drain(&app);
    advance(&app, 2999);
    assert_eq!(titles(&manager, &app), ["first", "second"]);
    advance(&app, 1);
    assert_eq!(titles(&manager, &app), ["second"]);
    advance(&app, 1000);
    assert!(titles(&manager, &app).is_empty());
    app.quit();
}

struct Surface(Entity<NotificationManager>);

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| window.draw(cx));
}

fn move_mouse(window: &mut VisualTestContext, x: f32, y: f32) {
    window.update(|window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: point(px(x), px(y)),
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    });
}

#[test]
fn actual_hover_preserves_remaining_time_without_pausing_siblings()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "first");
    show(&mut app, "second");
    let handle = app.open_window(size(px(800.), px(600.)), |_, _| Surface(manager.clone()));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    drain(&app);
    advance(&app, 1000);
    draw(&mut window);
    let bounds = window
        .debug_bounds("notification-0")
        .ok_or("first notification must be painted before hovering")?;
    move_mouse(
        &mut window,
        f32::from(bounds.left()) + 10.,
        f32::from(bounds.top()) + 10.,
    );
    advance(&app, 6000);
    assert_eq!(titles(&manager, &app), ["first"]);
    draw(&mut window);
    move_mouse(&mut window, 10., 580.);
    drain(&app);
    advance(&app, 2999);
    assert_eq!(titles(&manager, &app), ["first"]);
    advance(&app, 1);
    assert!(titles(&manager, &app).is_empty());
    app.quit();
    Ok(())
}

#[test]
fn closing_hovered_window_resumes_notification_lifetime() -> Result<(), Box<dyn std::error::Error>>
{
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "first");
    let handle = app.open_window(size(px(800.), px(600.)), |_, _| Surface(manager.clone()));
    let window_id = handle.window_id();
    drain(&app);
    advance(&app, 1000);
    manager.update(&mut app, |value, cx| {
        value.set_hovered(0, window_id, true, cx)
    });
    advance(&app, 6000);
    handle.update(&mut app, |_, window, _| window.remove_window())?;
    drain(&app);
    advance(&app, 2999);
    assert_eq!(titles(&manager, &app), ["first"]);
    advance(&app, 1);
    assert!(titles(&manager, &app).is_empty());
    app.quit();
    Ok(())
}

#[test]
fn dismissing_one_notification_cancels_only_its_deadline() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "first");
    show(&mut app, "second");
    drain(&app);
    advance(&app, 1000);
    manager.update(&mut app, |value, cx| value.dismiss(0, cx));
    manager.update(&mut app, |value, cx| value.dismiss(0, cx));
    assert_eq!(titles(&manager, &app), ["second"]);
    advance(&app, 3000);
    assert!(titles(&manager, &app).is_empty());
    app.quit();
}

#[test]
fn dropping_the_manager_cancels_its_pending_deadlines() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "first");
    let weak = manager.downgrade();
    app.update(|cx| {
        cx.remove_global::<NotificationManagerGlobal>();
    });
    drop(manager);
    drain(&app);
    assert!(weak.upgrade().is_none());
    advance(&app, 5000);
    app.quit();
}

#[test]
fn hover_in_another_window_keeps_the_shared_notification_paused() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "first");
    let first = app.open_window(size(px(800.), px(600.)), |_, _| Surface(manager.clone()));
    let second = app.open_window(size(px(800.), px(600.)), |_, _| Surface(manager.clone()));
    drain(&app);
    advance(&app, 1000);
    manager.update(&mut app, |value, cx| {
        value.set_hovered(0, first.window_id(), true, cx);
        value.set_hovered(0, first.window_id(), true, cx);
        value.set_hovered(0, second.window_id(), true, cx);
        value.set_hovered(0, first.window_id(), false, cx);
    });
    advance(&app, 5000);
    assert_eq!(titles(&manager, &app), ["first"]);
    manager.update(&mut app, |value, cx| {
        value.set_hovered(0, second.window_id(), false, cx)
    });
    drain(&app);
    advance(&app, 2999);
    assert_eq!(titles(&manager, &app), ["first"]);
    advance(&app, 1);
    assert!(titles(&manager, &app).is_empty());
    app.quit();
}

#[test]
fn native_close_button_accepts_enter_and_space_without_closing_siblings() {
    for key in ["enter", "space"] {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let manager = show(&mut app, "first");
        show(&mut app, "second");
        let handle = app.open_window(size(px(800.), px(600.)), |_, _| Surface(manager.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        drain(&app);
        draw(&mut window);
        window.update(|window, cx| window.focus_next(cx));
        draw(&mut window);
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        assert_eq!(titles(&manager, &app), ["second"], "{key}");
        app.quit();
    }
}

#[test]
fn programmatic_notification_pointer_close_updates_all_portal_hosts()
-> Result<(), Box<dyn std::error::Error>> {
    struct RootFixture;

    impl Render for RootFixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            render_notifications(cx);
            div().size_full().child(crate::PortalLayer)
        }
    }

    for pre_init in [false, true] {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(true);
        });
        if pre_init {
            app.update(NotificationManager::init);
        }
        let first = app.open_window(size(px(800.), px(600.)), |_, _| RootFixture);
        let second = app.open_window(size(px(960.), px(720.)), |_, _| RootFixture);
        let mut windows = [
            VisualTestContext::from_window(first.into(), &app),
            VisualTestContext::from_window(second.into(), &app),
        ];
        windows[0].simulate_resize(size(px(800.), px(600.)));
        windows[1].simulate_resize(size(px(960.), px(720.)));
        drain(&app);
        for (index, window) in windows.iter_mut().enumerate() {
            assert!(
                window.debug_bounds("notification-0").is_none(),
                "pre_init={pre_init}, window={index}: initial notification"
            );
        }

        app.update(|cx| {
            show_notification("Programmatic first", None, NotificationType::Info, cx);
        });
        drain(&app);
        for (index, window) in windows.iter_mut().enumerate() {
            let bounds = window.debug_bounds("notification-0").ok_or_else(|| {
                format!("pre_init={pre_init}, window={index}: notification did not appear")
            })?;
            let viewport = window.update(|window, _| window.viewport_size());
            assert!(
                bounds.size.width > px(0.) && bounds.size.height > px(0.),
                "pre_init={pre_init}, window={index}: empty bounds {bounds:?}"
            );
            assert!(
                bounds.left() >= px(0.)
                    && bounds.top() >= px(0.)
                    && bounds.right() <= viewport.width
                    && bounds.bottom() <= viewport.height,
                "pre_init={pre_init}, window={index}: {bounds:?} outside {viewport:?}"
            );
        }

        let body = windows[0]
            .debug_bounds("notification-0")
            .ok_or("notification body missing before pointer dismissal")?;
        let close = windows[0]
            .debug_bounds("notification-close-0")
            .ok_or("rendered notification close button missing")?;
        assert!(close.size.width > px(0.) && close.size.height > px(0.));
        assert!(
            close.left() >= body.left()
                && close.top() >= body.top()
                && close.right() <= body.right()
                && close.bottom() <= body.bottom(),
            "the measured close button must belong to the notification body"
        );
        windows[0].simulate_click(close.center(), gpui::Modifiers::none());
        drain(&app);
        for (index, window) in windows.iter_mut().enumerate() {
            draw(window);
            assert!(
                window.debug_bounds("notification-0").is_none(),
                "pre_init={pre_init}, window={index}: pointer dismissal must reach every portal host"
            );
        }
        app.quit();
    }
    Ok(())
}

#[test]
fn last_dismissal_releases_window_listener_and_new_batches_resubscribe() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = show(&mut app, "seed");
    advance(&app, 4000);
    assert!(manager.read_with(&app, |state, _| state.window_closed.is_none()));
    // Repeat with the same manager so a leaked subscription cannot hide behind teardown.
    for _ in 0..100 {
        show(&mut app, "one");
        show(&mut app, "two");
        manager.update(&mut app, |state, cx| {
            let first = state.notifications[0].item.id;
            state.dismiss(first, cx);
            assert!(state.window_closed.is_some());
            state.dismiss(first + 1, cx);
            assert!(state.window_closed.is_none());
        });
    }
    advance(&app, 5000);
    assert!(titles(&manager, &app).is_empty());
    app.quit();
}

#[test]
fn narrow_window_keeps_wrapped_content_and_close_button_inside_the_card() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = app.update(|cx| {
        show_notification(
            "需要重新同步文件",
            Some("本地内容已保存。请检查网络连接，再从文件菜单中选择重新同步。".into()),
            NotificationType::Warning,
            cx,
        );
        cx.global::<NotificationManagerGlobal>().0.clone()
    });
    let handle = app.open_window(size(px(800.), px(600.)), |_, _| Surface(manager.clone()));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let wide = window.debug_bounds("notification-0").unwrap();
    assert_eq!(wide.size.width, px(320.));
    window.simulate_resize(size(px(240.), px(540.)));
    draw(&mut window);
    let card = window.debug_bounds("notification-0").unwrap();
    let close = window.debug_bounds("notification-close-0").unwrap();
    assert!(
        card.left() >= px(8.) && card.right() <= px(232.),
        "{card:?}"
    );
    assert!(card.size.height > wide.size.height);
    assert_eq!(close.intersect(&card), close);
    assert!(close.size.width >= px(24.));
    window.simulate_click(close.center(), gpui::Modifiers::none());
    assert!(titles(&manager, &app).is_empty());
    assert!(manager.read_with(&app, |state, _| state.window_closed.is_none()));
    app.quit();
}
