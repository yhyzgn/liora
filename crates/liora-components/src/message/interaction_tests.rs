use super::*;
use gpui::TestAppContext;

fn drain(app: &TestAppContext) {
    for _ in 0..100 {
        if !app.tick() {
            return;
        }
    }
    panic!("message tasks did not park");
}

fn advance(app: &TestAppContext, millis: u64) {
    app.advance_clock(Duration::from_millis(millis));
    drain(app);
}

#[test]
fn replaced_manager_does_not_expire_its_successor_messages() {
    let app = TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| show_message("old", MessageType::Info, cx));
    drain(&app);
    advance(&app, 1000);
    let current = app.update(|cx| {
        let current = cx.new(|_| MessageManager::new());
        cx.set_global(MessageManagerGlobal(current.clone()));
        show_message("new", MessageType::Success, cx);
        current
    });
    drain(&app);
    advance(&app, 2000);
    assert_eq!(current.read_with(&app, |value, _| value.messages.len()), 1);
    advance(&app, 1000);
    assert_eq!(current.read_with(&app, |value, _| value.messages.len()), 0);
    app.quit();
}

fn messages(
    manager: &Entity<MessageManager>,
    app: &TestAppContext,
) -> Vec<(SharedString, MessageType)> {
    manager.read_with(app, |value, _| {
        value
            .messages
            .iter()
            .map(|entry| (entry.item.content.clone(), entry.item.msg_type))
            .collect()
    })
}

#[test]
fn stacked_messages_expire_after_their_own_three_second_deadlines() {
    let app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = app.update(|cx| {
        toast_info("first", cx);
        cx.global::<MessageManagerGlobal>().0.clone()
    });
    drain(&app);
    advance(&app, 1000);
    app.update(|cx| toast_success("second", cx));
    drain(&app);
    advance(&app, 1999);
    assert_eq!(
        messages(&manager, &app),
        [
            ("first".into(), MessageType::Info),
            ("second".into(), MessageType::Success)
        ]
    );
    advance(&app, 1);
    assert_eq!(
        messages(&manager, &app),
        [("second".into(), MessageType::Success)]
    );
    advance(&app, 1000);
    assert!(messages(&manager, &app).is_empty());
    app.quit();
}

#[test]
fn toast_macros_deliver_formatted_content_and_semantic_types() {
    let app = TestAppContext::single();
    app.update(crate::init_liora);
    let name = "Liora";
    crate::toast_info!("{}, {} messages", name, 4);
    crate::toast_success!("{name} completed");
    crate::toast_warning!(SharedString::from("check input"));
    crate::toast_error!("operation failed");
    drain(&app);
    let manager = app.update(|cx| cx.global::<MessageManagerGlobal>().0.clone());
    assert_eq!(
        messages(&manager, &app),
        [
            ("Liora, 4 messages".into(), MessageType::Info),
            ("Liora completed".into(), MessageType::Success),
            ("check input".into(), MessageType::Warning),
            ("operation failed".into(), MessageType::Error),
        ]
    );
    advance(&app, 3000);
    assert!(messages(&manager, &app).is_empty());
    app.quit();
}

#[test]
fn toast_functions_preserve_content_and_semantic_types() {
    let app = TestAppContext::single();
    app.update(crate::init_liora);
    app.update(|cx| {
        toast_info("info", cx);
        toast_success("success", cx);
        toast_warning("warning", cx);
        toast_error("error", cx);
    });
    let manager = app.update(|cx| cx.global::<MessageManagerGlobal>().0.clone());
    assert_eq!(
        messages(&manager, &app),
        [
            ("info".into(), MessageType::Info),
            ("success".into(), MessageType::Success),
            ("warning".into(), MessageType::Warning),
            ("error".into(), MessageType::Error),
        ]
    );
    app.quit();
}

#[test]
fn rendered_messages_follow_current_semantic_palette() -> Result<(), Box<dyn std::error::Error>> {
    struct MessageWindow;
    impl Render for MessageWindow {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            render_messages(cx);
            div().relative().size_full().child(crate::PortalLayer)
        }
    }

    let mut app = TestAppContext::single();
    app.update(|cx| {
        crate::init_liora(cx);
        cx.set_reduce_motion(true);
        for (content, kind) in [
            ("Info", MessageType::Info),
            ("Success", MessageType::Success),
            ("Warning", MessageType::Warning),
            ("Error", MessageType::Error),
        ] {
            show_message(content, kind, cx);
        }
    });
    let handle = app.open_window(gpui::size(px(480.), px(320.)), |_, _| MessageWindow);

    for palette in [
        [0x14589c, 0x26753d, 0x946408, 0xa32c47],
        [0x4c288a, 0x197b75, 0x8c4a17, 0x993577],
    ] {
        let palette = palette.map(|color| gpui::Hsla::from(gpui::rgb(color)));
        app.update(|cx| {
            let theme = &mut cx.global_mut::<Config>().theme;
            theme.info.base = palette[0];
            theme.success.base = palette[1];
            theme.warning.base = palette[2];
            theme.danger.base = palette[3];
        });
        app.update_window(handle.into(), |_, window, cx| -> Result<(), &'static str> {
            window.refresh();
            window.draw(cx);
            let quads = window.painted_quads();
            let mut previous_bottom = 0.;
            for color in palette {
                // Only the interior mask covers the center of each rounded surface.
                let mut bubbles = quads.iter().filter(|quad| {
                    quad.background.as_solid() == Some(color)
                        && quad.content_mask.bounds.contains(&quad.bounds.center())
                });
                let bubble = bubbles
                    .next()
                    .ok_or("message semantic background missing")?;
                assert!(bubbles.next().is_none(), "one bubble per semantic type");
                assert!(bubble.bounds.size.width.0 > 0. && bubble.bounds.size.height.0 > 0.);
                assert!(
                    bubble.bounds.top().0 >= previous_bottom,
                    "message type order"
                );
                previous_bottom = bubble.bounds.bottom().0;
                assert!(
                    quads.iter().any(|quad| {
                        quad.bounds == bubble.bounds
                            && quad.border_color == color
                            && quad.border_widths.top.0 > 0.
                            && quad.border_widths.right.0 > 0.
                            && quad.border_widths.bottom.0 > 0.
                            && quad.border_widths.left.0 > 0.
                    }),
                    "message semantic border at bubble bounds"
                );
            }
            Ok(())
        })
        .unwrap()?;
    }
    app.quit();
    Ok(())
}

#[test]
fn dropping_manager_releases_pending_message_tasks_without_retaining_entity() {
    let app = TestAppContext::single();
    app.update(crate::init_liora);
    let manager = app.update(|cx| {
        toast_info("first", cx);
        cx.global::<MessageManagerGlobal>().0.clone()
    });
    let weak = manager.downgrade();
    app.update(|cx| {
        cx.remove_global::<MessageManagerGlobal>();
    });
    drop(manager);
    drain(&app);
    assert!(weak.upgrade().is_none());
    advance(&app, 5000);
    app.quit();
}

#[test]
fn shell_portal_uses_viewport_and_mounts_each_message_once() {
    use gpui::{VisualTestContext, px, size};
    use std::{cell::Cell, rc::Rc};

    struct Page {
        legacy: bool,
        clicked: Rc<Cell<bool>>,
    }
    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if self.legacy {
                // Multiple legacy presenters may coexist while a host migrates.
                render_messages(cx);
                render_messages(cx);
            }
            // Active portal entries are one-shot, including across pointer events.
            if !self.clicked.get() {
                let flag = self.clicked.clone();
                liora_core::push_portal(
                    move |_, _| {
                        div()
                            .size_full()
                            .debug_selector(|| "modal".into())
                            .child(
                                crate::Button::new("Accept")
                                    .on_click(move |_, _, _| flag.set(true)),
                            )
                            .into_any_element()
                    },
                    cx,
                );
            }
            crate::Shell::new(div()).overlay(crate::PortalLayer)
        }
    }

    for legacy in [false, true] {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            crate::init_liora(cx);
            cx.set_reduce_motion(true);
        });
        let clicked = Rc::new(Cell::new(false));
        let handle = app.open_window(size(px(480.), px(320.)), |_, _| Page {
            legacy,
            clicked: clicked.clone(),
        });
        let mut visual = VisualTestContext::from_window(handle.into(), &app);
        visual.update(|window, cx| {
            window.draw(cx);
            toast_success("Saved", cx);
            window.draw(cx);
        });
        let bounds = visual.debug_bounds("modal").expect("full-window portal");
        assert_eq!(bounds.origin, gpui::Point::default());
        assert_eq!(bounds.size, size(px(480.), px(320.)));
        let target = gpui::point(px(20.), px(16.));
        visual.simulate_mouse_move(target, None, gpui::Modifiers::none());
        visual.simulate_click(target, gpui::Modifiers::none());
        assert!(clicked.get());
        for shown in [true, false] {
            if !shown {
                advance(&app, 3000);
            }
            visual.update(|window, cx| {
                window.draw(cx);
                let color = cx.global::<Config>().theme.success.base;
                let quads = window.painted_quads();
                let bubbles: Vec<_> = quads
                    .iter()
                    .filter(|q| {
                        q.background.as_solid() == Some(color)
                            && q.content_mask.bounds.contains(&q.bounds.center())
                    })
                    .collect();
                assert_eq!(bubbles.len(), usize::from(shown));
                if let Some(bubble) = bubbles.first() {
                    // Painted quads use scaled pixels while debug bounds are logical.
                    let center = (window.viewport_size().width / 2.).scale(window.scale_factor());
                    assert!((bubble.bounds.center().x.0 - center.0).abs() <= 1.);
                }
                assert!(
                    cx.try_global::<liora_core::PassivePortal>()
                        .is_none_or(|q| q.entries.is_empty())
                );
            });
        }
        app.quit();
    }
}

#[test]
fn clearing_a_burst_cancels_expiry_and_pending_macros_without_stealing_focus() {
    use std::{cell::Cell, rc::Rc};

    struct Host(gpui::FocusHandle);
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .track_focus(&self.0)
                .child(crate::PortalLayer)
        }
    }
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let focus = app.update(|cx| cx.focus_handle());
    let handle = app.add_window(|_, _| Host(focus.clone()));
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    let manager = window.update(|window, cx| {
        window.focus(&focus, cx);
        window.draw(cx);
        cx.global::<MessageManagerGlobal>().0.clone()
    });
    let notifications = Rc::new(Cell::new(0));
    let _observer = app.update(|cx| {
        let count = notifications.clone();
        cx.observe(&manager, move |_, _| count.set(count.get() + 1))
    });
    app.update(|cx| {
        for index in 0..100 {
            toast_info(format!("burst {index}"), cx);
        }
    });
    app.run_until_parked();
    advance(&app, 1000);
    window.update(|window, cx| {
        window.draw(cx);
        assert!(focus.is_focused(window));
        assert_eq!(manager.read(cx).messages.len(), 100);
        crate::toast_error!("pending");
        MessageManager::clear(cx);
        MessageManager::clear(cx);
        crate::toast_success!("new");
    });
    app.run_until_parked();
    assert_eq!(
        messages(&manager, &app),
        [("new".into(), MessageType::Success)]
    );
    assert_eq!(
        manager.read_with(&app, |state, _| state.messages[0].item.id),
        100
    );
    let settled = notifications.get();
    // The 100 cancelled deadlines would have notified the retained manager at this point.
    advance(&app, 2000);
    assert_eq!(notifications.get(), settled);
    assert_eq!(messages(&manager, &app).len(), 1);
    advance(&app, 1000);
    assert!(messages(&manager, &app).is_empty());
    assert_eq!(notifications.get(), settled + 1);
    window.update(|window, cx| {
        window.draw(cx);
        assert!(focus.is_focused(window));
    });
    app.quit();
}

#[test]
fn narrow_portal_preserves_the_notification_heading_and_close_target() {
    struct Mixed;
    impl Render for Mixed {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            crate::notification::render_notifications(cx);
            div().size_full().child(crate::PortalLayer)
        }
    }
    let mut app = TestAppContext::single();
    app.update(|cx| {
        crate::init_liora(cx);
        cx.set_reduce_motion(true);
        crate::show_notification(
            "同步失败",
            Some("请检查网络，稍后重试。".into()),
            crate::NotificationType::Error,
            cx,
        );
        toast_info("Gallery 主题已切换为暗色", cx);
        toast_success("Saved", cx);
    });
    let handle = app.open_window(gpui::size(px(260.), px(590.)), |_, _| Mixed);
    let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
    let draw = |window: &mut gpui::VisualTestContext| window.update(|window, cx| window.draw(cx));
    draw(&mut visual);
    let notice = visual.debug_bounds("notification-0").unwrap();
    let first = visual.debug_bounds("message-0").unwrap();
    let last = visual.debug_bounds("message-1").unwrap();
    assert!(notice.bottom() < first.top() && first.bottom() < last.top());
    assert!(last.bottom() <= px(590.) && first.left() >= px(8.));
    visual.simulate_resize(gpui::size(px(1200.), px(590.)));
    draw(&mut visual);
    let wide = visual.debug_bounds("message-0").unwrap();
    assert_eq!(wide.top(), notice.top());
    assert!(wide.right() < visual.debug_bounds("notification-0").unwrap().left());
    visual.simulate_resize(gpui::size(px(260.), px(590.)));
    draw(&mut visual);
    let close = visual.debug_bounds("notification-close-0").unwrap();
    visual.simulate_click(close.center(), gpui::Modifiers::none());
    draw(&mut visual);
    assert!(visual.debug_bounds("notification-0").is_none());
    assert_eq!(
        visual.debug_bounds("message-0").unwrap().top(),
        notice.top()
    );
    advance(&app, 3000);
    draw(&mut visual);
    assert!(visual.debug_bounds("message-1").is_none());
    app.quit();
}
