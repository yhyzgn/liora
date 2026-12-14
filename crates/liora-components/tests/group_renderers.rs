use gpui::{
    AnyElement, AppContext, Context, Entity, FocusHandle, Hsla, IntoElement, Modifiers, Render,
    SharedString, TestAppContext, VisualTestContext, Window, div, prelude::*, px, rgb,
};
use liora_components::{
    CheckboxGroup, CheckboxGroupLayout, RadioGroup, RadioGroupLayout, init_liora,
};
use std::{cell::RefCell, collections::BTreeMap, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Rows = Rc<RefCell<BTreeMap<usize, Row>>>;
type Changes = Rc<RefCell<Vec<Change>>>;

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

fn group(
    app: &mut TestAppContext,
    multiple: bool,
    layout: usize,
    disabled: bool,
    rows: Rows,
    changes: Changes,
) -> Group {
    if multiple {
        Group::Checkbox(app.new(move |cx| {
            CheckboxGroup::new(vec!["Same", "Same"], vec![1], cx)
                .layout(
                    [
                        CheckboxGroupLayout::Vertical,
                        CheckboxGroupLayout::Horizontal,
                        CheckboxGroupLayout::Button,
                    ][layout],
                )
                .disabled(disabled, cx)
                .on_change(move |value, _, _| changes.borrow_mut().push(Change::Checkbox(value)))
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
    );
    let disabled = group(
        &mut app,
        multiple,
        layout,
        true,
        disabled_rows.clone(),
        changes.clone(),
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
    assert_rows(&mut window, &enabled_rows, false, selected)?;
    assert_rows(&mut window, &disabled_rows, true, &[1])?;
    assert_eq!(changes.borrow().len(), 1);
    window.update(|window, _| assert!(after.is_focused(window)));
    app.quit();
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
