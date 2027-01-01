use gpui::{
    AnyElement, Bounds, Context, IntoElement, Pixels, Quad, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px, rgb, size,
};
use liora_components::{Form, FormItem, Grid, GroupBox, Label, init_liora, layout_helpers};
use liora_icons_lucide::IconName;
use std::{cell::Cell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;
type Content = Box<dyn Fn() -> AnyElement>;

struct Surface(Content);

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        (self.0)()
    }
}

fn mount(content: impl Fn() -> AnyElement + 'static) -> (TestAppContext, VisualTestContext) {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.open_window(size(px(800.), px(600.)), |_, _| Surface(Box::new(content)));
    let window = VisualTestContext::from_window(handle.into(), &app);
    (app, window)
}

fn draw(window: &mut VisualTestContext) -> (f32, Vec<Quad>) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        (window.scale_factor(), window.painted_quads())
    })
}

fn bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Bounds<Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing rendered layout child: {selector}").into())
}

fn tile(selector: &'static str) -> gpui::Div {
    div()
        .debug_selector(move || selector.into())
        .w_full()
        .h(px(20.))
}

#[test]
fn container_preserves_one_main_layout_and_symmetric_padding_across_scales() -> TestResult {
    use liora_components::Container;

    struct Main(Rc<Cell<usize>>);
    impl gpui::RenderOnce for Main {
        fn render(self, _: &mut Window, _: &mut gpui::App) -> impl IntoElement {
            // Count child layout requests, independent of Taffy's internal measure passes.
            self.0.set(self.0.get() + 1);
            div().size_full().debug_selector(|| "main".into())
        }
    }

    let requests = Rc::new(Cell::new(0));
    let counter = requests.clone();
    let (app, mut window) = mount(move || {
        Container::new()
            .aside_passthrough()
            .aside(
                div()
                    .w(px(80.))
                    .flex_none()
                    .debug_selector(|| "aside".into()),
            )
            .main_padding(px(12.))
            .child(gpui::ViewElement::new(Main(counter.clone())))
            .into_any_element()
    });
    for scale in [1., 1.25, 1.5, 2., 1.] {
        window.simulate_scale_factor_change(scale);
        for width in [320., 144., 320.] {
            window.simulate_resize(size(px(width), px(160.)));
            requests.set(0);
            assert_eq!(draw(&mut window).0, scale);
            assert_eq!(requests.get(), 1);
            let aside = bounds(&mut window, "aside")?;
            let main = bounds(&mut window, "main")?;
            assert_eq!(aside.right(), px(80.));
            assert_eq!(main.left() - aside.right(), px(12.));
            assert_eq!(main.right(), px(width - 12.));
            assert_eq!(main.top(), px(12.));
            assert_eq!(main.bottom(), px(148.));
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn grid_fit_item_wraps_without_resizing_items() -> TestResult {
    let width = Rc::new(Cell::new(220.));
    let state = width.clone();
    let (app, mut window) = mount(move || {
        div()
            .w(px(state.get()))
            .child(Grid::new().fit_item(px(100.)).gap(px(10.)).children([
                tile("first"),
                tile("second"),
                tile("third"),
            ]))
            .into_any_element()
    });
    for (width_value, columns) in [(220., 2), (100., 1), (320., 3), (220., 2)] {
        width.set(width_value);
        draw(&mut window);
        for (index, selector) in ["first", "second", "third"].into_iter().enumerate() {
            let item = bounds(&mut window, selector)?;
            assert_eq!(item.size, size(px(100.), px(20.)));
            assert_eq!(item.left(), px((index % columns) as f32 * 110.));
            assert_eq!(item.top(), px((index / columns) as f32 * 30.));
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn grid_keeps_exact_breakpoints_stable_when_resizing_back_and_forth() -> TestResult {
    let (app, mut window) = mount(|| {
        div()
            .child(Grid::new().fit_item(px(80.)).gap_md().children([
                tile("first"),
                tile("second"),
                tile("third"),
            ]))
            .into_any_element()
    });
    // Cross both thresholds in the same mounted tree and draw twice at each size.
    for (width, columns) in [
        (171., 1),
        (172., 2),
        (263., 2),
        (264., 3),
        (263., 2),
        (172., 2),
    ]
    .into_iter()
    .cycle()
    .take(60)
    {
        window.simulate_resize(size(px(width), px(120.)));
        for _ in 0..2 {
            draw(&mut window);
            for (index, name) in ["first", "second", "third"].into_iter().enumerate() {
                let item = bounds(&mut window, name)?;
                assert_eq!(item.size, size(px(80.), px(20.)));
                assert_eq!(item.left(), px((index % columns) as f32 * 92.));
                assert_eq!(item.top(), px((index / columns) as f32 * 32.));
            }
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn grid_fixed_columns_resize_and_zero_columns_becomes_one() -> TestResult {
    let width = Rc::new(Cell::new(220.));
    let columns = Rc::new(Cell::new(2));
    let width_state = width.clone();
    let column_state = columns.clone();
    let (app, mut window) = mount(move || {
        div()
            .w(px(width_state.get()))
            .child(
                Grid::new()
                    .fit_columns(column_state.get())
                    .gap(px(10.))
                    .children([tile("first"), tile("second"), tile("third")]),
            )
            .into_any_element()
    });
    for (width_value, requested_columns) in [(220., 2), (140., 2), (140., 0), (220., 2)] {
        width.set(width_value);
        columns.set(requested_columns);
        draw(&mut window);
        let count = usize::from(requested_columns.max(1));
        let item_width = (width_value - (count - 1) as f32 * 10.) / count as f32;
        for (index, selector) in ["first", "second", "third"].into_iter().enumerate() {
            let item = bounds(&mut window, selector)?;
            assert_eq!(item.size, size(px(item_width), px(20.)));
            assert_eq!(item.left(), px((index % count) as f32 * (item_width + 10.)));
            assert_eq!(item.top(), px((index / count) as f32 * 30.));
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn flex_requests_layout_once_per_mixed_script_child_on_reflow() -> TestResult {
    use liora_components::Flex;

    struct Item(usize, Rc<Cell<usize>>);
    impl gpui::RenderOnce for Item {
        fn render(self, _: &mut Window, _: &mut gpui::App) -> impl IntoElement {
            // RenderOnce runs in ViewElement::request_layout, before clipping.
            self.1.set(self.1.get() + 1);
            let index = self.0;
            div()
                .debug_selector(move || format!("item-{index}"))
                .flex_none()
                .w(px(64.))
                .h(px(24.))
                .child(if index % 2 == 0 { "文字" } else { "Text" })
        }
    }

    for count in [1, 100, 1_000] {
        let requests = Rc::new(Cell::new(0));
        let counter = requests.clone();
        let (app, mut window) = mount(move || {
            div()
                .child(Flex::new().row().align_center().wrap().gap_px(4.).children(
                    (0..count).map(|index| gpui::ViewElement::new(Item(index, counter.clone()))),
                ))
                .into_any_element()
        });
        for columns in [10, 5, 10] {
            window.simulate_resize(size(px((columns * 68 - 4) as f32), px(5600.)));
            requests.set(0);
            draw(&mut window);
            assert_eq!(requests.get(), count);
            let last = window
                .update(|window, _| window.debug_bounds(&format!("item-{}", count - 1)))
                .ok_or("last item missing")?;
            assert_eq!(last.left(), px(((count - 1) % columns * 68) as f32));
            assert_eq!(last.top(), px(((count - 1) / columns * 28) as f32));
        }
        app.quit();
    }
    Ok(())
}

#[test]
fn layout_helper_rows_wrap_with_distinct_spacing_and_stacks_stay_vertical() -> TestResult {
    let mode = Rc::new(Cell::new(0));
    let width = Rc::new(Cell::new(220.));
    let mode_state = mode.clone();
    let width_state = width.clone();
    let (app, mut window) = mount(move || {
        let children = ["first", "second", "third"]
            .into_iter()
            .map(|selector| tile(selector).w(px(100.)).flex_none().into_any_element())
            .collect();
        let content = match mode_state.get() {
            0 => layout_helpers::row(children).into_any_element(),
            1 => layout_helpers::row_md(children).into_any_element(),
            2 => layout_helpers::showcase_grid(children).into_any_element(),
            _ => layout_helpers::showcase_stack(children).into_any_element(),
        };
        div()
            .w(px(width_state.get()))
            .child(content)
            .into_any_element()
    });
    for (mode_value, gap) in [(0, 16.), (1, 12.), (2, 16.), (3, 16.)] {
        mode.set(mode_value);
        for width_value in [220., 100., 220.] {
            width.set(width_value);
            draw(&mut window);
            let count = if mode_value == 3 || width_value == 100. {
                1
            } else {
                2
            };
            for (index, selector) in ["first", "second", "third"].into_iter().enumerate() {
                let item = bounds(&mut window, selector)?;
                assert_eq!(item.size, size(px(100.), px(20.)));
                assert_eq!(item.left(), px((index % count) as f32 * (100. + gap)));
                assert_eq!(item.top(), px((index / count) as f32 * (20. + gap)));
            }
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn group_box_compact_padding_and_description_reflow_preserve_body() -> TestResult {
    let compact = Rc::new(Cell::new(false));
    let description = Rc::new(Cell::new(false));
    let compact_state = compact.clone();
    let description_state = description.clone();
    let (app, mut window) = mount(move || {
        let group = GroupBox::new("Settings", tile("body"));
        let group = if compact_state.get() {
            group.compact()
        } else {
            group
        };
        let group = if description_state.get() {
            group.description("Project preferences")
        } else {
            group
        };
        div()
            .w(px(300.))
            .text_bg(rgb(0xff00ff))
            .child(group)
            .into_any_element()
    });
    let mut plain_top = None;
    for (is_compact, has_description) in
        [(false, false), (false, true), (true, true), (false, false)]
    {
        compact.set(is_compact);
        description.set(has_description);
        let (scale, quads) = draw(&mut window);
        let body = bounds(&mut window, "body")?;
        let inset = if is_compact { 11. } else { 15. };
        assert_eq!(body.left(), px(inset));
        assert_eq!(body.size, size(px(300. - inset * 2.), px(20.)));
        let labels: Vec<_> = quads
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(rgb(0xff00ff).into()))
            .collect();
        assert_eq!(labels.len(), if has_description { 2 } else { 1 });
        assert!(
            labels
                .iter()
                .all(|label| label.bounds.bottom() < body.top().scale(scale))
        );
        if has_description {
            assert!(body.top() > plain_top.ok_or("plain group geometry missing")?);
        } else if let Some(top) = plain_top {
            assert_eq!(body.top(), top);
        } else {
            plain_top = Some(body.top());
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn group_box_large_type_wraps_above_both_body_rows() -> TestResult {
    for compact in [false, true] {
        let (app, mut window) = mount(move || {
            let group = GroupBox::new(
                "编辑器 Editor",
                div().child(tile("first")).child(tile("last").mt_2()),
            )
            .description("Project preferences 项目设置");
            div()
                .w(px(216.))
                .text_bg(rgb(0xff00ff))
                .child(if compact { group.compact() } else { group })
                .into_any_element()
        });
        let mut initial = None;
        for rem in [16., 24., 32., 16.] {
            // Change the actual font scale independently of display pixel density.
            window.update(|window, _| window.set_rem_size(px(rem)));
            let (scale, quads) = draw(&mut window);
            let first = bounds(&mut window, "first")?;
            let last = bounds(&mut window, "last")?;
            let mut lines: Vec<_> = quads
                .iter()
                .filter(|quad| quad.background.as_solid() == Some(rgb(0xff00ff).into()))
                .map(|quad| quad.bounds)
                .collect();
            lines.sort_by(|a, b| a.top().0.total_cmp(&b.top().0));
            assert!(lines.len() >= 2);
            assert!(
                lines
                    .windows(2)
                    .all(|pair| pair[0].bottom() <= pair[1].top())
            );
            assert!(lines.last().unwrap().bottom() < first.top().scale(scale));
            assert_eq!(first.left(), px(if compact { 11. } else { 15. }));
            assert_eq!(first.left(), last.left());
            assert_eq!(first.right(), last.right());
            assert_eq!(last.top() - first.bottom(), px(rem / 2.));
            let normal = *initial.get_or_insert(first.top());
            if rem == 16. {
                assert_eq!(first.top(), normal);
            } else {
                assert!(first.top() > normal);
            }
        }
        app.quit();
    }
    Ok(())
}

#[test]
fn space_adds_no_leading_or_trailing_gap_for_empty_or_single_content() -> TestResult {
    use liora_components::Space;

    for vertical in [false, true] {
        let (app, mut window) = mount(move || {
            let group = || {
                let space = Space::new().gap(px(40.));
                if vertical { space.vertical() } else { space }
            };
            // Adjacent probes expose both the empty extent and any trailing gap.
            div()
                .flex()
                .items_start()
                .when(vertical, |row| row.flex_col())
                .child(group())
                .child(group().child(div().w(px(23.)).h(px(17.)).debug_selector(|| "only".into())))
                .child(div().w(px(1.)).h(px(1.)).debug_selector(|| "after".into()))
                .into_any_element()
        });
        draw(&mut window);
        let only = bounds(&mut window, "only")?;
        let after = bounds(&mut window, "after")?;
        assert_eq!(only.origin, gpui::point(px(0.), px(0.)));
        assert_eq!(only.size, size(px(23.), px(17.)));
        assert_eq!(
            after.origin,
            if vertical {
                gpui::point(px(0.), px(17.))
            } else {
                gpui::point(px(23.), px(0.))
            }
        );
        app.quit();
    }
    Ok(())
}

#[test]
fn form_inline_wraps_fields_while_default_layout_stacks_them() -> TestResult {
    let inline = Rc::new(Cell::new(true));
    let width = Rc::new(Cell::new(180.));
    let inline_state = inline.clone();
    let width_state = width.clone();
    let (app, mut window) = mount(move || {
        let field = |selector| FormItem::new().child(tile(selector).w(px(80.)));
        div()
            .w(px(width_state.get()))
            .child(
                Form::new()
                    .inline(inline_state.get())
                    .item(field("first"))
                    .item(field("second")),
            )
            .into_any_element()
    });
    for (is_inline, width_value, same_line) in [
        (true, 180., true),
        (true, 100., false),
        (false, 180., false),
        (true, 180., true),
    ] {
        inline.set(is_inline);
        width.set(width_value);
        draw(&mut window);
        let first = bounds(&mut window, "first")?;
        let second = bounds(&mut window, "second")?;
        assert_eq!(first.size, size(px(80.), px(20.)));
        assert_eq!(second.size, first.size);
        if same_line {
            assert_eq!(second.top(), first.top());
            assert_eq!(second.left() - first.right(), px(16.));
        } else {
            assert_eq!(second.left(), first.left());
            assert!(second.top() >= first.bottom() + px(16.));
        }
    }
    app.quit();
    Ok(())
}

#[test]
fn label_custom_icon_overrides_builtin_and_gap_clamps_at_zero() -> TestResult {
    let gap = Rc::new(Cell::new(0.));
    let builtin = Rc::new(Cell::new(false));
    let gap_state = gap.clone();
    let builtin_state = builtin.clone();
    let (app, mut window) = mount(move || {
        let label = Label::new("CPU")
            .custom_icon(div().debug_selector(|| "custom-icon".into()).size(px(18.)))
            .gap(px(gap_state.get()));
        let label = if builtin_state.get() {
            label.icon(IconName::Cpu)
        } else {
            label
        };
        div()
            .w(px(300.))
            .text_bg(rgb(0xff00ff))
            .child(label)
            .into_any_element()
    });
    for (requested_gap, with_builtin) in [
        (0., false),
        (0., true),
        (-10., true),
        (12., true),
        (0., false),
    ] {
        gap.set(requested_gap);
        builtin.set(with_builtin);
        let (scale, quads) = draw(&mut window);
        let icon = bounds(&mut window, "custom-icon")?.scale(scale);
        let labels: Vec<_> = quads
            .iter()
            .filter(|quad| quad.background.as_solid() == Some(rgb(0xff00ff).into()))
            .collect();
        assert_eq!(labels.len(), 1);
        let text = labels[0].bounds;
        assert_eq!(icon.left(), px(0.).scale(scale));
        assert_eq!(icon.size, size(px(18.).scale(scale), px(18.).scale(scale)));
        assert_eq!(
            text.left() - icon.right(),
            px(requested_gap.max(0.)).scale(scale)
        );
        assert!((text.center().y.0 - icon.center().y.0).abs() <= scale);
    }
    app.quit();
    Ok(())
}
