//! Native Linux compatibility probes for the official GPUI backend.
//! Run each ignored case separately with the fixtures in docs/gpui-latest-upgrade.md.
#![cfg(target_os = "linux")]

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
        let openings = displays
            .iter()
            .map(|display| {
                let options = WindowOptions {
                    display_id: Some(display.id()),
                    window_bounds: Some(WindowBounds::Fullscreen(display.bounds())),
                    ..Default::default()
                };
                let handle = cx.open_window(options, |_, cx| cx.new(|_| Surface));
                (handle, display.id())
            })
            .collect::<Vec<_>>();

        let executor = cx.background_executor().clone();
        cx.spawn(async move |cx| {
            // Keep each request alive until the compositor has created its window.
            let mut windows = Vec::new();
            for (opening, target) in openings {
                windows.push((opening.await.unwrap(), target));
            }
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

#[test]
#[ignore = "requires a native display, Noto Sans and variable Noto Sans CJK SC"]
fn chinese_weight_survives_fallback() {
    let platform = gpui_platform::current_platform(false);
    let rasterizer = platform.text_system();
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui::Application::with_platform(platform).run(move |cx| {
        liora_core::init_liora_with_options(
            cx,
            liora_core::Options::system().with_fonts(liora_core::FontConfig::system()),
        );
        assert!(liora_core::ui_font_family(cx).is_none());
        assert!(liora_core::ui_font_weight(cx).is_none());
        for family in ["Noto Sans CJK SC", "Noto Sans"] {
            assert!(
                liora_core::is_font_family_available(cx, family),
                "missing {family}"
            );
        }
        let opening = cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Surface));
        cx.spawn(async move |cx| {
            let handle = opening.await.unwrap();
            let valid = cx
                .update_window(handle.into(), |_, window, _| {
                    // Use the same native shaping and glyph masks on X11 and Wayland.
                    // Returning to regular tests the font cache as well as requested weights.
                    let mut valid = true;
                    for family in [Some("Noto Sans CJK SC"), Some("Noto Sans"), None] {
                        let masks = [100., 400., 700., 400.].map(|weight| {
                            let text = "中";
                            let mut run = window.text_style().to_run(text.len());
                            if let Some(name) = family {
                                run.font = gpui::font(name);
                            }
                            run.font.weight = gpui::FontWeight(weight);
                            let line = window.text_system().shape_line(
                                text.into(),
                                gpui::px(48.),
                                &[run],
                                None,
                            );
                            let field = &line.runs[0];
                            assert_ne!(field.glyphs[0].id.0, 0);
                            let params = gpui::RenderGlyphParams {
                                font_id: field.font_id,
                                glyph_id: field.glyphs[0].id,
                                font_size: gpui::px(48.),
                                subpixel_variant: gpui::point(0, 0),
                                scale_factor: 1.,
                                is_emoji: false,
                                subpixel_rendering: false,
                                dilation: 0,
                            };
                            let bounds = rasterizer.glyph_raster_bounds(&params).unwrap();
                            rasterizer.rasterize_glyph(&params, bounds).unwrap().1
                        });
                        let ink = masks
                            .each_ref()
                            .map(|m| m.iter().copied().map(u64::from).sum::<u64>());
                        eprintln!("{} ink={ink:?}", family.unwrap_or("system"));
                        valid &= ink[0] > 0
                            && ink[0] < ink[1]
                            && ink[1] < ink[2]
                            && masks[1] == masks[3];
                    }
                    valid
                })
                .unwrap();
            result.set(valid);
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
    assert!(
        passed.get(),
        "expected distinct weights and an exact regular-weight restore"
    );
}
