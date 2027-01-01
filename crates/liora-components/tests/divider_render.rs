use gpui::{
    Bounds, Context, FocusHandle, IntoElement, Quad, Render, ScaledPixels, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px, rgb,
};
use liora_components::{Divider, init_liora};
use liora_core::Config;
use liora_theme::Theme;
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

struct Surface {
    width: f32,
    before: FocusHandle,
    after: FocusHandle,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(self.width))
            .flex()
            .flex_col()
            .gap_4()
            .text_bg(rgb(0xff00ff))
            .child(div().h(px(20.)).track_focus(&self.before).tab_index(0))
            .child(
                div()
                    .w_full()
                    .underline()
                    .debug_selector(|| "labelled-divider".into())
                    .child(Divider::new().id("section-divider").label("Section")),
            )
            .child(
                div()
                    .w_full()
                    .debug_selector(|| "plain-divider".into())
                    .child(Divider::new()),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .h(px(40.))
                    .debug_selector(|| "vertical-dividers".into())
                    .child(Divider::new().vertical())
                    .child(Divider::new().vertical().label("Ignored")),
            )
            .child(div().h(px(20.)).track_focus(&self.after).tab_index(0))
    }
}

fn assert_geometry(
    lines: &[&Quad],
    labels: &[&Quad],
    scope: Bounds<ScaledPixels>,
    selector: &str,
    scale: f32,
    thickness: f32,
) {
    for line in lines {
        if selector == "vertical-dividers" {
            assert_eq!(line.bounds.size.width.0, thickness);
            assert_eq!(line.bounds.size.height, px(40.).scale(scale));
        } else {
            assert_eq!(line.bounds.size.height.0, thickness);
            assert!(line.bounds.size.width > px(0.).scale(scale));
            assert!(scope.left() <= line.bounds.left() && line.bounds.right() <= scope.right());
        }
    }
    if selector == "labelled-divider" {
        assert_eq!(labels.len(), 1);
        let label = labels[0].bounds;
        assert_eq!(lines[0].bounds.top(), lines[1].bounds.top());
        assert!((label.center().x.0 - scope.center().x.0).abs() <= scale);
        assert!(lines[0].bounds.right() < label.left());
        assert!(label.right() < lines[1].bounds.left());
    } else {
        assert!(labels.is_empty(), "{selector} must not paint label text");
    }
    if selector == "plain-divider" {
        assert_eq!(lines[0].bounds.left(), scope.left());
        assert_eq!(lines[0].bounds.right(), scope.right());
    }
}

fn assert_surface(
    window: &mut VisualTestContext,
    theme: &Theme,
    width: f32,
    expected_scale: f32,
    thickness: f32,
) -> TestResult {
    let (scale, quads) = window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        let underlines = window.painted_underlines();
        assert!(
            !underlines.is_empty(),
            "the public Divider label must render text"
        );
        assert!(
            underlines
                .iter()
                .all(|underline| underline.color == theme.neutral.text_3),
            "the public Divider label must use the theme's muted foreground"
        );
        (window.scale_factor(), window.painted_quads())
    });
    assert_eq!(scale, expected_scale);
    for (selector, count) in [
        ("labelled-divider", 2),
        ("plain-divider", 1),
        ("vertical-dividers", 2),
    ] {
        let scope = window
            .debug_bounds(selector)
            .ok_or_else(|| format!("rendered Divider scope missing: {selector}"))?
            .scale(scale);
        assert_eq!(scope.size.width, px(width).scale(scale));
        let mut lines: Vec<_> = quads
            .iter()
            .filter(|quad| {
                scope.contains(&quad.bounds.center())
                    && quad.background.as_solid() == Some(theme.neutral.border)
            })
            .collect();
        lines.sort_by(|a, b| a.bounds.left().0.total_cmp(&b.bounds.left().0));
        assert_eq!(lines.len(), count, "{selector}, width={width}");
        let labels: Vec<_> = quads
            .iter()
            .filter(|quad| {
                scope.contains(&quad.bounds.center())
                    && quad.background.as_solid() == Some(rgb(0xff00ff).into())
            })
            .collect();
        assert_geometry(&lines, &labels, scope, selector, scale, thickness);
    }
    Ok(())
}

#[test]
fn rendered_dividers_update_theme_and_geometry_without_adding_focus_stops() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.add_window(|_, cx| Surface {
        width: 400.,
        before: cx.focus_handle().tab_stop(true),
        after: cx.focus_handle().tab_stop(true),
    });
    let root = handle.entity(&app)?;
    let (before, after) = app.read(|cx| {
        let surface = root.read(cx);
        (surface.before.clone(), surface.after.clone())
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus(&before, cx);
    });
    // GPUI snaps absolute lengths to whole device pixels, rounding ties toward
    // zero. Return to fractional scale after 2x to catch stale layout caches.
    for (scale, thickness) in [(1., 1.), (1.25, 1.), (1.5, 1.), (2., 2.), (1.25, 1.)] {
        window.simulate_scale_factor_change(scale);
        for width in [400., 160.] {
            for theme in [Theme::light(), Theme::dark(), Theme::light()] {
                root.update(&mut app, |surface, cx| {
                    surface.width = width;
                    cx.notify();
                });
                app.update(|cx| cx.global_mut::<Config>().theme = theme.clone());
                assert_surface(&mut window, &theme, width, scale, thickness)?;
                window.update(|window, cx| {
                    assert!(before.is_focused(window));
                    window.focus_next(cx);
                    assert!(after.is_focused(window));
                    window.focus_prev(cx);
                    assert!(before.is_focused(window));
                });
            }
        }
    }
    app.quit();
    Ok(())
}
