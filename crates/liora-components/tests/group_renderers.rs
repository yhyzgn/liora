use gpui::{
    AnyElement, AppContext, Context, Entity, FocusHandle, Focusable, Hsla, IntoElement, Modifiers,
    Render, SharedString, TestAppContext, VisualTestContext, Window, div, prelude::*, px, rgb,
};
use liora_components::{
    CheckboxGroup, CheckboxGroupLayout, RadioGroup, RadioGroupLayout, init_liora,
};
use std::{cell::RefCell, collections::BTreeMap, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Rows = Rc<RefCell<BTreeMap<usize, Row>>>;
type Changes = Rc<RefCell<Vec<Change>>>;
type CallbackErrors = Rc<RefCell<Option<String>>>;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    index: usize,
    label: SharedString,
    selected: bool,
    disabled: bool,
}

#[derive(Debug, PartialEq)]
enum Change {
    Checkbox(Vec<usize>),
    Radio(usize),
}

enum Group {
    Checkbox(Entity<CheckboxGroup>),
    Radio(Entity<RadioGroup>),
}

impl Group {
    fn element(&self) -> AnyElement {
        match self {
            Self::Checkbox(group) => group.clone().into_any_element(),
            Self::Radio(group) => group.clone().into_any_element(),
        }
    }
}

struct Surface {
    enabled: Group,
    disabled: Group,
    after: FocusHandle,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("renderer-test-host")
            .on_key_down(|event, window, cx| {
                if event.keystroke.key == "tab" && event.keystroke.modifiers == Modifiers::none() {
                    window.focus_next(cx);
                    cx.stop_propagation();
                }
            })
            .w(px(500.))
            .flex()
            .flex_col()
            .gap_4()
            .child(self.enabled.element())
            .child(self.disabled.element())
            .child(div().h(px(20.)).track_focus(&self.after).tab_index(0))
    }
}

fn selector(disabled: bool, index: usize) -> &'static str {
    match (disabled, index) {
        (false, 0) => "enabled-first",
        (false, _) => "enabled-second",
        (true, 0) => "disabled-first",
        (true, _) => "disabled-second",
    }
}

fn color(selected: bool, disabled: bool) -> Hsla {
    match (selected, disabled) {
        (false, false) => rgb(0x128a73).into(),
        (true, false) => rgb(0xb137d9).into(),
        (false, true) => rgb(0x987423).into(),
        (true, true) => rgb(0x2a59bf).into(),
    }
}

fn render_row(row: Row, disabled_instance: bool, rows: &Rows) -> AnyElement {
    let selector = selector(disabled_instance, row.index);
    let element = div()
        .debug_selector(move || selector.into())
        .w(px(100.))
        .h(px(24.))
        .bg(color(row.selected, row.disabled))
        .child(row.label.clone())
        .into_any_element();
    rows.borrow_mut().insert(row.index, row);
    element
}

fn checkbox_group(
    cx: &mut Context<CheckboxGroup>,
    layout: CheckboxGroupLayout,
    disabled: bool,
    changes: Changes,
    callback_errors: CallbackErrors,
) -> CheckboxGroup {
    let owner = cx.weak_entity();
    CheckboxGroup::new(vec!["Same", "Same"], vec![1], cx)
        .layout(layout)
        .disabled(disabled, cx)
        .on_change(move |value, window, cx| {
            let Some(group) = owner.upgrade() else {
                *callback_errors.borrow_mut() = Some("mounted checkbox group was dropped".into());
                return;
            };
            let group = group.read(cx);
            assert_eq!(group.layout_kind(), layout);
            assert!(group.focus_handle(cx).contains_focused(window, cx));
            changes.borrow_mut().push(Change::Checkbox(value));
        })
}

fn group(
    app: &mut TestAppContext,
    multiple: bool,
    layout: usize,
    disabled: bool,
    rows: Rows,
    changes: Changes,
    callback_errors: CallbackErrors,
) -> Group {
    if multiple {
        Group::Checkbox(app.new(move |cx| {
            let layout = [
                CheckboxGroupLayout::Vertical,
                CheckboxGroupLayout::Horizontal,
                CheckboxGroupLayout::Button,
            ][layout];
            checkbox_group(cx, layout, disabled, changes, callback_errors).option_renderer(
                move |option| {
                    render_row(
                        Row {
                            index: option.index,
                            label: option.label,
                            selected: option.selected,
                            disabled: option.disabled,
                        },
                        disabled,
                        &rows,
                    )
                },
            )
        }))
    } else {
        Group::Radio(app.new(move |cx| {
            RadioGroup::new(vec!["Same", "Same"], 1, cx)
                .layout(
                    [
                        RadioGroupLayout::Vertical,
                        RadioGroupLayout::Horizontal,
                        RadioGroupLayout::Button,
                    ][layout],
                )
                .disabled(disabled)
                .on_change(move |value, _, _| changes.borrow_mut().push(Change::Radio(value)))
                .option_renderer(move |option| {
                    render_row(
                        Row {
                            index: option.index,
                            label: option.label,
                            selected: option.selected,
                            disabled: option.disabled,
                        },
                        disabled,
                        &rows,
                    )
                })
        }))
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn assert_rows(
    window: &mut VisualTestContext,
    rows: &Rows,
    disabled: bool,
    selected: &[usize],
) -> TestResult {
    let (scale, quads) = window.update(|window, _| (window.scale_factor(), window.painted_quads()));
    assert_eq!(rows.borrow().len(), 2);
    for index in 0..2 {
        let expected = Row {
            index,
            label: "Same".into(),
            selected: selected.contains(&index),
            disabled,
        };
        assert_eq!(rows.borrow().get(&index), Some(&expected));
        let bounds = window
            .debug_bounds(selector(disabled, index))
            .ok_or("caller-owned option bounds missing")?
            .scale(scale);
        assert!(bounds.size.width > px(0.).scale(scale));
        assert!(bounds.size.height > px(0.).scale(scale));
        assert!(
            quads.iter().any(|quad| {
                quad.bounds == bounds
                    && quad.background.as_solid() == Some(color(expected.selected, disabled))
            }),
            "caller-owned option paint disagrees: {expected:?}"
        );
    }
    Ok(())
}

fn click(window: &mut VisualTestContext, selector: &'static str) -> TestResult {
    let bounds = window
        .debug_bounds(selector)
        .ok_or("click target missing")?;
    window.simulate_click(bounds.center(), Modifiers::none());
    draw(window);
    Ok(())
}

fn assert_case(multiple: bool, layout: usize) -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let callback_errors = CallbackErrors::default();
    let enabled_rows = Rows::default();
    let disabled_rows = Rows::default();
    let changes = Changes::default();
    let enabled = group(
        &mut app,
        multiple,
        layout,
        false,
        enabled_rows.clone(),
        changes.clone(),
        callback_errors.clone(),
    );
    let disabled = group(
        &mut app,
        multiple,
        layout,
        true,
        disabled_rows.clone(),
        changes.clone(),
        callback_errors.clone(),
    );
    let handle = app.add_window(move |_, cx| Surface {
        enabled,
        disabled,
        after: cx.focus_handle().tab_stop(true),
    });
    let root = handle.entity(&app)?;
    let after = app.read(|cx| root.read(cx).after.clone());
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    assert_rows(&mut window, &enabled_rows, false, &[1])?;
    assert_rows(&mut window, &disabled_rows, true, &[1])?;
    assert!(changes.borrow().is_empty());
    click(&mut window, "enabled-first")?;
    take_callback_error(&callback_errors)?;
    let selected: &[usize] = if multiple { &[0, 1] } else { &[0] };
    let expected = if multiple {
        Change::Checkbox(vec![0, 1])
    } else {
        Change::Radio(0)
    };
    assert_eq!(*changes.borrow(), [expected]);
    assert_rows(&mut window, &enabled_rows, false, selected)?;
    for _ in 0..if multiple { 2 } else { 1 } {
        window.simulate_keystrokes("tab");
    }
    draw(&mut window);
    window.update(|window, _| assert!(after.is_focused(window)));
    assert_rows(&mut window, &enabled_rows, false, selected)?;
    assert_rows(&mut window, &disabled_rows, true, &[1])?;
    click(&mut window, "disabled-first")?;
    take_callback_error(&callback_errors)?;
    assert_rows(&mut window, &enabled_rows, false, selected)?;
    assert_rows(&mut window, &disabled_rows, true, &[1])?;
    assert_eq!(changes.borrow().len(), 1);
    window.update(|window, _| assert!(after.is_focused(window)));
    app.quit();
    Ok(())
}

fn assert_checkbox_keyboard(layout: CheckboxGroupLayout, styled: bool) -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let callback_errors = CallbackErrors::default();
    let changes = Changes::default();
    let observed = changes.clone();
    let callback_errors_for_host = callback_errors.clone();
    let handle = app.add_window(move |_, cx| {
        let group = checkbox_group(cx, layout, false, observed, callback_errors_for_host);
        if styled { group.card_options() } else { group }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    window.update(|window, cx| window.focus_next(cx));
    draw(&mut window);
    assert!(changes.borrow().is_empty());
    for (key, selected) in [("space", vec![0, 1]), ("enter", vec![1])] {
        window.simulate_keystrokes(key);
        take_callback_error(&callback_errors)?;
        assert_eq!(*changes.borrow(), [Change::Checkbox(selected)]);
        changes.borrow_mut().clear();
        let keystroke = window
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
            .map_err(std::io::Error::other)?;
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        draw(&mut window);
        assert!(changes.borrow().is_empty(), "{key} release toggled twice");
    }
    app.quit();
    Ok(())
}

fn take_callback_error(callback_errors: &CallbackErrors) -> TestResult {
    if let Some(error) = callback_errors.borrow_mut().take() {
        return Err(std::io::Error::other(error).into());
    }
    Ok(())
}

#[test]
fn child_checkbox_keyboard_callback_can_read_its_group() -> TestResult {
    assert_checkbox_keyboard(CheckboxGroupLayout::Vertical, false)?;
    assert_checkbox_keyboard(CheckboxGroupLayout::Horizontal, false)?;
    Ok(())
}

struct DisabledDefaultCheckboxSurface {
    before: FocusHandle,
    group: Entity<CheckboxGroup>,
    after: FocusHandle,
}

impl Render for DisabledDefaultCheckboxSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("disabled-default-before")
                    .track_focus(&self.before)
                    .tab_index(0),
            )
            .child(
                div()
                    .debug_selector(|| "disabled-default-group".into())
                    .child(self.group.clone()),
            )
            .child(
                div()
                    .id("disabled-default-after")
                    .track_focus(&self.after)
                    .tab_index(0),
            )
    }
}

#[test]
fn disabled_default_checkbox_group_ignores_pointer_and_skips_tab_children() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let changes = Changes::default();
    let observed = changes.clone();
    let group = app.new(|cx| {
        CheckboxGroup::new(vec!["First", "Second"], vec![1], cx)
            .disabled(true, cx)
            .on_change(move |value, _, _| observed.borrow_mut().push(Change::Checkbox(value)))
    });
    let handle = app.add_window(move |_, cx| DisabledDefaultCheckboxSurface {
        before: cx.focus_handle().tab_stop(true),
        group,
        after: cx.focus_handle().tab_stop(true),
    });
    let root = handle.entity(&app)?;
    let (before, after) = root.read_with(&app, |surface, _| {
        (surface.before.clone(), surface.after.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    let group_bounds = window
        .debug_bounds("disabled-default-group")
        .ok_or("disabled CheckboxGroup bounds missing")?;
    window.simulate_click(
        group_bounds.origin + gpui::point(px(4.0), px(4.0)),
        Modifiers::none(),
    );
    draw(&mut window);
    assert!(
        changes.borrow().is_empty(),
        "disabled pointer changed selection"
    );

    window.update(|window, cx| {
        window.focus(&before, cx);
        window.focus_next(cx);
    });
    draw(&mut window);
    window.update(|window, _| assert!(after.is_focused(window)));
    window.simulate_keystrokes("space enter");
    draw(&mut window);
    assert!(
        changes.borrow().is_empty(),
        "disabled keyboard changed selection"
    );
    app.quit();
    Ok(())
}

#[test]
fn button_and_styled_checkbox_keyboard_callbacks_can_read_their_group() -> TestResult {
    assert_checkbox_keyboard(CheckboxGroupLayout::Button, false)?;
    assert_checkbox_keyboard(CheckboxGroupLayout::Vertical, true)?;
    assert_checkbox_keyboard(CheckboxGroupLayout::Horizontal, true)?;
    Ok(())
}

#[test]
fn custom_option_metadata_and_paint_follow_selection_and_survive_focus_transfer() -> TestResult {
    for multiple in [true, false] {
        for layout in 0..3 {
            assert_case(multiple, layout)?;
        }
    }
    Ok(())
}

struct RadioKeyboardSurface {
    before: FocusHandle,
    enabled: Entity<RadioGroup>,
    disabled: Entity<RadioGroup>,
    after: FocusHandle,
}

impl Render for RadioKeyboardSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("radio-keyboard-test-host")
            .on_key_down(|event, window, cx| {
                if event.keystroke.key == "tab"
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.alt
                    && !event.keystroke.modifiers.platform
                    && !event.keystroke.modifiers.function
                {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            })
            .w(px(500.))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .id("radio-before")
                    .track_focus(&self.before)
                    .tab_index(0),
            )
            .child(self.enabled.clone())
            .child(self.disabled.clone())
            .child(
                div()
                    .id("radio-after")
                    .track_focus(&self.after)
                    .tab_index(0),
            )
    }
}

fn press_key(window: &mut VisualTestContext, key: &str) -> TestResult {
    let keystroke = window
        .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
        .map_err(std::io::Error::other)?;
    window.simulate_keystrokes(key);
    window.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    draw(window);
    Ok(())
}

#[test]
fn radio_button_layout_exposes_no_per_option_focus_and_keeps_group_tab_stop() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let rows = Rows::default();
    let focused = Rc::new(RefCell::new(BTreeMap::new()));
    let changes = Changes::default();
    let observed_changes = changes.clone();
    let observed_focus = focused.clone();
    let enabled = app.new(|cx| {
        let group = RadioGroup::new(vec!["Same", "Same"], 0, cx)
            .button()
            .option_renderer({
                let rows = rows.clone();
                move |option| {
                    observed_focus
                        .borrow_mut()
                        .insert(option.index, option.focused);
                    render_row(
                        Row {
                            index: option.index,
                            label: option.label,
                            selected: option.selected,
                            disabled: option.disabled,
                        },
                        false,
                        &rows,
                    )
                }
            });
        let focus = group.focus_handle(cx);
        group.on_change(move |index, window, _| {
            assert!(focus.is_focused(window));
            observed_changes.borrow_mut().push(Change::Radio(index));
        })
    });
    let disabled = app.new(|cx| {
        RadioGroup::new(vec!["Disabled"], 0, cx)
            .button()
            .disabled(true)
    });
    let handle = app.add_window(move |_, cx| RadioKeyboardSurface {
        before: cx.focus_handle().tab_stop(true),
        enabled,
        disabled,
        after: cx.focus_handle().tab_stop(true),
    });
    let root = handle.entity(&app)?;
    let (before, after) = root.read_with(&app, |surface, _| {
        (surface.before.clone(), surface.after.clone())
    });
    let group_focus = root.read_with(&app, |surface, cx| {
        surface.enabled.read(cx).focus_handle(cx)
    });
    let disabled_focus = root.read_with(&app, |surface, cx| {
        surface.disabled.read(cx).focus_handle(cx)
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    draw(&mut window);
    assert_rows(&mut window, &rows, false, &[0])?;
    assert_eq!(*focused.borrow(), BTreeMap::from([(0, false), (1, false)]));

    window.update(|window, cx| window.focus(&before, cx));
    draw(&mut window);
    press_key(&mut window, "tab")?;
    window.update(|window, _| {
        assert!(group_focus.is_focused(window));
        assert!(!disabled_focus.is_focused(window));
    });
    // Button options do not expose per-option focus, even while their group owns focus.
    assert_eq!(*focused.borrow(), BTreeMap::from([(0, false), (1, false)]));
    press_key(&mut window, "right")?;
    assert_eq!(*changes.borrow(), [Change::Radio(1)]);
    assert_rows(&mut window, &rows, false, &[1])?;
    assert_eq!(*focused.borrow(), BTreeMap::from([(0, false), (1, false)]));
    window.update(|window, _| assert!(group_focus.is_focused(window)));

    press_key(&mut window, "tab")?;
    window.update(|window, _| {
        assert!(!group_focus.is_focused(window));
        assert!(!disabled_focus.is_focused(window));
        assert!(after.is_focused(window));
    });
    press_key(&mut window, "shift-tab")?;
    window.update(|window, _| assert!(group_focus.is_focused(window)));
    press_key(&mut window, "shift-tab")?;
    window.update(|window, _| assert!(before.is_focused(window)));
    assert_eq!(*changes.borrow(), [Change::Radio(1)]);
    app.quit();
    Ok(())
}
#[test]
fn same_label_checkbox_groups_keep_child_focus_selection_and_callbacks_independent() -> TestResult {
    struct Pair {
        groups: [Entity<CheckboxGroup>; 2],
        after: FocusHandle,
    }
    impl Render for Pair {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("checkbox-pair-host")
                .flex()
                .flex_col()
                .gap_4()
                .on_key_down(|event, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if event.keystroke.key == "tab"
                        && !modifiers.control
                        && !modifiers.alt
                        && !modifiers.platform
                        && !modifiers.function
                    {
                        if modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        cx.stop_propagation();
                    }
                })
                .children(self.groups.iter().cloned())
                .child(div().id("checkbox-pair-after").track_focus(&self.after))
        }
    }
    const SELECTORS: [[&str; 2]; 2] = [
        ["checkbox-pair-a-first", "checkbox-pair-a-second"],
        ["checkbox-pair-b-first", "checkbox-pair-b-second"],
    ];
    for layout in [
        CheckboxGroupLayout::Vertical,
        CheckboxGroupLayout::Horizontal,
        CheckboxGroupLayout::Button,
    ] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let rows = [Rows::default(), Rows::default()];
        let changes = Rc::new(RefCell::new(Vec::new()));
        let groups = std::array::from_fn(|owner| {
            let rows = rows[owner].clone();
            let changes = changes.clone();
            app.new(|cx| {
                let group = CheckboxGroup::new(vec!["Same", "Same"], vec![1], cx).layout(layout);
                let focus = group.focus_handle(cx);
                group
                    .on_change(move |selected, window, cx| {
                        assert!(focus.contains_focused(window, cx));
                        changes.borrow_mut().push((owner, selected));
                    })
                    .option_renderer(move |option| {
                        let selector = SELECTORS[owner][option.index];
                        let element = div()
                            .debug_selector(move || selector.into())
                            .w(px(100.))
                            .h(px(24.))
                            .bg(color(option.selected, option.disabled))
                            .child(option.label.clone())
                            .into_any_element();
                        rows.borrow_mut().insert(
                            option.index,
                            Row {
                                index: option.index,
                                label: option.label,
                                selected: option.selected,
                                disabled: option.disabled,
                            },
                        );
                        element
                    })
            })
        });
        let retained = groups.clone();
        let handle = app.add_window(move |_, cx| Pair {
            groups: retained,
            after: cx.focus_handle().tab_stop(true),
        });
        let root = handle.entity(&app)?;
        let after = root.read_with(&app, |pair, _| pair.after.clone());
        let group_focus = groups
            .each_ref()
            .map(|group| group.read_with(&app, |group, cx| group.focus_handle(cx)));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let assert_pair = |window: &mut VisualTestContext,
                           selected: [&[usize]; 2],
                           focused: usize,
                           expected: &[(usize, Vec<usize>)]|
         -> TestResult {
            assert_eq!(
                *changes.borrow(),
                expected,
                "{layout:?}: callback ownership"
            );
            let (scale, quads) =
                window.update(|window, _| (window.scale_factor(), window.painted_quads()));
            for owner in 0..2 {
                window.update(|window, cx| {
                    assert_eq!(
                        group_focus[owner].contains_focused(window, cx),
                        focused == owner
                    );
                });
                assert_eq!(rows[owner].borrow().len(), 2);
                for index in 0..2 {
                    let selected = selected[owner].contains(&index);
                    assert_eq!(
                        rows[owner].borrow().get(&index),
                        Some(&Row {
                            index,
                            label: "Same".into(),
                            selected,
                            disabled: false,
                        })
                    );
                    let bounds = window
                        .debug_bounds(SELECTORS[owner][index])
                        .ok_or("checkbox pair option bounds missing")?
                        .scale(scale);
                    assert!(quads.iter().any(|quad| {
                        quad.bounds == bounds
                            && quad.background.as_solid() == Some(color(selected, false))
                    }));
                }
            }
            window.update(|window, _| assert_eq!(after.is_focused(window), focused == 2));
            Ok(())
        };
        let focused_child = |window: &mut VisualTestContext| {
            window
                .update(|window, cx| window.focused(cx))
                .ok_or("checkbox pair child did not receive focus")
        };
        click(&mut window, SELECTORS[0][0])?;
        let a_first = focused_child(&mut window)?;
        let mut expected = vec![(0, vec![0, 1])];
        assert_pair(&mut window, [&[0, 1], &[1]], 0, &expected)?;
        press_key(&mut window, "tab")?;
        let a_second = focused_child(&mut window)?;
        assert_ne!(a_first, a_second);
        press_key(&mut window, "space")?;
        expected.push((0, vec![0]));
        assert_pair(&mut window, [&[0], &[1]], 0, &expected)?;
        press_key(&mut window, "tab")?;
        let b_first = focused_child(&mut window)?;
        assert_ne!(a_first, b_first);
        assert_ne!(a_second, b_first);
        press_key(&mut window, "enter")?;
        expected.push((1, vec![0, 1]));
        assert_pair(&mut window, [&[0], &[0, 1]], 1, &expected)?;
        press_key(&mut window, "tab")?;
        let b_second = focused_child(&mut window)?;
        assert_ne!(a_first, b_second);
        assert_ne!(a_second, b_second);
        assert_ne!(b_first, b_second);
        press_key(&mut window, "space")?;
        expected.push((1, vec![0]));
        assert_pair(&mut window, [&[0], &[0]], 1, &expected)?;
        press_key(&mut window, "shift-tab")?;
        window.update(|window, _| assert!(b_first.is_focused(window)));
        press_key(&mut window, "enter")?;
        expected.push((1, vec![]));
        assert_pair(&mut window, [&[0], &[]], 1, &expected)?;
        press_key(&mut window, "shift-tab")?;
        window.update(|window, _| assert!(a_second.is_focused(window)));
        press_key(&mut window, "space")?;
        expected.push((0, vec![0, 1]));
        assert_pair(&mut window, [&[0, 1], &[]], 0, &expected)?;
        click(&mut window, SELECTORS[1][1])?;
        window.update(|window, _| assert!(b_second.is_focused(window)));
        expected.push((1, vec![1]));
        assert_pair(&mut window, [&[0, 1], &[1]], 1, &expected)?;
        press_key(&mut window, "tab")?;
        assert_pair(&mut window, [&[0, 1], &[1]], 2, &expected)?;
        press_key(&mut window, "shift-tab")?;
        window.update(|window, _| assert!(b_second.is_focused(window)));
        assert_pair(&mut window, [&[0, 1], &[1]], 1, &expected)?;
        app.quit();
    }
    Ok(())
}

#[test]
fn same_label_radio_groups_keep_pointer_keyboard_selection_and_callbacks_independent() -> TestResult
{
    struct Pair {
        groups: [Entity<RadioGroup>; 2],
        after: FocusHandle,
    }
    impl Render for Pair {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("radio-pair-host")
                .flex()
                .flex_col()
                .gap_4()
                .on_key_down(|event, window, cx| {
                    let modifiers = event.keystroke.modifiers;
                    if event.keystroke.key == "tab"
                        && !modifiers.control
                        && !modifiers.alt
                        && !modifiers.platform
                        && !modifiers.function
                    {
                        if modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        cx.stop_propagation();
                    }
                })
                .children(self.groups.iter().cloned())
                .child(div().id("radio-pair-after").track_focus(&self.after))
        }
    }
    const SELECTORS: [[&str; 2]; 2] = [
        ["radio-pair-a-first", "radio-pair-a-second"],
        ["radio-pair-b-first", "radio-pair-b-second"],
    ];
    for layout in [
        RadioGroupLayout::Vertical,
        RadioGroupLayout::Horizontal,
        RadioGroupLayout::Button,
    ] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let rows = [Rows::default(), Rows::default()];
        let changes = Rc::new(RefCell::new(Vec::new()));
        let groups = std::array::from_fn(|owner| {
            let rows = rows[owner].clone();
            let changes = changes.clone();
            app.new(|cx| {
                let group = RadioGroup::new(vec!["Same", "Same"], 1, cx).layout(layout);
                let focus = group.focus_handle(cx);
                group
                    .on_change(move |index, window, _| {
                        assert!(focus.is_focused(window));
                        changes.borrow_mut().push((owner, index));
                    })
                    .option_renderer(move |option| {
                        let selector = SELECTORS[owner][option.index];
                        let element = div()
                            .debug_selector(move || selector.into())
                            .w(px(100.))
                            .h(px(24.))
                            .bg(color(option.selected, option.disabled))
                            .child(option.label.clone())
                            .into_any_element();
                        rows.borrow_mut().insert(
                            option.index,
                            Row {
                                index: option.index,
                                label: option.label,
                                selected: option.selected,
                                disabled: option.disabled,
                            },
                        );
                        element
                    })
            })
        });
        let retained = groups.clone();
        let handle = app.add_window(move |_, cx| Pair {
            groups: retained,
            after: cx.focus_handle().tab_stop(true),
        });
        let root = handle.entity(&app)?;
        let after = root.read_with(&app, |pair, _| pair.after.clone());
        let focus = groups
            .each_ref()
            .map(|group| group.read_with(&app, |group, cx| group.focus_handle(cx)));
        assert_ne!(focus[0], focus[1]);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let assert_pair = |window: &mut VisualTestContext,
                           selected: [usize; 2],
                           focused: usize,
                           expected: &[(usize, usize)]|
         -> TestResult {
            assert_eq!(
                *changes.borrow(),
                expected,
                "{layout:?}: callback ownership"
            );
            let (scale, quads) =
                window.update(|window, _| (window.scale_factor(), window.painted_quads()));
            for owner in 0..2 {
                window.update(|window, _| {
                    assert_eq!(focus[owner].is_focused(window), focused == owner);
                });
                assert_eq!(rows[owner].borrow().len(), 2);
                for index in 0..2 {
                    let selected = selected[owner] == index;
                    assert_eq!(
                        rows[owner].borrow().get(&index),
                        Some(&Row {
                            index,
                            label: "Same".into(),
                            selected,
                            disabled: false,
                        })
                    );
                    let bounds = window
                        .debug_bounds(SELECTORS[owner][index])
                        .ok_or("radio pair option bounds missing")?
                        .scale(scale);
                    assert!(quads.iter().any(|quad| {
                        quad.bounds == bounds
                            && quad.background.as_solid() == Some(color(selected, false))
                    }));
                }
            }
            window.update(|window, _| assert_eq!(after.is_focused(window), focused == 2));
            Ok(())
        };
        click(&mut window, SELECTORS[0][0])?;
        assert_pair(&mut window, [0, 1], 0, &[(0, 0)])?;
        press_key(&mut window, "right")?;
        assert_pair(&mut window, [1, 1], 0, &[(0, 0), (0, 1)])?;
        press_key(&mut window, "tab")?;
        assert_pair(&mut window, [1, 1], 1, &[(0, 0), (0, 1)])?;
        press_key(&mut window, "left")?;
        let expected = [(0, 0), (0, 1), (1, 0)];
        assert_pair(&mut window, [1, 0], 1, &expected)?;
        press_key(&mut window, "left")?;
        assert_pair(&mut window, [1, 0], 1, &expected)?;
        click(&mut window, SELECTORS[1][1])?;
        let expected = [(0, 0), (0, 1), (1, 0), (1, 1)];
        assert_pair(&mut window, [1, 1], 1, &expected)?;
        press_key(&mut window, "shift-tab")?;
        assert_pair(&mut window, [1, 1], 0, &expected)?;
        press_key(&mut window, "left")?;
        let expected = [(0, 0), (0, 1), (1, 0), (1, 1), (0, 0)];
        assert_pair(&mut window, [0, 1], 0, &expected)?;
        press_key(&mut window, "tab")?;
        assert_pair(&mut window, [0, 1], 1, &expected)?;
        press_key(&mut window, "tab")?;
        assert_pair(&mut window, [0, 1], 2, &expected)?;
        press_key(&mut window, "shift-tab")?;
        assert_pair(&mut window, [0, 1], 1, &expected)?;
        app.quit();
    }
    Ok(())
}

#[test]
fn radio_group_keyboard_selection_updates_public_metadata_with_one_group_focus() -> TestResult {
    for layout in [RadioGroupLayout::Vertical, RadioGroupLayout::Horizontal] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let rows = Rows::default();
        let changes = Changes::default();
        let observed = changes.clone();
        let enabled = app.new(|cx| {
            let group = RadioGroup::new(vec!["Same", "Same"], 0, cx)
                .layout(layout)
                .option_renderer({
                    let rows = rows.clone();
                    move |option| {
                        render_row(
                            Row {
                                index: option.index,
                                label: option.label,
                                selected: option.selected,
                                disabled: option.disabled,
                            },
                            false,
                            &rows,
                        )
                    }
                });
            let focus = group.focus_handle(cx);
            group.on_change(move |index, window, _| {
                assert!(focus.is_focused(window));
                observed.borrow_mut().push(Change::Radio(index));
            })
        });
        let disabled = app.new(|cx| RadioGroup::new(vec!["Disabled"], 0, cx).disabled(true));
        let handle = app.add_window(move |_, cx| RadioKeyboardSurface {
            before: cx.focus_handle().tab_stop(true),
            enabled,
            disabled,
            after: cx.focus_handle().tab_stop(true),
        });
        let root = handle.entity(&app)?;
        let (before, after) = root.read_with(&app, |surface, _| {
            (surface.before.clone(), surface.after.clone())
        });
        let group_focus = root.read_with(&app, |surface, cx| {
            surface.enabled.read(cx).focus_handle(cx)
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        assert_rows(&mut window, &rows, false, &[0])?;

        window.update(|window, cx| window.focus(&before, cx));
        draw(&mut window);
        press_key(&mut window, "tab")?;
        window.update(|window, _| assert!(group_focus.is_focused(window)));
        press_key(&mut window, "right")?;
        assert_eq!(*changes.borrow(), [Change::Radio(1)]);
        assert_rows(&mut window, &rows, false, &[1])?;
        window.update(|window, _| assert!(group_focus.is_focused(window)));

        press_key(&mut window, "tab")?;
        window.update(|window, _| {
            assert!(!group_focus.is_focused(window));
            assert!(after.is_focused(window));
        });
        press_key(&mut window, "shift-tab")?;
        window.update(|window, _| assert!(group_focus.is_focused(window)));
        assert_eq!(*changes.borrow(), [Change::Radio(1)]);
        app.quit();
    }
    Ok(())
}
