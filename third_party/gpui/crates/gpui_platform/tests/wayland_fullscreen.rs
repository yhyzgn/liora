//! Exercise compositor placement through the public window API.
//! Run in a private Wayland session that honors fullscreen output requests.
#![cfg(all(target_os = "linux", feature = "wayland"))]

use gpui::{Window, WindowBounds, WindowOptions, div, prelude::*};
use std::{cell::Cell, rc::Rc, time::Duration};

struct Surface;

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Map a real surface so the compositor can report its actual output.
        div().size_full()
    }
}

#[test]
#[ignore = "requires a private Wayland compositor with two independent outputs"]
fn fullscreen_follows_each_requested_output() {
    assert!(std::env::var_os("WAYLAND_DISPLAY").is_some());
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::application().run(move |cx| {
        let displays = cx.displays();
        assert_eq!(displays.len(), 2);
        let windows = displays
            .iter()
            .map(|display| {
                let options = WindowOptions {
                    display_id: Some(display.id()),
                    window_bounds: Some(WindowBounds::Fullscreen(display.bounds())),
                    ..Default::default()
                };
                let handle = cx
                    .open_window(options, |_, cx| cx.new(|_| Surface))
                    .unwrap();
                (handle, display.id())
            })
            .collect::<Vec<_>>();

        let executor = cx.background_executor().clone();
        cx.spawn(async move |cx| {
            // Configure and surface enter events can arrive in either order.
            // Wait for both, including after leaving and re-entering fullscreen.
            for (step, fullscreen) in [true, false, true].into_iter().enumerate() {
                if step != 0 {
                    for (handle, _) in &windows {
                        cx.update_window((*handle).into(), |_, window, _| {
                            window.toggle_fullscreen()
                        })
                        .unwrap();
                    }
                }
                let mut matched = false;
                for _ in 0..100 {
                    executor.timer(Duration::from_millis(50)).await;
                    matched = windows.iter().all(|(handle, target)| {
                        cx.update_window((*handle).into(), |_, window, cx| {
                            window.is_fullscreen() == fullscreen
                                && (!fullscreen
                                    || window.display(cx).map(|d| d.id()) == Some(*target))
                        })
                        .unwrap()
                    });
                    if matched {
                        break;
                    }
                }
                if !matched {
                    // Quit the platform loop before failing the native test.
                    eprintln!("Timed out waiting for fullscreen={fullscreen} on each output");
                    cx.update(|cx| cx.quit());
                    return;
                }
            }
            result.set(true);
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
    assert!(passed.get());
}
