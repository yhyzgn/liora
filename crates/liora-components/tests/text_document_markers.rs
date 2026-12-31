use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, Window, point, px};
use liora_components::{Text, TextBlock, init_liora};
use liora_core::Config;
use std::error::Error;

struct RepeatedListMarkers;

impl Render for RepeatedListMarkers {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Text::document([
            TextBlock::unordered(["Unordered first", "Unordered second"]),
            TextBlock::ordered(["Ordered first"]),
            TextBlock::ordered(["Restarted first"]),
        ])
        .id("repeated-list-markers")
        .gap(px(12.0))
    }
}

#[gpui::test]
fn list_markers_keep_distinct_focus_owners_across_redraw(cx: &mut TestAppContext) {
    list_markers_keep_distinct_focus_owners_across_redraw_inner(cx)
        .expect("text document marker focus test failed");
}

fn list_markers_keep_distinct_focus_owners_across_redraw_inner(
    cx: &mut TestAppContext,
) -> Result<(), Box<dyn Error>> {
    cx.update(init_liora);
    let ctrl_a = gpui::Keystroke::parse("ctrl-a")
        .map_err(|error| std::io::Error::other(format!("invalid test keystroke: {error}")))?;
    let ctrl_c = gpui::Keystroke::parse("ctrl-c")
        .map_err(|error| std::io::Error::other(format!("invalid test keystroke: {error}")))?;
    let handle = gpui::AnyWindowHandle::from(cx.add_window(|_, _| RepeatedListMarkers));
    cx.update_window(handle, |_, window, cx| {
        window.draw(cx);
        let line_height = cx.global::<Config>().theme.font_size.md * 1.6;
        let rows = [
            (0.0, "•"),
            (line_height + 4.0, "•"),
            (2.0 * line_height + 16.0, "1."),
            (3.0 * line_height + 28.0, "1."),
        ];
        let mut owners = Vec::new();
        // A separate executable isolates process-global selection; TestWindow does not activate AT.
        for pass in 0..2 {
            for (index, (top, marker)) in rows.iter().enumerate() {
                let position = point(px(3.0), px(top + line_height / 2.0));
                for event in [
                    gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                        position,
                        button: gpui::MouseButton::Left,
                        ..Default::default()
                    }),
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position,
                        button: gpui::MouseButton::Left,
                        ..Default::default()
                    }),
                ] {
                    window.dispatch_event(event, cx);
                    window.draw(cx);
                }
                let owner = window
                    .focused(cx)
                    .ok_or_else(|| std::io::Error::other("clicked marker must own focus"))?;
                if pass == 0 {
                    assert!(
                        !owners.contains(&owner),
                        "marker {index} must not share another row's selection entity"
                    );
                    owners.push(owner.clone());
                } else {
                    assert_eq!(owners[index], owner, "marker focus must survive redraw");
                }
                window.dispatch_keystroke(ctrl_a.clone(), cx);
                window.dispatch_keystroke(ctrl_c.clone(), cx);
                assert_eq!(
                    cx.read_clipboard(gpui::ClipboardKind::Standard)
                        .and_then(|item| item.text())
                        .as_deref(),
                    Some(*marker),
                    "pointer must hit marker {index}, not its paragraph"
                );
                window.refresh();
                window.draw(cx);
                assert_eq!(window.focused(cx), Some(owner));
            }
        }
        let position = point(px(32.0), px(line_height / 2.0));
        for event in [
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                position,
                button: gpui::MouseButton::Left,
                ..Default::default()
            }),
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                position,
                button: gpui::MouseButton::Left,
                ..Default::default()
            }),
        ] {
            window.dispatch_event(event, cx);
            window.draw(cx);
        }
        window.dispatch_keystroke(ctrl_a, cx);
        window.dispatch_keystroke(ctrl_c, cx);
        assert_eq!(
            cx.read_clipboard(gpui::ClipboardKind::Standard)
                .and_then(|item| item.text())
                .as_deref(),
            Some("Unordered first\nUnordered second\nOrdered first\nRestarted first")
        );
        Ok::<(), Box<dyn Error>>(())
    })??;
    Ok(())
}
