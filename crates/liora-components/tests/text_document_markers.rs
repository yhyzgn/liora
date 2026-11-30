use gpui::{AppContext, Context, IntoElement, Render, TestAppContext, Window, point, px};
use liora_components::{Text, TextBlock, init_liora};
use liora_core::Config;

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
    cx.update(init_liora);
    let handle = gpui::AnyWindowHandle::from(cx.add_window(|_, _| RepeatedListMarkers));
    cx.update_window(handle, |_, window, cx| {
        window.draw(cx).clear(cx);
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
                    window.draw(cx).clear(cx);
                }
                let owner = window.focused(cx).expect("clicked marker must own focus");
                if pass == 0 {
                    assert!(
                        !owners.contains(&owner),
                        "marker {index} must not share another row's selection entity"
                    );
                    owners.push(owner.clone());
                } else {
                    assert_eq!(owners[index], owner, "marker focus must survive redraw");
                }
                window.dispatch_keystroke(gpui::Keystroke::parse("ctrl-a").unwrap(), cx);
                window.dispatch_keystroke(gpui::Keystroke::parse("ctrl-c").unwrap(), cx);
                assert_eq!(
                    cx.read_from_clipboard()
                        .and_then(|item| item.text())
                        .as_deref(),
                    Some(*marker),
                    "pointer must hit marker {index}, not its paragraph"
                );
                window.refresh();
                window.draw(cx).clear(cx);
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
            window.draw(cx).clear(cx);
        }
        window.dispatch_keystroke(gpui::Keystroke::parse("ctrl-a").unwrap(), cx);
        window.dispatch_keystroke(gpui::Keystroke::parse("ctrl-c").unwrap(), cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("Unordered first\nUnordered second\nOrdered first\nRestarted first")
        );
    })
    .unwrap();
}
