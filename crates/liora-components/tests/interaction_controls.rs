use gpui::{
    Context, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    rgb, size,
};
use liora_components::{Breadcrumb, BreadcrumbItem, init_liora};
use std::{cell::Cell, rc::Rc};

struct Trail {
    ancestor: Rc<Cell<usize>>,
    current: Rc<Cell<usize>>,
    replaced: bool,
}

impl Render for Trail {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let ancestor = self.ancestor.clone();
        let current = self.current.clone();
        let increment = if self.replaced { 10 } else { 1 };
        div().size_full().text_bg(rgb(0xff00ff)).child(
            Breadcrumb::new()
                .id("public-trail")
                .item(BreadcrumbItem::new("Home").on_click(move |_, _| {
                    ancestor.set(ancestor.get() + increment);
                }))
                .item(BreadcrumbItem::new("Current").on_click(move |_, _| {
                    current.set(current.get() + 1);
                })),
        )
    }
}

#[test]
fn breadcrumb_pointer_uses_redrawn_ancestor_callback_and_never_activates_current()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let ancestor = Rc::new(Cell::new(0));
    let current = Rc::new(Cell::new(0));
    let handle = app.open_window(size(px(400.0), px(200.0)), |_, _| Trail {
        ancestor: ancestor.clone(),
        current: current.clone(),
        replaced: false,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let mut labels = window.update(|window, cx| {
        window.draw(cx).clear(cx);
        let mut labels: Vec<_> = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background.as_solid() == Some(rgb(0xff00ff).into()))
            .collect();
        labels.sort_by(|a, b| a.bounds.left().0.total_cmp(&b.bounds.left().0));
        labels
    });
    assert_eq!(
        labels.len(),
        3,
        "ancestor, separator and current must paint"
    );
    let scale = window.update(|window, _| window.scale_factor());
    let positions: Vec<_> = labels
        .drain(..)
        .map(|quad| {
            let center = quad.bounds.center();
            gpui::point(px(center.x.0 / scale), px(center.y.0 / scale))
        })
        .collect();
    window.simulate_click(positions[0], Modifiers::none());
    assert_eq!(ancestor.get(), 1);
    window.simulate_click(positions[1], Modifiers::none());
    window.simulate_click(positions[2], Modifiers::none());
    assert_eq!(
        ancestor.get(),
        1,
        "separator and current are not ancestor links"
    );
    assert_eq!(
        current.get(),
        0,
        "even a supplied callback cannot activate current"
    );
    handle.update(&mut app, |trail, _, cx| {
        trail.replaced = true;
        cx.notify();
    })?;
    window.update(|window, cx| window.draw(cx).clear(cx));
    window.simulate_click(positions[0], Modifiers::none());
    assert_eq!(ancestor.get(), 11, "redraw must replace the old callback");
    window.simulate_click(positions[2], Modifiers::none());
    assert_eq!(current.get(), 0);
    app.quit();
    Ok(())
}
