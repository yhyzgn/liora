use gpui::{Entity, Modifiers, Quad, TestAppContext, VisualTestContext, div, prelude::*, px, size};
use liora_components::{Tree, TreeNode, init_liora};
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

struct TreeHost(Entity<Tree>);

impl gpui::Render for TreeHost {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
            // Transparent row backgrounds are culled. Mark the actual label paint.
            .text_bg(gpui::rgb(0xff00ff))
            .debug_selector(|| "tree-dispatch-root".into())
            .child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) -> Vec<Quad> {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx);
        window.painted_quads()
    })
}

fn required_bounds(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Result<gpui::Bounds<gpui::Pixels>, Box<dyn Error>> {
    window
        .debug_bounds(selector)
        .ok_or_else(|| format!("missing Tree bounds for selector {selector}").into())
}

fn paints_inside(quads: &[Quad], bounds: gpui::Bounds<gpui::Pixels>, scale: f32) -> bool {
    // Entering child rows can be midway through their opacity animation.
    quads.iter().any(|quad| {
        bounds.scale(scale).contains(&quad.bounds.center())
            && quad.background.as_solid().is_some_and(|color| {
                color.a > 0.0 && gpui::Hsla { a: 1.0, ..color } == gpui::rgb(0xff00ff).into()
            })
    })
}

#[test]
fn public_rows_expand_collapse_and_dispatch_selection_once() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let events = Rc::new(RefCell::new(Vec::<String>::new()));
    let log = events.clone();
    let tree = app.update(|cx| {
        cx.new(|_| {
            Tree::new(vec![
                TreeNode::new("parent", "Parent").child(TreeNode::new("child", "Child")),
                TreeNode::new("sibling", "Sibling"),
            ])
            .show_checkbox(true)
            .on_node_click(move |id, _, _| log.borrow_mut().push(id.to_string()))
        })
    });
    let handle = app.open_window(size(px(520.0), px(320.0)), move |_, _| TreeHost(tree));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let scale = window.update(|window, _| window.scale_factor());

    let quads = draw(&mut window);
    let parent = required_bounds(&mut window, "tree-row-parent")?;
    assert!(window.debug_bounds("tree-row-child").is_none());
    assert!(
        paints_inside(&quads, parent, scale),
        "Tree parent row did not paint"
    );

    window.simulate_click(parent.center(), Modifiers::none());
    draw(&mut window);
    let child = required_bounds(&mut window, "tree-row-child")?;
    assert!(child.origin.y > parent.origin.y);
    assert_eq!(&*events.borrow(), &["parent"]);

    window.simulate_click(child.center(), Modifiers::none());
    let quads = draw(&mut window);
    assert!(
        paints_inside(&quads, child, scale),
        "selected Tree child row did not paint"
    );
    assert_eq!(&*events.borrow(), &["parent", "child"]);

    let parent = required_bounds(&mut window, "tree-row-parent")?;
    window.simulate_click(parent.center(), Modifiers::none());
    let quads = draw(&mut window);
    assert!(window.debug_bounds("tree-row-child").is_none());
    assert!(
        paints_inside(&quads, parent, scale),
        "collapsed Tree parent row did not paint"
    );
    assert_eq!(&*events.borrow(), &["parent", "child", "parent"]);

    app.quit();
    Ok(())
}
