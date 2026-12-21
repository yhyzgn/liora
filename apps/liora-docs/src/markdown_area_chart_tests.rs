use super::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Page(gpui::AnyView);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new("AreaChart caller hover", self.0.clone())
            .mode(liora_components::WindowFrameMode::System)
    }
}

fn plot(window: &mut VisualTestContext, index: usize) -> TestResult<Bounds<Pixels>> {
    window.update(|window, cx| {
        let palette = liora_components::ChartPalette::from_config(cx.global::<Config>());
        let scale = window.scale_factor();
        let mut axes = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.background.as_solid() == Some(palette.axis)
                    && (quad.bounds.size.width.0 / scale - 1.0).abs() < 0.1
                    && quad.bounds.size.height.0 / scale > 100.0
            })
            .map(|quad| {
                Bounds::new(
                    gpui::point(
                        px(quad.bounds.left().0 / scale),
                        px(quad.bounds.top().0 / scale),
                    ),
                    gpui::size(
                        px(quad.bounds.size.width.0 / scale),
                        px(quad.bounds.size.height.0 / scale),
                    ),
                )
            })
            .collect::<Vec<_>>();
        axes.sort_by(|left, right| left.top().partial_cmp(&right.top()).unwrap());
        axes.get(index)
            .copied()
            .ok_or_else(|| format!("missing actual chart axis {index}: {axes:?}").into())
    })
}

fn tooltip(window: &mut VisualTestContext) -> Vec<(String, String)> {
    window.update(|_, cx| {
        cx.global::<liora_core::ActiveTooltip>()
            .0
            .iter()
            .map(|tooltip| (tooltip.id.to_string(), tooltip.content.to_string()))
            .collect()
    })
}

#[test]
fn registered_gallery_and_docs_overlay_callers_dispatch_measured_hover_radius() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let gallery = liora_gallery::demos::registry()
        .into_iter()
        .find(|entry| entry.name == "AreaChart 面积图")
        .ok_or("registered Gallery AreaChart")?;
    let registered = DOC_PAGES
        .iter()
        .find(|page| page.title == "AreaChart")
        .ok_or("registered Docs AreaChart")?;
    let document = MarkdownDocument::parse(registered.markdown);
    assert!(document.blocks().iter().any(|block| matches!(block, Block::LiveDemo { component } if component.as_ref() == "AreaChartOverlay")));
    let docs = app.new(|cx| DocsPageView::new(registered.markdown, cx));
    let host = docs.read_with(&app, |page, cx| {
        page.live_demos
            .iter()
            .find(|host| host.read(cx).component.as_ref() == "AreaChartOverlay")
            .expect("retained authored AreaChartOverlay host")
            .clone()
    });
    for gallery_caller in [true, false] {
        let view = if gallery_caller {
            app.update(|cx| (gallery.render)(cx))
        } else {
            host.clone().into()
        };
        let handle = app.add_window(move |_, _| Page(view));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.simulate_resize(gpui::size(px(1200.0), px(1400.0)));
        window.update(|window, cx| window.draw(cx).clear(cx));
        let axis = plot(&mut window, usize::from(gallery_caller))?;
        let id = if gallery_caller {
            "area-chart-demo-overlay-tooltip"
        } else {
            "docs-area-chart-overlay-tooltip"
        };
        let position = |value: f32, distance: f32| {
            gpui::point(
                axis.left() + px(distance),
                axis.top() + axis.size.height * (1.0 - value / 100.0),
            )
        };
        window.simulate_mouse_move(position(28.0, 14.0), None, gpui::Modifiers::none());
        assert_eq!(
            tooltip(&mut window),
            [(id.to_string(), "Desktop · Mon: 28".to_string())],
            "authored 18px hit radius must include a point 14px away"
        );
        window.simulate_mouse_move(position(18.0, 0.0), None, gpui::Modifiers::none());
        assert_eq!(
            tooltip(&mut window),
            [(id.to_string(), "Mobile · Mon: 18".to_string())],
            "caller must preserve the second series and nearest-point dispatch"
        );
        window.simulate_mouse_move(position(28.0, 20.0), None, gpui::Modifiers::none());
        assert!(
            tooltip(&mut window).is_empty(),
            "moving beyond the authored radius must clear that caller tooltip"
        );
        window.update(|window, _| window.remove_window());
    }
    app.quit();
    Ok(())
}
