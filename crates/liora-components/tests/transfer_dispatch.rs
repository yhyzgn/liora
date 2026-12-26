use gpui::{
    Bounds, Entity, Modifiers, Quad, TestAppContext, VisualTestContext, div, prelude::*, px, size,
};
use liora_components::{Transfer, TransferItem, init_liora};
use liora_core::Config;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

struct TransferHost(Entity<Transfer>);

impl gpui::Render for TransferHost {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
            .debug_selector(|| "transfer-root".into())
            .child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) -> Vec<Quad> {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.painted_quads()
    })
}

fn required_bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<Bounds<gpui::Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing Transfer bounds for selector {selector}").into())
}

fn has_selected_checkbox(
    quads: &[Quad],
    bounds: Bounds<gpui::Pixels>,
    scale: f32,
    color: gpui::Hsla,
) -> bool {
    quads.iter().any(|quad| {
        quad.bounds.size == size(px(16.0).scale(scale), px(16.0).scale(scale))
            && bounds.scale(scale).contains(&quad.bounds.center())
            && quad.background.as_solid() == Some(color)
    })
}

#[test]
fn dispatches_actual_item_selection_and_moves_with_exact_keys() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let changes = Rc::new(RefCell::new(Vec::<Vec<String>>::new()));
    let callback_error: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let log = changes.clone();
    let callback_error_for_handler = callback_error.clone();
    let transfer = Transfer::new(vec![
        TransferItem::new("a", "Alpha"),
        TransferItem::new("b", "Disabled").disabled(true),
        TransferItem::new("c", "Gamma"),
    ])
    .id("transfer-dispatch")
    .target_keys(["c"]);
    let transfer = app.update(|cx| {
        cx.new(|cx| {
            let owner: gpui::WeakEntity<Transfer> = cx.weak_entity();
            transfer.on_change(move |keys, _, cx| {
                log.borrow_mut()
                    .push(keys.iter().map(ToString::to_string).collect());
                if let Err(error) = owner.update(cx, |transfer, _| transfer.set_target_keys(keys)) {
                    *callback_error_for_handler.borrow_mut() = Some(error.to_string());
                }
            })
        })
    });
    let handle = app.open_window(size(px(760.0), px(400.0)), move |_, _| {
        TransferHost(transfer)
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let theme = app.update(|cx| cx.global::<Config>().theme.clone());
    let scale = window.update(|window, _| window.scale_factor());

    draw(&mut window);
    let disabled = required_bounds(&mut window, "transfer-dispatch-source-item-b")?;
    let source = required_bounds(&mut window, "transfer-dispatch-source-item-a")?;
    let to_target = required_bounds(&mut window, "transfer-dispatch-to-target")?;

    window.simulate_click(disabled.center(), Modifiers::none());
    let quads = draw(&mut window);
    assert!(changes.borrow().is_empty());
    assert!(!has_selected_checkbox(
        &quads,
        disabled,
        scale,
        theme.primary.base
    ));

    window.simulate_click(source.center(), Modifiers::none());
    let quads = draw(&mut window);
    assert!(has_selected_checkbox(
        &quads,
        source,
        scale,
        theme.primary.base
    ));
    assert!(!has_selected_checkbox(
        &quads,
        disabled,
        scale,
        theme.primary.base
    ));
    assert!(changes.borrow().is_empty());
    window.simulate_click(to_target.center(), Modifiers::none());
    let quads = draw(&mut window);
    if let Some(error) = callback_error.borrow_mut().take() {
        return Err(std::io::Error::other(format!("Transfer on_change failed: {error}")).into());
    }
    assert_eq!(
        &*changes.borrow(),
        &vec![vec!["c".to_owned(), "a".to_owned()]]
    );

    let target = required_bounds(&mut window, "transfer-dispatch-target-item-a")?;
    assert!(has_selected_checkbox(
        &quads,
        target,
        scale,
        theme.primary.base
    ));
    window.simulate_click(target.center(), Modifiers::none());
    let quads = draw(&mut window);
    assert!(!has_selected_checkbox(
        &quads,
        target,
        scale,
        theme.primary.base
    ));
    window.simulate_click(target.center(), Modifiers::none());
    let quads = draw(&mut window);
    assert!(has_selected_checkbox(
        &quads,
        target,
        scale,
        theme.primary.base
    ));

    let to_source = required_bounds(&mut window, "transfer-dispatch-to-source")?;
    assert_eq!(changes.borrow().len(), 1);
    window.simulate_click(to_source.center(), Modifiers::none());
    let quads = draw(&mut window);
    let returned = required_bounds(&mut window, "transfer-dispatch-source-item-a")?;
    assert!(has_selected_checkbox(
        &quads,
        returned,
        scale,
        theme.primary.base
    ));
    required_bounds(&mut window, "transfer-dispatch-target-item-c")?;
    assert_eq!(
        &*changes.borrow(),
        &vec![vec!["c".to_owned(), "a".to_owned()], vec!["c".to_owned()]]
    );
    app.quit();
    Ok(())
}
