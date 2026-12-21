use gpui::{
    Context, Entity, IntoElement, Quad, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*, px, rgb, size,
};
use liora_components::{Transcript, TranscriptError, TranscriptPosition, init_liora};
use std::{cell::RefCell, error::Error, rc::Rc};

struct TranscriptHost(Entity<Transcript>);

impl Render for TranscriptHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) -> Vec<Quad> {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.painted_quads()
    })
}

fn row_color(id: &str) -> gpui::Hsla {
    match id {
        "history" => rgb(0xffd6e4ff).into(),
        "first" => rgb(0xffe6f4ea).into(),
        "second" => rgb(0xfffff4cc).into(),
        "third" => rgb(0xffffe0e0).into(),
        _ => rgb(0xffeeeeee).into(),
    }
}

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn transcript_public_rows_follow_identity_through_paint_and_prepend() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let rendered = Rc::new(RefCell::new(Vec::<String>::new()));
    let render_log = rendered.clone();
    let transcript = app.update(|cx| {
        cx.new(|_| {
            Transcript::new(move |id, _, _| {
                render_log.borrow_mut().push(id.to_string());
                div()
                    .id(format!("row-{id}"))
                    .w_full()
                    .h(px(24.0))
                    .bg(row_color(id))
                    .into_any_element()
            })
        })
    });
    let host_transcript = transcript.clone();
    let handle = app.open_window(size(px(240.0), px(240.0)), move |_, _| {
        TranscriptHost(host_transcript)
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);

    let _empty_frame = draw(&mut window);
    assert!(rendered.borrow().is_empty());

    let mut update_result = None;
    app.update(|cx| {
        update_result = Some(transcript.update(cx, |view, cx| {
            view.set_items(vec![
                "zero".into(),
                "first".into(),
                "second".into(),
                "third".into(),
                "after-1".into(),
                "after-2".into(),
                "after-3".into(),
                "after-4".into(),
                "after-5".into(),
                "after-6".into(),
                "after-7".into(),
                "after-8".into(),
                "after-9".into(),
                "after-10".into(),
                "after-11".into(),
                "after-12".into(),
                "after-13".into(),
                "after-14".into(),
                "after-15".into(),
                "after-16".into(),
            ])?;
            cx.notify();
            Ok::<(), TranscriptError>(())
        }));
    });
    update_result.ok_or_else(|| std::io::Error::other("Transcript update did not run"))??;
    let tail_frame = draw(&mut window);
    assert!(!tail_frame.is_empty());
    let tail_state = app.update(|cx| transcript.read(cx).list_state());
    assert!(tail_state.bounds_for_item(19).is_some());
    assert!(rendered.borrow().iter().any(|id| id == "after-16"));
    let mut restore_result = None;
    app.update(|cx| {
        restore_result = Some(transcript.update(cx, |view, cx| {
            view.restore_position(&TranscriptPosition {
                item: Some("second".into()),
                offset: 5.0,
                following_tail: false,
            })?;
            cx.notify();
            Ok::<(), TranscriptError>(())
        }));
    });
    restore_result.ok_or_else(|| std::io::Error::other("Transcript restore did not run"))??;
    let _restored_frame = draw(&mut window);
    let restored_position = app.update(|cx| transcript.read(cx).position());
    assert_eq!(restored_position.item.as_deref(), Some("second"));
    assert_eq!(restored_position.offset, 5.0);

    let mut reorder_result = None;
    app.update(|cx| {
        reorder_result = Some(transcript.update(cx, |view, cx| {
            view.set_items(vec![
                "history".into(),
                "third".into(),
                "second".into(),
                "first".into(),
                "after-1".into(),
                "after-2".into(),
                "after-3".into(),
                "after-4".into(),
                "after-5".into(),
                "after-6".into(),
                "after-7".into(),
                "after-8".into(),
                "after-9".into(),
                "after-10".into(),
                "after-11".into(),
                "after-12".into(),
                "after-13".into(),
                "after-14".into(),
                "after-15".into(),
                "after-16".into(),
            ])?;
            cx.notify();
            Ok::<(), TranscriptError>(())
        }));
    });
    reorder_result.ok_or_else(|| std::io::Error::other("Transcript reorder did not run"))??;
    let reordered_frame = draw(&mut window);
    assert!(!reordered_frame.is_empty());
    let position = app.update(|cx| transcript.read(cx).position());
    assert_eq!(position.item.as_deref(), Some("second"));
    assert_eq!(position.offset, 5.0);
    let state = app.update(|cx| transcript.read(cx).list_state());
    assert_eq!(state.logical_scroll_top().item_ix, 2);
    let second = state
        .bounds_for_item(2)
        .ok_or_else(|| std::io::Error::other("reordered anchor is painted"))?;
    let viewport = state.viewport_bounds();
    assert!((second.top() + px(position.offset) - viewport.top()).abs() < px(1.0));

    app.quit();
    Ok(())
}
