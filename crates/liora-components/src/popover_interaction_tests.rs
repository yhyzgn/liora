use super::*;
use crate::{Button, DropdownButton, Input, Popconfirm, PortalLayer};
use gpui::{Entity, Focusable, TestAppContext, VisualTestContext, WindowHandle};
use std::cell::RefCell;

struct Surface {
    outside: Entity<Input>,
    inside: Entity<Input>,
    trigger_clicks: Rc<Cell<usize>>,
    content_clicks: Rc<Cell<usize>>,
    close_on_escape: bool,
    close_on_click_outside: bool,
    move_focus: bool,
    split: bool,
    dropdown: bool,
    split_has_action: bool,
    dropdown_disabled: bool,
    replace_on_trigger: bool,
    replacement_entity: Rc<Cell<Option<gpui::EntityId>>>,
    confirm_focus: Rc<RefCell<Option<gpui::FocusHandle>>>,
    confirm_had_focus: Rc<Cell<bool>>,
    editable_trigger: bool,
    show_popup: bool,
    popup_offset: Pixels,
    popconfirm_callbacks: Option<(Rc<Cell<usize>>, Rc<Cell<usize>>)>,
}

impl Render for Surface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        liora_core::render_active_popover_in_window(window, cx);
        let trigger_clicks = self.trigger_clicks.clone();
        let outside = self.outside.clone();
        let move_focus = self.move_focus;
        let replace_on_trigger = self.replace_on_trigger;
        let replacement_entity = self.replacement_entity.clone();
        let trigger = Button::new("Open")
            .id("keyboard-trigger")
            .on_click(move |_, window, cx| {
                trigger_clicks.set(trigger_clicks.get() + 1);
                if move_focus {
                    outside.focus_handle(cx).focus(window, cx);
                }
                if replace_on_trigger {
                    let content: Arc<dyn Fn(&mut Window, &mut Context<PopoverView>) -> AnyElement> =
                        Arc::new(|_, _| {
                            div()
                                .debug_selector(|| "replacement-content".into())
                                .into_any_element()
                        });
                    let replacement = cx.new(|_| {
                        PopoverView::new(
                            content,
                            Bounds {
                                origin: point(px(10.0), px(10.0)),
                                size: gpui::size(px(80.0), px(24.0)),
                            },
                            Placement::Bottom,
                            px(8.0),
                            true,
                            true,
                            "keyboard-popover".into(),
                            None,
                            |_, cx| clear_popover(&"keyboard-popover".into(), cx),
                        )
                    });
                    replacement_entity.set(Some(replacement.entity_id()));
                    set_active_popover("keyboard-popover".into(), replacement.into(), cx);
                }
            });
        let content_clicks = self.content_clicks.clone();
        let inside = self.inside.clone();
        let close_on_click_outside = self.close_on_click_outside;
        let confirm_focus = self.confirm_focus.clone();
        let confirm_had_focus = self.confirm_had_focus.clone();
        let popup = if self.dropdown {
            let split = DropdownButton::new("Split")
                .id("keyboard-popover")
                .split(self.split)
                .disabled(self.dropdown_disabled);
            let split = if self.split_has_action {
                let clicks = self.trigger_clicks.clone();
                let outside = self.outside.clone();
                split.on_click(move |window, cx| {
                    clicks.set(clicks.get() + 1);
                    outside.focus_handle(cx).focus(window, cx);
                })
            } else {
                split
            };
            split.item("Item", |_, _| {}).into_any_element()
        } else if let Some((confirms, cancels)) = &self.popconfirm_callbacks {
            let confirms = confirms.clone();
            let cancels = cancels.clone();
            Popconfirm::new(trigger)
                .id("keyboard-popover")
                .title("Confirm action?")
                .close_on_click_outside(close_on_click_outside)
                .close_on_escape(self.close_on_escape)
                .on_confirm(move |_, _| confirms.set(confirms.get() + 1))
                .on_cancel(move |_, _| cancels.set(cancels.get() + 1))
                .into_any_element()
        } else {
            let trigger = if self.editable_trigger {
                self.outside.clone().into_any_element()
            } else {
                trigger.into_any_element()
            };
            Popover::new(trigger)
                .id("keyboard-popover")
                .close_on_escape(self.close_on_escape)
                .close_on_click_outside(close_on_click_outside)
                .content(move |_, _| {
                    let clicks = content_clicks.clone();
                    let confirm_focus = confirm_focus.clone();
                    let confirm_had_focus = confirm_had_focus.clone();
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            Button::new("Content action")
                                .id("content-action")
                                .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                        )
                        .child(
                            div()
                                .debug_selector(|| "inside-input".into())
                                .child(inside.clone()),
                        )
                        .child(Button::new("Confirm").id("docs-confirm").on_click(
                            move |_, window, cx| {
                                confirm_had_focus.set(
                                    confirm_focus
                                        .borrow()
                                        .as_ref()
                                        .is_some_and(|confirm| confirm.is_focused(window)),
                                );
                                clear_popover(&"keyboard-popover".into(), cx);
                            },
                        ))
                        .child(
                            Button::new("Close")
                                .id("content-close")
                                .on_click(|_, _, cx| clear_popover(&"keyboard-popover".into(), cx)),
                        )
                })
                .into_any_element()
        };
        let content =
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .when(self.show_popup, |s| {
                            s.child(div().flex().mt(self.popup_offset).child(
                                div().debug_selector(|| "fixture-popup".into()).child(popup),
                            ))
                        })
                        .when(!self.editable_trigger, |s| {
                            s.child(
                                div()
                                    .debug_selector(|| "outside-input-host".into())
                                    .child(self.outside.clone()),
                            )
                        }),
                )
                .child(PortalLayer);
        crate::AppWindowFrame::new("Popover interaction", content)
    }
}

struct Harness {
    app: TestAppContext,
    handle: WindowHandle<Surface>,
    window: VisualTestContext,
    trigger_clicks: Rc<Cell<usize>>,
    content_clicks: Rc<Cell<usize>>,
}

impl Harness {
    fn new(close_on_escape: bool, move_focus: bool, split: bool, editable_trigger: bool) -> Self {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let trigger_clicks = Rc::new(Cell::new(0));
        let content_clicks = Rc::new(Cell::new(0));
        let handle = app.open_window(gpui::size(px(600.0), px(400.0)), {
            let trigger_clicks = trigger_clicks.clone();
            let content_clicks = content_clicks.clone();
            move |_, cx| Surface {
                outside: cx.new(|cx| Input::new("", cx).id("outside-input")),
                inside: cx.new(|cx| Input::new("", cx).id("inside-input")),
                trigger_clicks,
                content_clicks,
                close_on_escape,
                close_on_click_outside: true,
                split_has_action: true,
                dropdown_disabled: false,
                replace_on_trigger: false,
                replacement_entity: Rc::new(Cell::new(None)),
                confirm_focus: Rc::new(RefCell::new(None)),
                confirm_had_focus: Rc::new(Cell::new(false)),
                move_focus,
                split,
                dropdown: split,
                editable_trigger,
                show_popup: true,
                popup_offset: px(0.0),
                popconfirm_callbacks: None,
            }
        });
        let window = VisualTestContext::from_window(handle.into(), &app);
        let mut harness = Self {
            app,
            handle,
            window,
            trigger_clicks,
            content_clicks,
        };
        harness.draw();
        harness
    }

    fn draw(&mut self) {
        self.window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        });
    }

    fn press(&mut self, key: &str) {
        self.window.simulate_keystrokes(key);
        self.window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        self.draw();
    }

    fn click(&mut self, id: &'static str) -> Result<(), Box<dyn std::error::Error>> {
        let bounds = self
            .window
            .debug_bounds(id)
            .ok_or_else(|| std::io::Error::other(format!("visible native control: {id}")))?;
        self.window
            .simulate_click(bounds.center(), gpui::Modifiers::none());
        self.draw();
        Ok(())
    }

    fn focus_first(&mut self) -> gpui::FocusHandle {
        let focus = self.window.update(|window, cx| {
            window.focus_next(cx);
            window
                .focused(cx)
                .expect("first real control must be focusable")
        });
        self.draw();
        focus
    }

    fn is_open(&mut self) -> bool {
        self.window
            .update(|_, cx| is_popover_active(&"keyboard-popover".into(), cx))
    }

    fn assert_focus(&mut self, expected: &gpui::FocusHandle) {
        self.window.update(|window, _| {
            assert!(
                expected.is_focused(window),
                "original native focus owner was not restored"
            )
        });
    }
}

#[test]
fn retained_popup_tracks_dark_system_dark_without_losing_input_focus()
-> Result<(), Box<dyn std::error::Error>> {
    use liora_core::{ThemeMode, apply_theme_mode};
    use liora_theme::Theme;

    let mut h = Harness::new(true, false, false, false);
    h.app
        .update(|cx| cx.set_window_appearance(Some(gpui::WindowAppearance::Light)));
    h.window.run_until_parked_with_frame();
    h.window.update(|window, _| {
        assert_eq!(window.appearance(), gpui::WindowAppearance::Light);
    });
    let trigger = h.focus_first();
    h.press("enter");
    assert!(h.is_open());
    h.window.advance_clock(std::time::Duration::from_secs(1));
    h.window.run_until_parked_with_frame();
    h.draw();
    h.click("inside-input")?;
    h.press("a");
    h.press("b");

    let inside = h.handle.read_with(&h.app, |view, _| view.inside.clone())?;
    let input_id = inside.entity_id();
    let input_focus = h.app.read(|cx| inside.focus_handle(cx));
    let value = h.app.read(|cx| inside.read(cx).value());
    assert_eq!(value.as_ref(), "ab");
    h.assert_focus(&input_focus);
    let popup_id = h.window.update(|_, cx| {
        cx.global::<liora_core::ActivePopover>()
            .0
            .iter()
            .find(|entry| entry.id == "keyboard-popover")
            .map(|entry| entry.view.entity_id())
            .ok_or("opened popup missing")
    })?;
    let callbacks = (h.trigger_clicks.get(), h.content_clicks.get());
    assert_eq!(callbacks, (1, 0));

    for (mode, expected) in [
        (ThemeMode::Dark, Theme::dark()),
        (ThemeMode::System, Theme::light()),
        (ThemeMode::Dark, Theme::dark()),
    ] {
        h.window
            .update(|window, cx| apply_theme_mode(window, cx, mode));
        h.window.run_until_parked_with_frame();
        h.draw();
        let panel = h
            .window
            .debug_bounds("liora-popover-content")
            .ok_or("popup panel missing after theme change")?;
        assert!(h.window.debug_bounds("inside-input").is_some());
        h.window.update(|window, cx| {
            assert_eq!(cx.global::<Config>().theme_mode, mode);
            let active = &cx.global::<liora_core::ActivePopover>().0;
            assert_eq!(active.len(), 1);
            assert_eq!(active[0].view.entity_id(), popup_id);
            let bounds = panel.scale(window.scale_factor());
            let glass = expected.glass_surface(liora_theme::GlassSurfaceKind::Popover);
            let quads = window.painted_quads();
            assert!(
                quads.iter().any(|quad| {
                    quad.bounds == bounds
                        && quad.background == gpui::Background::from(glass.background)
                        && !quad.bounds.intersect(&quad.content_mask.bounds).is_empty()
                }),
                "{mode:?}: retained popup did not paint its expected glass background"
            );
            assert!(
                quads.iter().any(|quad| {
                    quad.bounds == bounds
                        && quad.border_color == glass.border
                        && quad.border_widths.top.0 > 0.0
                        && !quad.bounds.intersect(&quad.content_mask.bounds).is_empty()
                }),
                "{mode:?}: retained popup did not paint its expected border"
            );
        });
        assert_eq!(
            h.handle
                .read_with(&h.app, |view, _| view.inside.entity_id())?,
            input_id
        );
        assert_eq!(h.app.read(|cx| inside.read(cx).value()), value);
        h.assert_focus(&input_focus);
        assert_eq!((h.trigger_clicks.get(), h.content_clicks.get()), callbacks);
    }

    h.press("c");
    assert_eq!(h.app.read(|cx| inside.read(cx).value()).as_ref(), "abc");
    h.assert_focus(&input_focus);
    assert_eq!((h.trigger_clicks.get(), h.content_clicks.get()), callbacks);
    h.press("escape");
    assert!(!h.is_open());
    assert!(h.window.debug_bounds("liora-popover-content").is_none());
    h.assert_focus(&trigger);
    assert_eq!(h.app.read(|cx| inside.read(cx).value()).as_ref(), "abc");
    assert_eq!((h.trigger_clicks.get(), h.content_clicks.get()), callbacks);
    h.app.quit();
    Ok(())
}

#[test]
fn open_popover_follows_anchor_movement_and_preserves_escape_focus()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, false, false);
    let trigger = h.focus_first();
    h.press("enter");
    let original_view = h.window.update(|_, cx| {
        cx.global::<liora_core::ActivePopover>().0[0]
            .view
            .entity_id()
    });
    let before = h
        .window
        .debug_bounds("inside-input")
        .ok_or("Popover content input must be painted before moving its anchor")?;
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.popup_offset = px(60.0);
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.draw();
    let after = h
        .window
        .debug_bounds("inside-input")
        .ok_or("Popover content input must remain painted after moving its anchor")?;
    assert_eq!(after.origin.y - before.origin.y, px(60.0));
    h.window.update(|_, cx| {
        assert_eq!(
            cx.global::<liora_core::ActivePopover>().0[0]
                .view
                .entity_id(),
            original_view
        );
    });
    h.assert_focus(&trigger);
    h.click("inside-input")?;
    h.press("escape");
    assert!(!h.is_open());
    h.assert_focus(&trigger);
    h.app.quit();
    Ok(())
}

#[test]
fn unmounting_anchor_clears_retained_popover_and_its_backdrop()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(false, false, false, false);
    h.handle
        .update(&mut h.app, |view, _, _| view.close_on_click_outside = false)
        .unwrap();
    h.draw();
    h.click("keyboard-trigger")?;
    h.click("inside-input")?;
    let retained_view = h
        .window
        .update(|_, cx| cx.global::<liora_core::ActivePopover>().0[0].view.clone());
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.show_popup = false;
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.draw();
    assert!(!h.is_open(), "unmounted anchor left its popover registered");
    assert!(h.window.debug_bounds("inside-input").is_none());
    h.click("outside-input-host")?;
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))
        .unwrap();
    h.assert_focus(&outside);
    drop(retained_view);
    h.app.quit();
    Ok(())
}

#[test]
fn keyboard_button_opens_once_and_escape_reaches_trigger_and_content()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, false, false);
    let trigger = h.focus_first();
    h.press("ctrl-enter");
    assert!(!h.is_open());
    assert_eq!(h.trigger_clicks.get(), 0);
    for key in ["enter", "space"] {
        h.press(key);
        assert!(
            h.is_open(),
            "{key} on the actual Button did not open Popover"
        );
        h.assert_focus(&trigger);
        h.press("escape");
        assert!(!h.is_open(), "Escape from trigger did not close Popover");
        h.assert_focus(&trigger);
    }
    assert_eq!(h.trigger_clicks.get(), 2);
    h.press("enter");
    h.click("content-action")?;
    assert_eq!(h.content_clicks.get(), 1);
    h.press("escape");
    assert!(
        !h.is_open(),
        "Escape from interactive content did not close Popover"
    );
    h.assert_focus(&trigger);
    h.press("tab");
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))
        .unwrap();
    h.assert_focus(&outside);
    h.app.quit();
    Ok(())
}

#[test]
fn escape_policy_applies_from_trigger_button_and_input_content()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(false, false, false, false);
    let trigger = h.focus_first();
    h.press("enter");
    assert!(h.is_open());
    h.press("escape");
    assert!(h.is_open());
    h.assert_focus(&trigger);
    h.click("content-action")?;
    h.press("escape");
    assert!(h.is_open());
    h.click("inside-input")?;
    h.press("escape");
    assert!(h.is_open());
    h.click("content-close")?;
    assert!(!h.is_open());
    h.assert_focus(&trigger);
    assert_eq!(h.trigger_clicks.get(), 1);
    assert_eq!(h.content_clicks.get(), 1);
    h.app.quit();
    Ok(())
}

#[test]
fn pointer_and_manual_clear_restore_focus_without_stealing_unrelated_focus()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, false, false);
    h.click("keyboard-trigger")?;
    assert!(h.is_open());
    let trigger = h
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("pointer-opened Popover trigger must receive focus before testing restoration")?;
    h.click("content-close")?;
    assert!(!h.is_open());
    h.assert_focus(&trigger);
    h.click("keyboard-trigger")?;
    h.click("inside-input")?;
    h.press("escape");
    assert!(!h.is_open());
    h.assert_focus(&trigger);
    h.click("keyboard-trigger")?;
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))
        .unwrap();
    h.window.update(|window, cx| {
        outside.focus(window, cx);
        clear_popover(&"keyboard-popover".into(), cx);
    });
    h.draw();
    h.assert_focus(&outside);
    h.click("keyboard-trigger")?;
    h.window
        .simulate_click(point(px(580.0), px(380.0)), gpui::Modifiers::none());
    h.draw();
    assert!(!h.is_open(), "outside pointer click must still dismiss");
    assert_eq!(h.trigger_clicks.get(), 4);
    h.app.quit();
    Ok(())
}

#[test]
fn keyboard_activation_keeps_origin_when_user_callback_moves_focus()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, true, false, false);
    let trigger = h.focus_first();
    h.press("enter");
    assert!(
        h.is_open(),
        "deferred activation lost the actual Button dispatch path"
    );
    assert_eq!(h.trigger_clicks.get(), 1);
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))
        .unwrap();
    h.assert_focus(&outside);
    h.click("content-close")?;
    assert!(!h.is_open());
    h.assert_focus(&trigger);
    h.app.quit();
    Ok(())
}

#[test]
fn split_dropdown_tab_order_and_escape_return_to_the_toggle()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, true, false);
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))
        .unwrap();

    h.press("tab");
    let primary = h
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("Tab must reach the split primary")?;
    h.press("tab");
    let toggle = h
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("Tab must reach the split toggle")?;
    h.press("enter");
    assert!(h.is_open(), "the second Tab stop must open the menu");
    assert_eq!(h.trigger_clicks.get(), 0);
    h.press("escape");
    assert!(!h.is_open());
    h.assert_focus(&toggle);

    h.press("tab");
    h.assert_focus(&outside);
    h.press("shift-tab");
    h.assert_focus(&toggle);
    h.press("shift-tab");
    h.assert_focus(&primary);
    h.press("enter");
    assert_eq!(h.trigger_clicks.get(), 1);
    assert!(
        !h.is_open(),
        "the first Tab stop must only run the primary action"
    );
    h.app.quit();
    Ok(())
}

#[test]
fn split_primary_never_opens_and_arrow_opens_with_or_without_callback()
-> Result<(), Box<dyn std::error::Error>> {
    for has_action in [true, false] {
        let mut h = Harness::new(true, false, true, false);
        h.handle
            .update(&mut h.app, |view, _, cx| {
                view.split_has_action = has_action;
                cx.notify();
            })
            .unwrap();
        h.draw();
        let primary = h.focus_first();
        for key in ["enter", "space"] {
            h.click("keyboard-popover-main-action")?;
            assert!(
                !h.is_open(),
                "split primary pointer click opened menu; callback={has_action}"
            );
            h.window.update(|window, cx| primary.focus(window, cx));
            h.draw();
            h.press(key);
            assert!(
                !h.is_open(),
                "split primary {key} opened menu; callback={has_action}"
            );
            h.click("keyboard-popover-toggle")?;
            assert!(h.is_open(), "split arrow pointer click did not open menu");
            h.press("escape");
            assert!(!h.is_open());
            h.press(key);
            assert!(
                h.is_open(),
                "split arrow {key} did not open menu; callback={has_action}"
            );
            h.press("escape");
            assert!(!h.is_open());
        }
        assert_eq!(h.trigger_clicks.get(), if has_action { 4 } else { 0 });
        h.app.quit();
    }
    Ok(())
}

#[test]
fn disabling_focused_split_dropdown_releases_native_focus() -> Result<(), Box<dyn std::error::Error>>
{
    let mut h = Harness::new(true, false, true, false);
    h.click("keyboard-popover-toggle")?;
    let toggle = h
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("toggle receives pointer focus")?;
    assert!(h.is_open());
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.dropdown_disabled = true;
            cx.notify();
        })
        .unwrap();
    h.draw();
    assert!(!h.is_open());
    h.window.update(|window, _| {
        assert!(
            !toggle.is_focused(window),
            "disabled trigger retained native focus"
        );
    });
    h.app.quit();
    Ok(())
}

#[test]
fn disabled_split_dropdown_blocks_both_segments_then_recovers()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, true, false);
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.dropdown_disabled = true;
            cx.notify();
        })
        .unwrap();
    h.draw();
    for segment in ["keyboard-popover-main-action", "keyboard-popover-toggle"] {
        h.click(segment)?;
        assert_eq!(
            h.trigger_clicks.get(),
            0,
            "disabled split primary must be inert"
        );
        assert!(
            !h.is_open(),
            "disabled split segment must not open the menu"
        );
    }
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.dropdown_disabled = false;
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.click("keyboard-popover-main-action")?;
    assert_eq!(h.trigger_clicks.get(), 1);
    assert!(
        !h.is_open(),
        "reenabled primary must keep its separate action"
    );
    h.click("keyboard-popover-toggle")?;
    assert!(h.is_open(), "reenabled toggle must open the menu");
    assert_eq!(h.trigger_clicks.get(), 1, "toggle must not invoke primary");
    h.app.quit();
    Ok(())
}

#[test]
fn non_split_dropdown_button_opens_from_keyboard_and_returns_focus_on_escape()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, false, false);
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.dropdown = true;
            cx.notify();
        })
        .unwrap();
    h.draw();
    let trigger = h.focus_first();
    h.press("enter");
    assert!(
        h.is_open(),
        "keyboard activation must open a non-split DropdownButton"
    );
    assert!(
        h.window.debug_bounds("dropdown-menu-viewport").is_some(),
        "the opened DropdownButton must render its menu viewport"
    );
    h.press("escape");
    assert!(!h.is_open(), "Escape must dismiss the DropdownButton menu");
    h.assert_focus(&trigger);
    h.app.quit();
    Ok(())
}

#[test]
fn editable_trigger_does_not_acquire_button_keyboard_semantics() {
    let mut h = Harness::new(true, false, false, true);
    h.focus_first();
    h.press("space");
    assert_eq!(
        h.handle
            .read_with(&h.app, |view, cx| view.outside.read(cx).value())
            .unwrap()
            .as_ref(),
        " ",
        "Space must reach the editable trigger"
    );
    h.press("x");
    assert_eq!(
        h.handle
            .read_with(&h.app, |view, cx| view.outside.read(cx).value())
            .unwrap()
            .as_ref(),
        " x",
        "visible text must reach the editable trigger"
    );
    h.press("enter");
    assert!(
        !h.is_open(),
        "typing keys in editable trigger must not activate Popover"
    );
    h.app.quit();
}

#[test]
fn synchronous_activation_preserves_same_id_callback_replacement()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, false, false);
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.replace_on_trigger = true;
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.focus_first();
    h.press("enter");
    assert_eq!(h.trigger_clicks.get(), 1);
    let expected = h
        .handle
        .read_with(&h.app, |view, _| view.replacement_entity.get())
        .unwrap()
        .ok_or("trigger callback must record the replacement Popover identity")?;
    h.window.update(|_, cx| {
        let active = cx
            .global::<liora_core::ActivePopover>()
            .0
            .iter()
            .find(|entry| entry.id == "keyboard-popover")
            .map(|entry| entry.view.entity_id());
        assert_eq!(
            active,
            Some(expected),
            "activation dispatched after the user callback replaced its Popover"
        );
    });
    h.app.quit();
    Ok(())
}

#[test]
fn nonsplit_dropdown_opens_from_whole_button_by_keyboard_and_pointer()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, true, false);
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.split = false;
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.focus_first();
    for key in ["enter", "space"] {
        h.press(key);
        assert!(h.is_open(), "non-split {key} did not open the menu");
        h.press("escape");
        assert!(!h.is_open());
    }
    h.click("fixture-popup")?;
    assert!(h.is_open(), "non-split pointer click did not open the menu");
    h.app.quit();
    Ok(())
}

#[test]
fn docs_confirm_pointer_close_restores_focus_with_both_dismissals_disabled()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(false, false, false, false);
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.close_on_click_outside = false;
            cx.notify();
        })
        .unwrap();
    h.draw();
    let trigger = h.focus_first();
    h.press("enter");
    h.press("escape");
    assert!(h.is_open(), "Escape disabled by manual-close policy");
    h.window
        .simulate_click(point(px(580.0), px(380.0)), gpui::Modifiers::none());
    h.draw();
    assert!(
        h.is_open(),
        "outside dismissal disabled by manual-close policy"
    );
    h.assert_focus(&trigger);
    let bounds = h
        .window
        .debug_bounds("docs-confirm")
        .ok_or("Docs-style Confirm rendered")?;
    h.window.simulate_mouse_down(
        bounds.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    let confirm = h
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("Confirm received native pointer focus")?;
    assert_ne!(
        confirm, trigger,
        "pointer press must focus Confirm before its clear callback"
    );
    h.handle
        .update(&mut h.app, |view, _, _| {
            *view.confirm_focus.borrow_mut() = Some(confirm)
        })
        .unwrap();
    h.window.simulate_mouse_up(
        bounds.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    h.draw();
    assert!(
        !h.is_open(),
        "Confirm must call the public clear_popover path"
    );
    assert!(
        h.handle
            .read_with(&h.app, |view, _| view.confirm_had_focus.get())
            .unwrap(),
        "Confirm must own native focus before clearing"
    );
    h.assert_focus(&trigger);
    h.app.quit();
    Ok(())
}

#[test]
fn disabled_outside_dismissal_blank_press_and_release_preserve_external_focus() {
    let mut h = Harness::new(true, false, false, false);
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.close_on_click_outside = false;
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.focus_first();
    h.press("enter");
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))
        .unwrap();
    h.window.update(|window, cx| outside.focus(window, cx));
    h.draw();
    let blank = point(px(580.0), px(380.0));
    h.window
        .simulate_mouse_down(blank, gpui::MouseButton::Left, gpui::Modifiers::none());
    h.assert_focus(&outside);
    h.window
        .simulate_mouse_up(blank, gpui::MouseButton::Left, gpui::Modifiers::none());
    h.draw();
    assert!(h.is_open(), "outside=false must leave the Popover open");
    h.assert_focus(&outside);
    h.window
        .update(|_, cx| clear_popover(&"keyboard-popover".into(), cx));
    h.draw();
    assert!(!h.is_open());
    h.assert_focus(&outside);
    h.app.quit();
}

#[test]
fn same_id_replacement_does_not_restore_old_trigger_from_focused_content()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(true, false, false, false);
    let trigger = h.focus_first();
    h.press("enter");
    h.click("inside-input")?;
    let old_content = h
        .handle
        .read_with(&h.app, |view, cx| view.inside.focus_handle(cx))
        .unwrap();
    h.assert_focus(&old_content);
    let (replacement_input, replacement_focus) = h.window.update(|_, cx| {
        let input = cx.new(|cx| Input::new("replacement", cx).id("replacement-input"));
        let focus = input.read(cx).focus_handle(cx);
        (input, focus)
    });
    let replacement_id = h.window.update(|_, cx| {
        let content: Arc<dyn Fn(&mut Window, &mut Context<PopoverView>) -> AnyElement> =
            Arc::new(move |_, _| {
                div()
                    .debug_selector(|| "replacement-input-host".into())
                    .child(replacement_input.clone())
                    .into_any_element()
            });
        let replacement = cx.new(|_| {
            PopoverView::new(
                content,
                Bounds {
                    origin: point(px(10.0), px(10.0)),
                    size: gpui::size(px(80.0), px(24.0)),
                },
                Placement::Bottom,
                px(8.0),
                true,
                true,
                "keyboard-popover".into(),
                None,
                |_, cx| clear_popover(&"keyboard-popover".into(), cx),
            )
        });
        let id = replacement.entity_id();
        set_active_popover("keyboard-popover".into(), replacement.into(), cx);
        id
    });
    h.assert_focus(&old_content);
    h.window.update(|window, _| {
        assert!(
            !trigger.is_focused(window),
            "replacement must not restore the retired trigger"
        )
    });
    h.draw();
    h.click("replacement-input-host")?;
    h.assert_focus(&replacement_focus);
    h.window.update(|_, cx| {
        let active = cx
            .global::<liora_core::ActivePopover>()
            .0
            .iter()
            .find(|entry| entry.id == "keyboard-popover")
            .map(|entry| entry.view.entity_id());
        assert_eq!(active, Some(replacement_id));
    });
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.show_popup = false;
            cx.notify();
        })
        .unwrap();
    h.draw();
    h.draw();
    assert!(
        h.is_open(),
        "retired anchor cleared its same-id replacement"
    );
    assert!(h.window.debug_bounds("replacement-input-host").is_some());
    h.assert_focus(&replacement_focus);
    h.app.quit();
    Ok(())
}

#[gpui::test]
fn shared_popover_mutations_repaint_without_extra_input(cx: &mut TestAppContext) {
    struct Probe(&'static str);
    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let name = self.0;
            div()
                .debug_selector(move || name.into())
                .w(px(40.0))
                .h(px(20.0))
        }
    }
    struct Root(Rc<Cell<usize>>);
    impl Render for Root {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.set(self.0.get() + 1);
            liora_core::render_active_popover_in_window(window, cx);
            div().size_full().child(PortalLayer)
        }
    }
    cx.update(crate::init_liora);
    let renders = Rc::new(Cell::new(0));
    let root = cx.add_window(|_, _| Root(renders.clone()));
    let mut window = VisualTestContext::from_window(root.into(), cx);
    window.update(|window, cx| window.draw(cx));
    let notifications = Rc::new(Cell::new(0));
    let observed = notifications.clone();
    let _subscription = cx.update(|cx| {
        cx.observe_global::<liora_core::ActivePopover>(move |_| {
            observed.set(observed.get() + 1);
        })
    });
    let first = cx.new(|_| Probe("mutation-first"));
    let replacement = cx.new(|_| Probe("mutation-replacement"));
    let second = cx.new(|_| Probe("mutation-second"));
    let id: SharedString = "mutation-popover".into();
    cx.update(|cx| set_active_popover(id.clone(), first.into(), cx));
    cx.run_until_parked_with_frame();
    // Observe the naturally painted frame: no draw, refresh, or input follows mutations.
    assert!(window.debug_bounds("mutation-first").is_some());
    let before_noop = (renders.get(), notifications.get());
    cx.update(|cx| clear_popover(&"missing-popover".into(), cx));
    cx.run_until_parked_with_frame();
    assert_eq!(
        (renders.get(), notifications.get()),
        before_noop,
        "missing-ID clear dirtied or notified"
    );
    cx.update(|cx| set_active_popover(id.clone(), replacement.into(), cx));
    cx.run_until_parked_with_frame();
    assert!(window.debug_bounds("mutation-first").is_none());
    assert!(window.debug_bounds("mutation-replacement").is_some());
    cx.update(|cx| clear_popover(&id, cx));
    cx.run_until_parked_with_frame();
    assert!(window.debug_bounds("mutation-replacement").is_none());
    cx.update(|cx| set_active_popover(id.clone(), second.into(), cx));
    cx.run_until_parked_with_frame();
    assert!(window.debug_bounds("mutation-second").is_some());
    cx.update(liora_core::clear_active_popover);
    cx.run_until_parked_with_frame();
    assert!(window.debug_bounds("mutation-second").is_none());
    let before_noop = (renders.get(), notifications.get());
    cx.update(|cx| {
        clear_popover(&id, cx);
        liora_core::clear_active_popover(cx);
    });
    cx.run_until_parked_with_frame();
    assert_eq!(
        (renders.get(), notifications.get()),
        before_noop,
        "empty clears dirtied or notified"
    );
}

#[test]
fn popconfirm_tab_reaches_actions_before_the_adjacent_editor() {
    let mut h = Harness::new(true, false, false, false);
    let confirms = Rc::new(Cell::new(0));
    let cancels = Rc::new(Cell::new(0));
    h.handle
        .update(&mut h.app, |view, _, cx| {
            view.popconfirm_callbacks = Some((confirms.clone(), cancels.clone()));
            cx.notify();
        })
        .unwrap();
    h.draw();
    let trigger = h.focus_first();
    // Adjacent controls occur before the portal in the native tab order.
    for (tabs, expected) in [(1, (0, 1)), (2, (1, 1))] {
        h.press("enter");
        assert!(h.is_open());
        h.press("tab");
        h.press("shift-tab");
        h.assert_focus(&trigger);
        for _ in 0..tabs {
            h.press("tab");
        }
        h.press("enter");
        assert_eq!((confirms.get(), cancels.get()), expected);
        assert!(!h.is_open());
        h.assert_focus(&trigger);
    }
    h.app.quit();
}

#[test]
fn popconfirm_tracks_theme_until_its_focused_anchor_is_removed()
-> Result<(), Box<dyn std::error::Error>> {
    let mut h = Harness::new(false, false, false, false);
    let confirms = Rc::new(Cell::new(0));
    let cancels = Rc::new(Cell::new(0));
    h.handle.update(&mut h.app, |view, _, cx| {
        view.popconfirm_callbacks = Some((confirms.clone(), cancels.clone()));
        view.close_on_click_outside = false;
        cx.notify();
    })?;
    h.draw();
    let trigger = h.focus_first();
    h.press("enter");
    h.press("tab");
    let (popup, cancel) = h.window.update(|window, cx| {
        assert!(!trigger.is_focused(window));
        (
            cx.global::<liora_core::ActivePopover>().0[0].view.clone(),
            window.focused(cx).unwrap(),
        )
    });
    // The retained content must resolve the current warning ink on each render.
    for theme in [
        liora_theme::Theme::light(),
        liora_theme::Theme::dark(),
        liora_theme::Theme::light(),
    ] {
        let (_, warning) = crate::tag::TagType::Warning.subtle_colors(&theme);
        h.window
            .update(|_, cx| cx.global_mut::<Config>().theme = theme);
        h.draw();
        h.assert_focus(&cancel);
        h.window.update(|window, cx| {
            assert_eq!(
                cx.global::<liora_core::ActivePopover>().0[0]
                    .view
                    .entity_id(),
                popup.entity_id()
            );
            assert!(
                window
                    .debug_bounds(&format!("popconfirm-warning-{warning:?}"))
                    .is_some(),
                "warning color stayed on the previous theme"
            );
        });
    }
    // Removing the trigger must retire even a non-dismissible, retained overlay.
    h.handle.update(&mut h.app, |view, _, cx| {
        view.show_popup = false;
        cx.notify();
    })?;
    h.draw();
    h.draw();
    assert!(!h.is_open());
    for id in [
        "popconfirm-cancel",
        "popconfirm-confirm",
        "liora-popover-content",
    ] {
        assert!(h.window.debug_bounds(id).is_none());
    }
    h.click("outside-input-host")?;
    let outside = h
        .handle
        .read_with(&h.app, |view, cx| view.outside.focus_handle(cx))?;
    h.assert_focus(&outside);
    assert_eq!((confirms.get(), cancels.get()), (0, 0));
    drop(popup);
    h.app.quit();
    Ok(())
}

#[test]
fn popconfirm_escape_from_trigger_respects_default_and_disabled_policy() {
    for close_on_escape in [true, false] {
        let mut h = Harness::new(close_on_escape, false, false, false);
        let confirms = Rc::new(Cell::new(0));
        let cancels = Rc::new(Cell::new(0));
        h.handle
            .update(&mut h.app, |view, _, cx| {
                view.popconfirm_callbacks = Some((confirms.clone(), cancels.clone()));
                cx.notify();
            })
            .unwrap();
        h.draw();
        let trigger = h.focus_first();
        h.press("enter");
        assert!(h.is_open());
        h.assert_focus(&trigger);
        h.press("escape");
        assert_eq!(h.is_open(), !close_on_escape);
        h.assert_focus(&trigger);
        assert_eq!(confirms.get(), 0);
        assert_eq!(cancels.get(), 0);
        h.app.quit();
    }
}

#[test]
fn popover_opened_in_one_window_is_absent_from_other_windows_and_closes_cleanly()
-> Result<(), Box<dyn std::error::Error>> {
    struct OtherWindow;
    impl Render for OtherWindow {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_popover_in_window(window, cx);
            div().size_full().child(PortalLayer)
        }
    }
    let mut h = Harness::new(true, false, false, false);
    let handle = h
        .app
        .open_window(gpui::size(px(600.0), px(400.0)), |_, _| OtherWindow);
    let mut other = VisualTestContext::from_window(handle.into(), &h.app);
    h.click("keyboard-trigger")?;
    other.update(|window, cx| window.draw(cx));
    assert!(h.window.debug_bounds("inside-input").is_some());
    assert!(other.debug_bounds("inside-input").is_none());
    h.press("escape");
    assert!(!h.is_open());
    h.click("keyboard-trigger")?;
    let retained = h
        .window
        .update(|_, cx| cx.global::<liora_core::ActivePopover>().0[0].view.clone());
    h.window.update(|window, _| window.remove_window());
    other.update(|window, cx| {
        window.draw(cx);
        assert!(!is_popover_active(&"keyboard-popover".into(), cx));
    });
    assert!(other.debug_bounds("inside-input").is_none());
    drop(retained);
    h.app.quit();
    Ok(())
}
