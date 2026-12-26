use super::*;
use gpui::{
    AppContext, Context, FocusHandle, InteractiveElement, IntoElement, Render, Window, div,
};

struct KeyboardSurface {
    menu: gpui::Entity<NavigationMenu>,
    before: FocusHandle,
    after: FocusHandle,
}

impl Render for KeyboardSurface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_popover_in_window(window, cx);
        crate::AppWindowFrame::new(
            "Navigation menu keyboard test",
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("navigation-menu-before")
                        .track_focus(&self.before)
                        .child("Before"),
                )
                .child(
                    div()
                        .debug_selector(|| "keyboard-navigation-menu".into())
                        .child(self.menu.clone()),
                )
                .child(
                    div()
                        .id("navigation-menu-after")
                        .track_focus(&self.after)
                        .child("After"),
                )
                .child(crate::PortalLayer),
        )
    }
}

fn release(
    window: &mut gpui::VisualTestContext,
    key: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let keystroke =
        window.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))?;
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
        window.draw(cx).clear(cx);
    });
    Ok(())
}

fn press(
    window: &mut gpui::VisualTestContext,
    key: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    window.simulate_keystrokes(key);
    release(window, key)
}

fn focused(
    window: &mut gpui::VisualTestContext,
) -> Result<FocusHandle, Box<dyn std::error::Error>> {
    window
        .update(|window, cx| window.focused(cx))
        .ok_or_else(|| "a rendered navigation control must hold focus".into())
}

fn submenu_is_open(
    window: &mut gpui::VisualTestContext,
    menu: &gpui::Entity<NavigationMenu>,
    mode: NavigationMenuMode,
    collapsed: bool,
) -> bool {
    if mode == NavigationMenuMode::Vertical && !collapsed {
        window.update(|_, cx| menu.read(cx).opened_submenus.contains("branch"))
    } else {
        let popover_id: SharedString = match mode {
            NavigationMenuMode::Horizontal => "keyboard-navigation-horizontal-popover-branch",
            NavigationMenuMode::Vertical => "keyboard-navigation-collapsed-popover-branch",
        }
        .into();
        window.update(|_, cx| liora_core::is_popover_active(&popover_id, cx))
    }
}

fn verify_keyboard_navigation(
    mode: NavigationMenuMode,
    collapsed: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::{cell::RefCell, rc::Rc};

    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let selected = Rc::new(RefCell::new(Vec::<SharedString>::new()));
    let callback_selected = selected.clone();
    let redirect = Rc::new(std::cell::Cell::new(false));
    let callback_redirect = redirect.clone();
    let menu = app.new(|cx: &mut Context<NavigationMenu>| {
        let owner = cx.weak_entity();
        NavigationMenu::new()
            .id("keyboard-navigation")
            .mode(mode)
            .collapse(collapsed)
            .default_active("child")
            .item("leaf", "Leaf", None)
            .submenu("branch", "Branch", None, |submenu| {
                submenu.item("child", "Child", None)
            })
            .on_select(move |id, _, cx| {
                // A controlled caller can inspect the committed selection during dispatch.
                let menu = owner.upgrade();
                assert_eq!(
                    menu.as_ref()
                        .and_then(|menu| menu.read(cx).active_index.as_ref()),
                    Some(&id)
                );
                callback_selected.borrow_mut().push(id);
                if callback_redirect.get()
                    && let Some(menu) = menu
                {
                    menu.update(cx, |menu, cx| menu.set_active_index("child", cx));
                }
            })
    });
    let retained_menu = menu.clone();
    let (before, after) = app.update(|cx| {
        (
            cx.focus_handle().tab_stop(true).tab_index(0),
            cx.focus_handle().tab_stop(true).tab_index(0),
        )
    });
    let before_focus = before.clone();
    let after_focus = after.clone();
    let root = app.add_window(move |_, _| KeyboardSurface {
        menu,
        before,
        after,
    });
    let mut window = gpui::VisualTestContext::from_window(root.into(), &app);
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.focus(&before_focus, cx);
    });

    press(&mut window, "tab")?;
    let item_focus = focused(&mut window)?;
    assert_ne!(item_focus, before_focus, "Tab must enter the retained menu");
    assert_ne!(
        item_focus, after_focus,
        "the top-level item precedes the after stop"
    );

    for key in ["left", "right", "up", "down"] {
        press(&mut window, key)?;
        assert_eq!(focused(&mut window)?, item_focus);
        window.update(|_, cx| {
            assert_eq!(
                retained_menu.read(cx).active_index.as_deref(),
                Some("child")
            );
        });
        assert!(selected.borrow().is_empty());
    }

    press(&mut window, "enter")?;
    window.update(|_, cx| {
        assert_eq!(retained_menu.read(cx).active_index.as_deref(), Some("leaf"));
    });
    assert_eq!(
        selected.borrow().as_slice(),
        &[SharedString::from("leaf")],
        "Enter selects the focused top-level item exactly once"
    );
    assert_eq!(
        focused(&mut window)?,
        item_focus,
        "activation retains item focus"
    );

    press(&mut window, "space")?;
    assert_eq!(
        selected.borrow().as_slice(),
        &[SharedString::from("leaf"), SharedString::from("leaf")],
        "Space selects the focused top-level item exactly once"
    );
    assert_eq!(
        focused(&mut window)?,
        item_focus,
        "activation retains item focus"
    );

    press(&mut window, "tab")?;
    let submenu_focus = focused(&mut window)?;
    assert_ne!(
        submenu_focus, item_focus,
        "the submenu is the next native tab stop"
    );
    assert_ne!(
        submenu_focus, after_focus,
        "the submenu precedes the after stop"
    );

    press(&mut window, "enter")?;
    assert!(
        submenu_is_open(&mut window, &retained_menu, mode, collapsed),
        "Enter opens the focused submenu"
    );
    assert_eq!(
        selected.borrow().as_slice(),
        &[SharedString::from("leaf"), SharedString::from("leaf")],
        "opening a submenu does not select a leaf"
    );

    press(&mut window, "space")?;
    assert!(
        !submenu_is_open(&mut window, &retained_menu, mode, collapsed),
        "Space closes the focused submenu"
    );
    assert_eq!(
        selected.borrow().as_slice(),
        &[SharedString::from("leaf"), SharedString::from("leaf")],
        "closing a submenu does not select a leaf"
    );

    press(&mut window, "tab")?;
    assert_eq!(
        focused(&mut window)?,
        after_focus,
        "Tab exits after the submenu"
    );
    press(&mut window, "shift-tab")?;
    assert_eq!(
        focused(&mut window)?,
        submenu_focus,
        "Shift-Tab returns to the submenu"
    );

    press(&mut window, "enter")?;
    assert!(submenu_is_open(
        &mut window,
        &retained_menu,
        mode,
        collapsed
    ));
    press(&mut window, "tab")?;
    if focused(&mut window)? == after_focus {
        // Portaled children follow the shell's ordinary stops in native Tab order.
        press(&mut window, "tab")?;
    }
    let child_focus = focused(&mut window)?;
    assert_ne!(child_focus, before_focus);
    assert_ne!(child_focus, after_focus);
    assert_ne!(child_focus, item_focus);
    assert_ne!(child_focus, submenu_focus);

    if mode == NavigationMenuMode::Horizontal || collapsed {
        press(&mut window, "escape")?;
        assert!(
            !submenu_is_open(&mut window, &retained_menu, mode, collapsed),
            "Escape dismisses the keyboard-opened popup from its child"
        );
        assert_eq!(
            focused(&mut window)?,
            submenu_focus,
            "Escape returns focus to the same submenu trigger"
        );
        window.update(|_, cx| {
            assert_eq!(retained_menu.read(cx).active_index.as_deref(), Some("leaf"));
        });
        assert_eq!(
            selected.borrow().as_slice(),
            &[SharedString::from("leaf"), SharedString::from("leaf")],
            "Escape does not select a leaf or dispatch another callback"
        );

        press(&mut window, "enter")?;
        assert!(submenu_is_open(
            &mut window,
            &retained_menu,
            mode,
            collapsed
        ));
        press(&mut window, "tab")?;
        if focused(&mut window)? == after_focus {
            press(&mut window, "tab")?;
        }
        let reopened_child_focus = focused(&mut window)?;
        assert_ne!(reopened_child_focus, before_focus);
        assert_ne!(reopened_child_focus, after_focus);
        assert_ne!(reopened_child_focus, item_focus);
        assert_ne!(reopened_child_focus, submenu_focus);
    }
    press(&mut window, "enter")?;
    window.update(|_, cx| {
        assert_eq!(
            retained_menu.read(cx).active_index.as_deref(),
            Some("child")
        );
    });
    assert_eq!(
        selected.borrow().as_slice(),
        &[
            SharedString::from("leaf"),
            SharedString::from("leaf"),
            SharedString::from("child"),
        ],
        "Tab reaches a real submenu child and Enter selects it exactly once"
    );
    if mode == NavigationMenuMode::Horizontal || collapsed {
        assert!(!submenu_is_open(
            &mut window,
            &retained_menu,
            mode,
            collapsed
        ));
    }

    let menu_bounds = window
        .debug_bounds("keyboard-navigation-menu")
        .ok_or("rendered navigation menu bounds missing")?;
    window.simulate_click(
        menu_bounds.origin + gpui::point(px(10.0), px(25.0)),
        gpui::Modifiers::none(),
    );
    window.update(|window, cx| {
        assert_eq!(retained_menu.read(cx).active_index.as_deref(), Some("leaf"));
        window.draw(cx).clear(cx);
    });
    assert_eq!(
        selected.borrow().as_slice(),
        &[
            SharedString::from("leaf"),
            SharedString::from("leaf"),
            SharedString::from("child"),
            SharedString::from("leaf"),
        ],
        "a pointer press/release selects once without a duplicate on_click callback"
    );
    let focus_before_route_sync = focused(&mut window)?;
    window.update(|window, cx| {
        retained_menu.update(cx, |menu, cx| menu.set_active_index("child", cx));
        window.draw(cx).clear(cx);
        assert_eq!(
            retained_menu.read(cx).active_index.as_deref(),
            Some("child")
        );
    });
    assert_eq!(focused(&mut window)?, focus_before_route_sync);
    assert_eq!(
        selected.borrow().as_slice(),
        &[
            SharedString::from("leaf"),
            SharedString::from("leaf"),
            SharedString::from("child"),
            SharedString::from("leaf"),
        ],
        "synchronizing the current route preserves focus without selecting again"
    );

    redirect.set(true);
    selected.borrow_mut().clear();
    window.update(|window, cx| window.focus(&item_focus, cx));
    press(&mut window, "enter")?;
    window.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(
            retained_menu.read(cx).active_index.as_deref(),
            Some("child")
        );
    });
    assert_eq!(focused(&mut window)?, item_focus);
    assert_eq!(selected.borrow().as_slice(), &[SharedString::from("leaf")]);
    app.quit();
    Ok(())
}

#[test]
fn space_release_after_tab_does_not_activate_a_different_same_label_row()
-> Result<(), Box<dyn std::error::Error>> {
    use std::{cell::RefCell, rc::Rc};

    for (mode, collapsed) in [
        (NavigationMenuMode::Vertical, false),
        (NavigationMenuMode::Horizontal, false),
        (NavigationMenuMode::Vertical, true),
    ] {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let selected = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let callback_selected = selected.clone();
        let menu = app.new(|_| {
            NavigationMenu::new()
                .id("held-navigation")
                .mode(mode)
                .collapse(collapsed)
                .item("a", "Same label", None)
                .item("b", "Same label", None)
                .on_select(move |id, _, _| callback_selected.borrow_mut().push(id))
        });
        let (before, after) = app.update(|cx| {
            (
                cx.focus_handle().tab_stop(true).tab_index(0),
                cx.focus_handle().tab_stop(true).tab_index(0),
            )
        });
        let before_focus = before.clone();
        let after_focus = after.clone();
        let root = app.add_window(move |_, _| KeyboardSurface {
            menu,
            before,
            after,
        });
        let mut window = gpui::VisualTestContext::from_window(root.into(), &app);
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.focus(&before_focus, cx);
        });
        press(&mut window, "tab")?;
        let first_focus = focused(&mut window)?;
        assert_ne!(first_focus, before_focus);
        assert_ne!(first_focus, after_focus);
        let space = window
            .update(|_, cx| gpui::Keystroke::parse_with_os("space", cx.platform_info().os))?;
        for is_held in [false, true] {
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                        keystroke: space.clone(),
                        is_held,
                        prefer_character_input: false,
                    }),
                    cx,
                );
            });
        }
        assert!(selected.borrow().is_empty());
        press(&mut window, "tab")?;
        let second_focus = focused(&mut window)?;
        assert_ne!(second_focus, first_focus);
        assert_ne!(second_focus, before_focus);
        assert_ne!(second_focus, after_focus);
        release(&mut window, "space")?;
        assert!(
            selected.borrow().is_empty(),
            "held activation cannot follow focus"
        );
        press(&mut window, "space")?;
        assert_eq!(selected.borrow().as_slice(), &[SharedString::from("b")]);
        press(&mut window, "shift-tab")?;
        assert_eq!(focused(&mut window)?, first_focus);
        press(&mut window, "enter")?;
        assert_eq!(
            selected.borrow().as_slice(),
            &[SharedString::from("b"), SharedString::from("a")],
        );
        app.quit();
    }
    Ok(())
}

#[test]
fn vertical_navigation_items_and_submenu_are_tab_reachable_and_keyboard_activatable()
-> Result<(), Box<dyn std::error::Error>> {
    verify_keyboard_navigation(NavigationMenuMode::Vertical, false)
}

#[test]
fn horizontal_navigation_items_and_submenu_are_tab_reachable_and_keyboard_activatable()
-> Result<(), Box<dyn std::error::Error>> {
    verify_keyboard_navigation(NavigationMenuMode::Horizontal, false)
}

#[test]
fn collapsed_navigation_submenu_is_tab_reachable_and_keyboard_toggleable()
-> Result<(), Box<dyn std::error::Error>> {
    verify_keyboard_navigation(NavigationMenuMode::Vertical, true)
}
