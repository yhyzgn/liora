use gpui::{
    Context, Entity, FocusHandle, Hsla, Modifiers, Pixels, Point, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px, rgb,
};
use liora_components::{AppWindowFrame, Segmented, SegmentedOption, init_liora};
use liora_core::Config;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

struct Surface([Entity<Segmented>; 2]);

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new(
            "Segmented dispatch",
            div()
                .flex()
                .flex_col()
                .text_bg(rgb(0xff00ff))
                .children(self.0.iter().cloned()),
        )
    }
}

// Read the six label centers in row order. Disabled labels change opacity.
fn choices(
    window: &mut VisualTestContext,
    selected: [usize; 2],
    keyboard_focus: Option<usize>,
) -> TestResult<[Point<Pixels>; 6]> {
    // Start the handoff, then sample the settled plate. The dispatch assertions
    // below still inspect focus before advancing the simulated animation clock.
    window.update(|window, cx| {
        window.draw(cx);
    });
    window.advance_clock(std::time::Duration::from_millis(300));
    window.update(|window, cx| {
        window.draw(cx);
        let quads = window.painted_quads();
        let marker: Hsla = rgb(0xff00ff).into();
        let theme = &cx.global::<Config>().theme;
        let card = theme.neutral.card;
        let mut markers = quads.iter().filter_map(|q| {
            let color = q.background.as_solid()?;
            (Hsla { a: 1., ..color } == marker).then(|| q.bounds.center())
        });
        let mut labels = [Point::default(); 6];
        for label in &mut labels {
            *label = markers.next().ok_or("missing Segmented choice label")?;
        }
        assert!(markers.next().is_none(), "unexpected extra label");
        labels.sort_by(|a, b| a.y.0.total_cmp(&b.y.0).then(a.x.0.total_cmp(&b.x.0)));
        for (i, center) in labels.iter().enumerate() {
            let fill = if i % 3 == 1 { card.opacity(0.5) } else { card };
            let active = quads.iter().any(|q| {
                q.background.as_solid() == Some(fill)
                    && q.bounds.contains(center)
                    && labels.iter().filter(|p| q.bounds.contains(p)).count() == 1
            });
            assert_eq!(active, selected.contains(&i), "option {i}");
            if let Some(focused) = keyboard_focus {
                let outlined = quads.iter().any(|q| {
                    // GPUI paints larger plain outlines as four clipped color strips.
                    let visible = q.bounds.intersect(&q.content_mask.bounds);
                    let top_strip = q.background.as_solid() == Some(theme.primary.base)
                        && visible.top() == q.bounds.top()
                        && visible.size.width == q.bounds.size.width
                        && visible.size.height == px(1.).scale(window.scale_factor());
                    let border = q.border_color == theme.primary.base && q.border_widths.top.0 > 0.;
                    (top_strip || border) && q.bounds.contains(center)
                });
                assert_eq!(outlined, i == focused, "focus outline on option {i}");
            }
        }
        let scale = window.scale_factor();
        Ok(labels.map(|p| point(px(p.x.0 / scale), px(p.y.0 / scale))))
    })
}

fn press(window: &mut VisualTestContext, key: &str) -> TestResult<FocusHandle> {
    window.simulate_keystrokes(key);
    window.update(|window, cx| {
        Ok(window
            .focused(cx)
            .ok_or("key press left no focused choice")?)
    })
}

#[test]
fn duplicate_labels_keep_pointer_and_keyboard_selection_local_to_each_group() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let groups = ["first", "second"].map(|owner| {
        let calls = calls.clone();
        app.new(|_| {
            Segmented::new(vec![
                SegmentedOption::new("Same", "a"),
                SegmentedOption::new("Same", "b").disabled(true),
                SegmentedOption::new("Same", "c"),
            ])
            .block(true)
            .value(if owner == "first" { "a" } else { "b" })
            .on_change(move |value, _, _| calls.borrow_mut().push((owner, value)))
        })
    });
    let handle = app.add_window(move |_, _| Surface(groups));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let labels = choices(&mut window, [0, 4], None)?;
    assert!(calls.borrow().is_empty());
    window.simulate_click(labels[2], Modifiers::none());
    let first = window
        .update(|window, cx| window.focused(cx))
        .ok_or("click did not focus a Segmented choice")?;
    let expected = [("first", "c".into()), ("second", "a".into())];
    for index in [2, 1] {
        let labels = choices(&mut window, [2, 4], None)?;
        assert_eq!(*calls.borrow(), expected[..1]);
        window.simulate_click(labels[index], Modifiers::none());
        window.update(|window, _| assert!(first.is_focused(window)));
    }
    choices(&mut window, [2, 4], None)?;
    assert_eq!(*calls.borrow(), expected[..1]);
    let second = press(&mut window, "tab")?;
    assert_ne!(first, second);
    choices(&mut window, [2, 4], Some(3))?;
    assert_eq!(*calls.borrow(), expected[..1]);
    assert_eq!(press(&mut window, "enter")?, second);
    choices(&mut window, [2, 3], Some(3))?;
    assert_eq!(*calls.borrow(), expected);
    assert_eq!(press(&mut window, "shift-tab")?, first);
    choices(&mut window, [2, 3], Some(2))?;
    assert_eq!(*calls.borrow(), expected);
    app.quit();
    Ok(())
}
