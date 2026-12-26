use super::*;
use gpui::{TestAppContext, VisualTestContext};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Page(Entity<DocsPageView>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) {
    // Explicit settlement of the paint-time visibility transition; not a native frame-demand proof.
    for _ in 0..3 {
        window.update(|window, cx| window.draw(cx).clear(cx));
    }
}

fn wheel(window: &mut VisualTestContext, position: gpui::Point<gpui::Pixels>, delta: f32) {
    window.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(delta))),
        modifiers: Default::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    draw(window);
}

#[test]
fn docs_custom_backtop_contains_inner_wheel_and_resets_only_its_real_container() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    app.update(|cx| cx.set_reduce_motion(true));
    let registered = DOC_PAGES
        .iter()
        .find(|page| page.title == "Backtop")
        .ok_or("registered Backtop page")?;
    let document = MarkdownDocument::parse(registered.markdown);
    let row = document.blocks().iter().position(|block| matches!(block, Block::LiveDemo { component } if component.as_ref() == "BacktopCustom")).ok_or("authored custom Backtop row")?;
    let page = app.new(|cx| DocsPageView::new(registered.markdown, cx));
    let list = page.read_with(&app, |page, _| page.virtual_list.clone());
    let outer = list.read_with(&app, |list, _| list.list_state());
    let inner = page.read_with(&app, |page, cx| {
        page.live_demos
            .iter()
            .find(|host| host.read(cx).component.as_ref() == "BacktopCustom")
            .expect("retained custom Backtop host")
            .read(cx)
            .demo
            .read(cx)
            .scroll_handle
            .clone()
    });
    let handle = app.add_window(move |_, _| Page(page));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.simulate_resize(gpui::size(px(1200.0), px(650.0)));
    draw(&mut window);
    outer.scroll_to(gpui::ListOffset {
        item_ix: row,
        offset_in_item: px(0.0),
    });
    draw(&mut window);
    let anchor = || {
        let position = outer.logical_scroll_top();
        (position.item_ix, position.offset_in_item)
    };
    let before = anchor();
    let viewport = inner.bounds();
    assert!(outer.viewport_bounds().contains(&viewport.center()));
    assert_eq!(inner.offset().y, px(0.0));
    wheel(&mut window, viewport.center(), -300.0);
    assert_eq!(
        inner.offset().y,
        px(-300.0),
        "actual shared container must process the wheel"
    );
    assert_eq!(
        anchor(),
        before,
        "the same wheel must not move the outer Docs virtual list"
    );
    let button = window.update(|window, cx| {
        let color = cx.global::<Config>().theme.primary.base;
        let scale = window.scale_factor();
        let buttons = window
            .painted_quads()
            .into_iter()
            .filter(|quad| {
                quad.background.as_solid() == Some(color)
                    && (36.0..=40.0).contains(&(quad.bounds.size.width.0 / scale))
                    && (36.0..=40.0).contains(&(quad.bounds.size.height.0 / scale))
            })
            .map(|quad| {
                gpui::point(
                    px(quad.bounds.center().x.0 / scale),
                    px(quad.bounds.center().y.0 / scale),
                )
            })
            .collect::<Vec<_>>();
        let [center] = buttons.as_slice() else {
            return Err(format!(
                "expected the authored custom Backtop surface: {buttons:?}"
            ));
        };
        Ok(*center)
    })?;
    assert!(viewport.contains(&button));
    window.simulate_click(button, gpui::Modifiers::none());
    draw(&mut window);
    assert_eq!(inner.offset().y, px(0.0));
    assert_eq!(
        anchor(),
        before,
        "Backtop must not reset the outer Docs scroll handle"
    );
    wheel(&mut window, viewport.center(), 100.0);
    assert_eq!(inner.offset().y, px(0.0));
    assert_eq!(
        anchor(),
        before,
        "boundary wheel input remains contained in the authored example"
    );
    let outside = gpui::point(
        outer.viewport_bounds().left() + px(1.0),
        viewport.center().y,
    );
    assert!(!viewport.contains(&outside));
    wheel(&mut window, outside, -100.0);
    assert_ne!(
        anchor(),
        before,
        "wheel input outside the example must still scroll Docs"
    );
    app.quit();
    Ok(())
}
