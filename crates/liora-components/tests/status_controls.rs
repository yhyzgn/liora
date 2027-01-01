use gpui::{
    Context, Modifiers, Quad, Render, TestAppContext, VisualTestContext, Window, div, prelude::*,
    px, rgb, size,
};
use liora_components::{
    Button, Result as StatusResult, StepItem, StepStatus, Steps, StepsDirection, init_liora,
};
use liora_core::Config;
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

fn draw(window: &mut VisualTestContext) -> Vec<Quad> {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        window.painted_quads()
    })
}

struct Progress {
    direction: StepsDirection,
    active: usize,
    described: bool,
    height: f32,
    explicit_statuses: Option<[StepStatus; 4]>,
}

impl Render for Progress {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let start = StepItem::new("Start");
        let items = [
            if self.described {
                start.description("Check details")
            } else {
                start
            },
            StepItem::new("Work"),
            StepItem::new("Review").status(StepStatus::Error),
            StepItem::new("End"),
        ];
        let steps = items.into_iter().enumerate().fold(
            Steps::new().direction(self.direction).active(self.active),
            |steps, (index, item)| {
                steps.step(if let Some(statuses) = self.explicit_statuses {
                    item.status(statuses[index])
                } else {
                    item
                })
            },
        );
        div()
            .w_full()
            .h(px(self.height))
            .text_bg(rgb(0xff00ff))
            .child(steps)
    }
}

fn assert_nodes(quads: &[Quad], rings: &[&Quad], active: usize, theme: &liora_theme::Theme) {
    assert_eq!(rings.len(), 4);
    for (i, ring) in rings.iter().enumerate() {
        let edge = if i == 2 {
            theme.danger.base
        } else if i <= active {
            theme.primary.base
        } else {
            theme.neutral.border
        };
        assert_eq!(ring.border_color, edge);
        let fill = quads
            .iter()
            .filter(|q| q.bounds == ring.bounds)
            .find_map(|q| q.background.as_solid().filter(|c| c.a > 0.0));
        assert_eq!(fill, (i == active || i == 2).then_some(edge));
    }
}

fn assert_vertical_labels(quads: &[Quad], rings: &[&Quad], lines: &[&Quad], described: bool) {
    let mut labels: Vec<_> = quads
        .iter()
        .filter(|q| {
            q.background.as_solid() == Some(rgb(0xff00ff).into())
                && !rings
                    .iter()
                    .any(|ring| ring.bounds.contains(&q.bounds.center()))
        })
        .collect();
    labels.sort_by(|a, b| a.bounds.top().0.total_cmp(&b.bounds.top().0));
    assert_eq!(labels.len(), 4 + usize::from(described));
    for (i, label) in labels.iter().enumerate() {
        let step = i.saturating_sub(usize::from(described));
        assert!(
            rings[step].bounds.bottom() < label.bounds.top(),
            "step {step}: {:?} vs {:?}",
            rings[step].bounds,
            label.bounds
        );
        if let Some(line) = lines.get(step) {
            assert!(
                label.bounds.bottom() < line.bounds.top(),
                "step {step}: {:?} vs {:?}",
                label.bounds,
                line.bounds
            );
        }
    }
}

fn assert_progress(
    quads: &[Quad],
    scale: f32,
    direction: StepsDirection,
    active: usize,
    described: bool,
    theme: &liora_theme::Theme,
) {
    let node = px(24.0).scale(scale);
    let thin = px(1.0).scale(scale);
    let vertical = direction == StepsDirection::Vertical;
    let axis = |q: &Quad| {
        if vertical {
            q.bounds.top().0
        } else {
            q.bounds.left().0
        }
    };
    let mut rings: Vec<_> = quads
        .iter()
        .filter(|q| q.bounds.size == size(node, node) && q.border_widths.top.0 > 0.0)
        .collect();
    rings.sort_by(|a, b| axis(a).total_cmp(&axis(b)));
    assert_nodes(quads, &rings, active, theme);
    let mut lines: Vec<_> = quads
        .iter()
        .filter(|q| {
            if vertical {
                q.bounds.size.width == thin
            } else {
                q.bounds.size.height == thin
            }
        })
        .collect();
    lines.sort_by(|a, b| axis(a).total_cmp(&axis(b)));
    assert_eq!(lines.len(), 3);
    if vertical {
        assert_vertical_labels(quads, &rings, &lines, described);
    }
    for (i, line) in lines.iter().enumerate() {
        let end = if vertical {
            line.bounds.bottom()
        } else {
            line.bounds.right()
        };
        assert!(
            axis(rings[i]) + node.0 <= axis(line)
                && axis(line) < end.0
                && end.0 < axis(rings[i + 1]),
            "{direction:?} active {active}, pair {i}: {:?} -> {:?} -> {:?}",
            rings[i].bounds,
            line.bounds,
            rings[i + 1].bounds
        );
        if vertical {
            assert_eq!(line.bounds.size.height, px(40.0).scale(scale));
            assert_eq!(line.bounds.left(), rings[i].bounds.center().x);
        }
        let color = if i < active {
            theme.primary.base
        } else {
            theme.neutral.border
        };
        assert_eq!(line.background.as_solid(), Some(color));
    }
}

#[test]
fn steps_paint_the_active_and_failed_nodes_and_progress_connectors() -> TestResult {
    for (direction, described, height) in [
        (StepsDirection::Horizontal, false, 600.0),
        (StepsDirection::Vertical, false, 600.0),
        (StepsDirection::Vertical, true, 600.0),
        (StepsDirection::Vertical, true, 330.0),
    ] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let handle = app.open_window(size(px(800.0), px(600.0)), move |_, _| Progress {
            direction,
            active: 0,
            described,
            height,
            explicit_statuses: None,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let theme = app.update(|cx| cx.global::<Config>().theme.clone());
        let scale = window.update(|window, _| window.scale_factor());
        for active in [0, 1, 2, 3, 0] {
            handle.update(&mut window, |view, _, cx| {
                view.active = active;
                cx.notify();
            })?;
            assert_progress(
                &draw(&mut window),
                scale,
                direction,
                active,
                described,
                &theme,
            );
        }
        app.quit();
    }
    Ok(())
}

#[test]
fn steps_explicit_statuses_override_active_node_paint_in_both_orientations() {
    for direction in [StepsDirection::Horizontal, StepsDirection::Vertical] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let handle = app.open_window(size(px(800.0), px(600.0)), move |_, _| Progress {
            direction,
            active: 1,
            described: false,
            height: 600.0,
            explicit_statuses: Some([
                StepStatus::Wait,
                StepStatus::Finish,
                StepStatus::Process,
                StepStatus::Wait,
            ]),
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let theme = app.update(|cx| cx.global::<Config>().theme.clone());
        let node = window.update(|window, _| px(24.0).scale(window.scale_factor()));
        let quads = draw(&mut window);
        let mut rings: Vec<_> = quads
            .iter()
            .filter(|q| q.bounds.size == size(node, node) && q.border_widths.top.0 > 0.0)
            .collect();
        let axis = |q: &Quad| match direction {
            StepsDirection::Horizontal => q.bounds.left().0,
            StepsDirection::Vertical => q.bounds.top().0,
        };
        rings.sort_by(|a, b| axis(a).total_cmp(&axis(b)));
        assert_eq!(rings.len(), 4, "{direction:?}");
        for (index, (ring, edge)) in rings
            .iter()
            .zip([
                theme.neutral.border,
                theme.primary.base,
                theme.primary.base,
                theme.neutral.border,
            ])
            .enumerate()
        {
            assert_eq!(ring.border_color, edge, "{direction:?} node {index}");
            let fill = quads
                .iter()
                .filter(|q| q.bounds == ring.bounds)
                .find_map(|q| q.background.as_solid().filter(|color| color.a > 0.0));
            assert_eq!(
                fill,
                (index == 2).then_some(theme.primary.base),
                "{direction:?} node {index}"
            );
        }
        app.quit();
    }
}

struct Summary(Rc<Cell<usize>>, bool);

impl Render for Summary {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.0.clone();
        let result = StatusResult::new("Finished").icon(
            div()
                .size(px(32.0))
                .bg(rgb(0x12ab34))
                .debug_selector(|| "badge".into()),
        );
        let content = if self.1 {
            result.sub_title("Check your changes").extra(move |_, _| {
                let count = clicks.clone();
                div()
                    .flex()
                    .debug_selector(|| "action".into())
                    .child(
                        Button::new("Done")
                            .id("done")
                            .on_click(move |_, _, _| count.set(count.get() + 1)),
                    )
                    .into_any_element()
            })
        } else {
            result
        };
        div().size_full().text_bg(rgb(0xff00ff)).child(content)
    }
}

// GPUI's simulate_keystrokes includes release. Split the phases to check
// activation timing and unmount the action between press and release.
fn key_down(window: &mut VisualTestContext, keystroke: &gpui::Keystroke) {
    window.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
}

fn activate(window: &mut VisualTestContext, clicks: &Cell<usize>, mounted: bool) -> TestResult {
    for key in ["enter", "space"] {
        let before = clicks.get();
        let keystroke = window
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
            .map_err(|error| format!("invalid {key}: {error:?}"))?;
        key_down(window, &keystroke);
        assert_eq!(clicks.get(), before);
        window.simulate_event(gpui::KeyUpEvent { keystroke });
        assert_eq!(clicks.get(), before + usize::from(mounted), "{key}");
    }
    Ok(())
}

#[test]
fn result_places_extra_action_below_both_labels_and_removes_it_on_redraw() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let clicks = Rc::new(Cell::new(0));
    let log = clicks.clone();
    let handle = app.open_window(size(px(480.0), px(400.0)), move |_, _| Summary(log, true));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let quads = draw(&mut window);
    let scale = window.update(|window, _| window.scale_factor());
    let icon = window.debug_bounds("badge").ok_or("missing custom icon")?;
    let action = window
        .debug_bounds("action")
        .ok_or("missing extra action")?;
    assert_eq!(icon.size, size(px(32.0), px(32.0)));
    assert_eq!(icon.center().x, px(240.0));
    assert!(
        quads.iter().any(|q| q.bounds == icon.scale(scale)
            && q.background.as_solid() == Some(rgb(0x12ab34).into()))
    );
    let labels: Vec<_> = quads
        .iter()
        .filter(|q| {
            q.background.as_solid() == Some(rgb(0xff00ff).into())
                && q.bounds.bottom() <= action.top().scale(scale)
        })
        .collect();
    assert_eq!(labels.len(), 2);
    assert!(
        labels
            .iter()
            .all(|q| q.bounds.top() > icon.bottom().scale(scale))
    );
    assert!(labels[0].bounds.bottom() < labels[1].bounds.top());
    window.simulate_click(action.center(), Modifiers::none());
    assert_eq!(clicks.get(), 1);
    activate(&mut window, &clicks, true)?;
    assert_eq!(clicks.get(), 3);
    let space = window
        .update(|_, cx| gpui::Keystroke::parse_with_os("space", cx.platform_info().os))
        .map_err(|error| format!("invalid space: {error:?}"))?;
    key_down(&mut window, &space);
    assert_eq!(clicks.get(), 3);
    handle.update(&mut window, |view, _, cx| {
        view.1 = false;
        cx.notify();
    })?;
    let reduced = draw(&mut window);
    assert_eq!(
        reduced
            .iter()
            .filter(|q| q.background.as_solid() == Some(rgb(0xff00ff).into()))
            .count(),
        1
    );
    assert!(window.debug_bounds("action").is_none());
    window.simulate_event(gpui::KeyUpEvent {
        keystroke: space.clone(),
    });
    assert_eq!(clicks.get(), 3, "release after removal");
    window.simulate_click(action.center(), Modifiers::none());
    assert_eq!(clicks.get(), 3, "click at the removed action's position");
    activate(&mut window, &clicks, false)?;

    handle.update(&mut window, |view, _, cx| {
        view.1 = true;
        cx.notify();
    })?;
    draw(&mut window);
    let restored = window
        .debug_bounds("action")
        .ok_or("missing restored action")?;
    window.simulate_click(restored.center(), Modifiers::none());
    assert_eq!(clicks.get(), 4);
    key_down(&mut window, &space);
    assert_eq!(clicks.get(), 4);
    window.simulate_event(gpui::KeyUpEvent { keystroke: space });
    assert_eq!(clicks.get(), 5);
    app.quit();
    Ok(())
}

// Measure the painted labels and both action targets in a narrow panel.
// A second run with room for both buttons guards against unconditional stacking.
#[test]
fn result_wraps_long_labels_and_keeps_both_actions_in_the_panel() -> TestResult {
    struct Panel;
    impl Render for Panel {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().text_bg(rgb(0xff00ff)).child(
                StatusResult::new("无法完成项目文档的同步操作")
                    .sub_title("The connection was interrupted. 保存的文档仍然可以在本地查看，请稍后再试。")
                    .extra(|_, _| {
                        div().flex().flex_wrap().justify_center().gap_2()
                            .child(div().debug_selector(|| "detail".into()).child(Button::new("查看详情")))
                            .child(div().debug_selector(|| "retry".into()).child(Button::new("重新提交")))
                            .into_any_element()
                    })
            )
        }
    }

    for width in [144., 176., 560.] {
        let mut app = TestAppContext::single();
        app.update(init_liora);
        let handle = app.open_window(size(px(width), px(720.)), |_, _| Panel);
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let quads = draw(&mut window);
        let first = window.debug_bounds("detail").unwrap();
        let second = window.debug_bounds("retry").unwrap();
        for bounds in [first, second] {
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(width),
                "{bounds:?}"
            );
            assert_eq!(bounds.size.height, px(34.));
        }
        assert!(second.bottom() < px(480.), "{first:?} {second:?}");
        // Account for the measured labels, since platform font widths differ.
        if first.size.width + second.size.width + px(8.) > px(width - 24.) {
            assert!(
                second.top() >= first.bottom() + px(8.),
                "{first:?} {second:?}"
            );
        } else {
            assert_eq!(first.top(), second.top());
            assert!(second.left() >= first.right() + px(8.));
        }
        let scale = window.update(|window, _| window.scale_factor());
        let labels = quads
            .iter()
            .filter(|quad| {
                quad.background.as_solid() == Some(rgb(0xff00ff).into())
                    && quad.bounds.top() < first.top().scale(scale)
            })
            .collect::<Vec<_>>();
        assert!(labels.len() >= if width < 200. { 4 } else { 2 });
        for label in labels {
            assert!(label.bounds.left() >= px(0.).scale(scale));
            assert!(label.bounds.right() <= px(width).scale(scale));
            assert!(label.bounds.bottom() < first.top().scale(scale));
        }
        app.quit();
    }
    Ok(())
}
