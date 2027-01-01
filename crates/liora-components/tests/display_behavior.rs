#[path = "support/paint.rs"]
mod paint;

use gpui::{
    AnyElement, App, Bounds, Context, Hsla, IntoElement, Modifiers, Pixels, Quad, Render,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, rgb, size,
};
use liora_components::{
    ActiveImagePreview, HeatBar, HeatBarColorRange, HeatBarItem, HighlightedText, Image,
    SegmentLegendPosition, SegmentRatioBar, SegmentRatioItem, SignalLevelColor, SignalMeter, Tag,
    Timeline, TimelineItem, TimelinePlacement, Watermark, WatermarkPlacement, init_liora,
};
use liora_core::Config;
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Content = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Surface(Content);

impl Render for Surface {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

fn mount(
    content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (TestAppContext, VisualTestContext) {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.open_window(size(px(800.), px(700.)), |_, _| Surface(Box::new(content)));
    let window = VisualTestContext::from_window(handle.into(), &app);
    (app, window)
}

fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        (window.scale_factor(), paint::painted_fills(window))
    })
}

fn bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Bounds<Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing visible content: {selector}").into())
}

fn colored(quads: &[Quad], color: Hsla) -> Vec<&Quad> {
    quads
        .iter()
        .filter(|q| q.background.as_solid() == Some(color))
        .collect()
}

#[test]
fn heat_bar_paints_finite_values_with_clamped_heights_ranges_and_axis_offset() -> TestResult {
    let axis = Rc::new(Cell::new(false));
    let state = axis.clone();
    let low: Hsla = rgb(0x126fa4).into();
    let high: Hsla = rgb(0xd65329).into();
    let fallback: Hsla = rgb(0x7843b2).into();
    let (app, mut window) = mount(move |_, _| {
        HeatBar::new(
            [0., 5., 20., f64::NAN, f64::INFINITY, -2.]
                .map(|value| HeatBarItem::new("sample", value, fallback)),
        )
        .height(px(100.))
        .bar_width(px(6.))
        .gap(px(3.))
        .max_value(10.)
        .show_axis(state.get())
        .color_ranges([
            HeatBarColorRange::new(0., 5., low),
            HeatBarColorRange::new(5., 10., high),
        ])
        .into_any_element()
    });
    for show_axis in [false, true, false] {
        axis.set(show_axis);
        let (scale, quads) = draw(&mut window);
        let mut bars: Vec<_> = quads
            .iter()
            .filter(|q| {
                q.background.as_solid() == Some(low) || q.background.as_solid() == Some(fallback)
            })
            .collect();
        bars.sort_by(|a, b| a.bounds.left().0.total_cmp(&b.bounds.left().0));
        assert_eq!(bars.len(), 4, "non-finite values must not paint bars");
        for (bar, index, height, color) in [
            (bars[0], 0., 1., low),
            (bars[1], 1., 35., low),
            (bars[2], 2., 70., fallback),
            (bars[3], 5., 1., fallback),
        ] {
            assert_eq!(
                bar.bounds.size,
                size(px(6.).scale(scale), px(height).scale(scale))
            );
            assert_eq!(
                bar.bounds.left(),
                px(index * 9. + if show_axis { 30. } else { 0. }).scale(scale)
            );
            assert_eq!(bar.bounds.bottom(), px(78.).scale(scale));
            assert_eq!(bar.background.as_solid(), Some(color));
        }
        assert!(
            colored(&quads, high).is_empty(),
            "first inclusive range wins at 5"
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn highlighted_unicode_rows_copy_whole_text_and_keep_independent_selection_after_redraw()
-> TestResult {
    let (app, mut window) = mount(|_, _| {
        // Match only part of a combining sequence and a joined emoji. The
        // copied selection must preserve the original bytes across both row owners.
        div()
            .flex()
            .flex_col()
            .children(["first-result", "second-result"].map(|id| {
                div()
                    .h(px(40.))
                    .w(px(320.))
                    .debug_selector(move || id.into())
                    .child(
                        HighlightedText::new("A好e\u{301}👩🏽‍💻Z")
                            .id(id)
                            .indices([6, 3, 1, 1, 99])
                            .accent(),
                    )
            }))
            .into_any_element()
    });
    draw(&mut window);
    let mut owners = Vec::new();
    for pass in 0..2 {
        for (index, id) in ["first-result", "second-result"].into_iter().enumerate() {
            let row = bounds(&mut window, id)?;
            window.simulate_click(row.origin + point(px(3.), px(10.)), Modifiers::none());
            let owner = window
                .update(|window, cx| window.focused(cx))
                .ok_or("text did not receive selection focus")?;
            if pass == 0 {
                assert!(
                    !owners.contains(&owner),
                    "same text in different rows must not share selection"
                );
                owners.push(owner.clone());
            } else {
                assert_eq!(owners[index], owner);
            }
            window.simulate_keystrokes("ctrl-a ctrl-c");
            assert_eq!(
                app.read(|cx| cx
                    .read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())),
                Some("A好e\u{301}👩🏽‍💻Z".into())
            );
            draw(&mut window);
            assert_eq!(window.update(|window, cx| window.focused(cx)), Some(owner));
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn segment_ratio_bar_keeps_large_weights_proportional_and_moves_visible_legends() -> TestResult {
    let position = Rc::new(Cell::new(SegmentLegendPosition::Hidden));
    let state = position.clone();
    let first: Hsla = rgb(0x137e6f).into();
    let second: Hsla = rgb(0xc35f27).into();
    let (app, mut window) = mount(move |_, _| {
        div()
            .w(px(400.))
            .child(
                SegmentRatioBar::new([
                    SegmentRatioItem::new("A", f64::MAX * 0.75, first),
                    SegmentRatioItem::new("B", f64::MAX * 0.25, second),
                ])
                .height(px(12.))
                .rounded_segments(px(3.))
                .legend_position(state.get()),
            )
            .into_any_element()
    });
    for placement in [
        SegmentLegendPosition::Hidden,
        SegmentLegendPosition::Top,
        SegmentLegendPosition::Bottom,
        SegmentLegendPosition::Both,
    ] {
        position.set(placement);
        let (scale, quads) = draw(&mut window);
        let bars: Vec<_> = quads
            .iter()
            .filter(|q| {
                (q.background.as_solid() == Some(first) || q.background.as_solid() == Some(second))
                    && q.bounds.size.height == px(12.).scale(scale)
            })
            .collect();
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0].bounds.size.width, px(300.).scale(scale));
        assert_eq!(bars[1].bounds.size.width, px(100.).scale(scale));
        assert_eq!(bars[0].bounds.right(), bars[1].bounds.left());
        assert_eq!(bars[0].corner_radii.top_left, px(3.).scale(scale));
        let labels: Vec<_> = quads
            .iter()
            .filter(|q| {
                (q.background.as_solid() == Some(first) || q.background.as_solid() == Some(second))
                    && q.bounds.size == size(px(8.).scale(scale), px(8.).scale(scale))
            })
            .collect();
        let above = labels
            .iter()
            .filter(|q| q.bounds.bottom() <= bars[0].bounds.top())
            .count();
        let below = labels
            .iter()
            .filter(|q| q.bounds.top() >= bars[0].bounds.bottom())
            .count();
        assert_eq!(
            (above, below),
            match placement {
                SegmentLegendPosition::Hidden => (0, 0),
                SegmentLegendPosition::Top => (2, 0),
                SegmentLegendPosition::Bottom => (0, 2),
                SegmentLegendPosition::Both => (2, 2),
            }
        );
        assert_eq!(labels.len(), above + below);
    }
    app.quit();
    Ok(())
}

#[test]
fn mobile_signal_meter_paints_levels_threshold_precedence_and_configured_geometry() -> TestResult {
    let level = Rc::new(Cell::new(0));
    let state = level.clone();
    let inactive: Hsla = rgb(0x536879).into();
    let active: Hsla = rgb(0x147936).into();
    let per_level: Hsla = rgb(0x5728b4).into();
    let threshold: Hsla = rgb(0xc74129).into();
    let (app, mut window) = mount(move |_, _| {
        SignalMeter::new(state.get())
            .signal_count(4)
            .mobile()
            .height(px(40.))
            .bar_width(px(8.))
            .gap(px(5.))
            .active_color(active)
            .inactive_color(inactive)
            .level_colors([per_level])
            .threshold_colors([
                SignalLevelColor::new(3, threshold),
                SignalLevelColor::new(2, active),
            ])
            .into_any_element()
    });
    for current in [0, 1, 2, 3, 9] {
        level.set(current);
        let (scale, quads) = draw(&mut window);
        let mut bars: Vec<_> = quads
            .iter()
            .filter(|q| q.bounds.size.width == px(8.).scale(scale))
            .collect();
        bars.sort_by(|a, b| a.bounds.left().0.total_cmp(&b.bounds.left().0));
        assert_eq!(bars.len(), 4);
        for (index, bar) in bars.into_iter().enumerate() {
            let color = if index >= current.min(4) {
                inactive
            } else if current >= 3 {
                threshold
            } else if index == 0 && current == 1 {
                per_level
            } else {
                active
            };
            assert_eq!(bar.background.as_solid(), Some(color));
            assert_eq!(bar.bounds.left(), px(index as f32 * 13.).scale(scale));
            assert_eq!(bar.bounds.bottom(), px(40.).scale(scale));
            let expected_height = px([18.4, 25.6, 32.8, 40.][index]).scale(scale).0;
            assert!(
                (bar.bounds.size.height.0 - expected_height).abs() <= 0.5,
                "paint snaps bar heights to device pixels"
            );
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn tag_close_affordance_dispatches_latest_callback_and_disappears_when_disabled() -> TestResult {
    let closable = Rc::new(Cell::new(true));
    let increment = Rc::new(Cell::new(1));
    let closed = Rc::new(Cell::new(0));
    let (show, amount, calls) = (closable.clone(), increment.clone(), closed.clone());
    let (app, mut window) = mount(move |_, _| {
        let calls = calls.clone();
        let amount = amount.get();
        div()
            .flex()
            .items_start()
            .text_bg(rgb(0xf103c9))
            .child(
                Tag::new("Release")
                    .success()
                    .large()
                    .dark()
                    .round(true)
                    .closable(show.get())
                    .on_close(move |_, _| calls.set(calls.get() + amount)),
            )
            .into_any_element()
    });
    let theme = app.read(|cx| cx.global::<Config>().theme.clone());
    let (scale, quads) = draw(&mut window);
    let frame = colored(&quads, theme.success.base)
        .into_iter()
        .next()
        .ok_or("missing tag frame")?;
    assert_eq!(frame.bounds.size.height, px(32.).scale(scale));
    assert_eq!(frame.corner_radii.top_left, px(16.).scale(scale));
    let width = frame.bounds.size.width;
    let label = colored(&quads, rgb(0xf103c9).into())
        .into_iter()
        .next()
        .ok_or("missing tag label")?;
    let label_center = point(
        px(label.bounds.center().x.0 / scale),
        px(label.bounds.center().y.0 / scale),
    );
    let close = point(px(label.bounds.right().0 / scale + 9.), label_center.y);
    window.simulate_click(label_center, Modifiers::none());
    assert_eq!(closed.get(), 0);
    window.simulate_click(close, Modifiers::none());
    assert_eq!(closed.get(), 1);
    increment.set(10);
    draw(&mut window);
    window.simulate_click(close, Modifiers::none());
    assert_eq!(closed.get(), 11);
    closable.set(false);
    let (_, quads) = draw(&mut window);
    let frame = colored(&quads, theme.success.base)
        .into_iter()
        .next()
        .ok_or("missing non-closable tag")?;
    assert!(frame.bounds.size.width < width);
    window.simulate_click(close, Modifiers::none());
    assert_eq!(closed.get(), 11);
    app.quit();
    Ok(())
}

#[test]
fn timeline_reverse_reorders_content_and_preserves_timestamp_placement_and_hollow_markers()
-> TestResult {
    let reverse = Rc::new(Cell::new(false));
    let state = reverse.clone();
    let marker: Hsla = rgb(0x1a8b64).into();
    let stamp: Hsla = rgb(0xf103c9).into();
    let (app, mut window) = mount(move |_, _| {
        let content = |id: &'static str| {
            div()
                .debug_selector(move || id.into())
                .w(px(100.))
                .h(px(20.))
        };
        div()
            .w(px(400.))
            .text_bg(stamp)
            .child(
                Timeline::new()
                    .reverse(state.get())
                    .item(
                        TimelineItem::new()
                            .timestamp("Top time")
                            .placement(TimelinePlacement::Top)
                            .color(marker)
                            .content(content("top-event")),
                    )
                    .item(
                        TimelineItem::new()
                            .timestamp("Bottom time")
                            .placement(TimelinePlacement::Bottom)
                            .color(marker)
                            .hollow(true)
                            .content(content("bottom-event")),
                    )
                    .item(
                        TimelineItem::new()
                            .timestamp("Hidden time")
                            .hide_timestamp(true)
                            .color(marker)
                            .content(content("hidden-event")),
                    ),
            )
            .into_any_element()
    });
    let theme = app.read(|cx| cx.global::<Config>().theme.clone());
    for reversed in [false, true, false] {
        reverse.set(reversed);
        let (scale, quads) = draw(&mut window);
        let top = bounds(&mut window, "top-event")?;
        let bottom = bounds(&mut window, "bottom-event")?;
        let hidden = bounds(&mut window, "hidden-event")?;
        assert_eq!(top.top() < bottom.top(), !reversed);
        assert_eq!(bottom.top() < hidden.top(), !reversed);
        let stamps = colored(&quads, stamp);
        assert_eq!(stamps.len(), 2, "hidden timestamp must not paint");
        assert!(
            stamps
                .iter()
                .any(|q| q.bounds.bottom() <= top.top().scale(scale)
                    && q.bounds.left() == top.left().scale(scale))
        );
        assert!(
            stamps
                .iter()
                .any(|q| q.bounds.top() >= bottom.bottom().scale(scale)
                    && q.bounds.left() == bottom.left().scale(scale))
        );
        let dots: Vec<_> = quads
            .iter()
            .filter(|q| q.border_color == marker && q.bounds.size.width == px(12.).scale(scale))
            .collect();
        assert_eq!(dots.len(), 3);
        let fills: Vec<_> = quads
            .iter()
            .filter(|q| dots.iter().any(|dot| dot.bounds == q.bounds))
            .collect();
        assert_eq!(
            fills
                .iter()
                .filter(|q| q.background.as_solid() == Some(marker))
                .count(),
            2
        );
        assert_eq!(
            fills
                .iter()
                .filter(|q| q.background.as_solid() == Some(theme.neutral.card))
                .count(),
            1
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn watermark_placements_preserve_content_layout_and_pass_pointer_input_through_tiles() -> TestResult
{
    let placement = Rc::new(Cell::new(WatermarkPlacement::Cover));
    let state = placement.clone();
    let clicks = Rc::new(Cell::new(0));
    let calls = clicks.clone();
    let (app, mut window) = mount(move |_, _| {
        let calls = calls.clone();
        Watermark::new(
            div()
                .id("watermarked-action")
                .debug_selector(|| "watermarked-content".into())
                .w(px(400.))
                .h(px(300.))
                .bg(rgb(0x1f6983))
                .on_click(move |_, _, _| calls.set(calls.get() + 1)),
            "内部资料 CONFIDENTIAL",
        )
        .id("public-watermark")
        .placement(state.get())
        .density(3, 2)
        .gap(8., 8.)
        .rotate(-30.)
        .skew(12., 4.)
        .rotation_center(0., 0.5)
        .opacity(0.8)
        .into_any_element()
    });
    for position in [
        WatermarkPlacement::Cover,
        WatermarkPlacement::Header,
        WatermarkPlacement::Footer,
    ] {
        placement.set(position);
        let (scale, quads) = draw(&mut window);
        let content = bounds(&mut window, "watermarked-content")?;
        assert_eq!(
            content,
            Bounds::new(point(px(0.), px(0.)), size(px(400.), px(300.)))
        );
        let frame = colored(&quads, rgb(0x1f6983).into())
            .into_iter()
            .next()
            .ok_or("missing watermarked content")?;
        assert_eq!(
            frame.bounds.size,
            size(px(400.).scale(scale), px(300.).scale(scale))
        );
        for y in [30., 150., 270.] {
            let before = clicks.get();
            window.simulate_click(point(px(70.), px(y)), Modifiers::none());
            assert_eq!(
                clicks.get(),
                before + 1,
                "watermark must not intercept its content"
            );
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn image_embedded_failure_and_empty_states_show_fallback_but_only_decoded_image_opens_preview()
-> TestResult {
    const QOI: &[u8] = b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";
    let source = Rc::new(Cell::new(0));
    let state = source.clone();
    let (app, mut window) = mount(move |_, _| {
        let image = match state.get() {
            0 => Image::empty(),
            1 => Image::embedded(b"not an image"),
            _ => Image::embedded(QOI),
        };
        div()
            .flex()
            .items_start()
            .child(
                image
                    .size(px(120.), px(80.))
                    .preview(true)
                    .placeholder(|| div().debug_selector(|| "image-loading".into()).size_full())
                    .fallback(|| {
                        div()
                            .debug_selector(|| "image-fallback".into())
                            .size_full()
                            .bg(rgb(0xd34182))
                    }),
            )
            .into_any_element()
    });
    for kind in [0, 1, 2] {
        source.set(kind);
        let (scale, quads) = draw(&mut window);
        assert!(
            window.debug_bounds("image-loading").is_none(),
            "embedded and empty sources never load remotely"
        );
        if kind < 2 {
            let fallback = bounds(&mut window, "image-fallback")?;
            assert_eq!(fallback.size, size(px(118.), px(78.)));
            assert_eq!(colored(&quads, rgb(0xd34182).into()).len(), 1);
        } else {
            assert!(window.debug_bounds("image-fallback").is_none());
            assert!(colored(&quads, rgb(0xd34182).into()).is_empty());
        }
        let theme = app.read(|cx| cx.global::<Config>().theme.clone());
        let frame = colored(&quads, theme.neutral.hover)
            .into_iter()
            .next()
            .ok_or("missing image frame")?;
        assert_eq!(
            frame.bounds.size,
            size(px(120.).scale(scale), px(80.).scale(scale))
        );
        window.simulate_click(point(px(40.), px(30.)), Modifiers::none());
        assert_eq!(
            app.read(|cx| cx.has_global::<ActiveImagePreview>()),
            kind == 2,
            "failed sources must not activate preview"
        );
    }
    app.quit();
    Ok(())
}
