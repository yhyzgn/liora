// Append only to an exported Gallery main.rs for the two recorded revisions.
// This experiment runs on a dedicated 1440 x 960 virtual output.
// Count calls in the instrumented process, including GPUI and the host.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::AtomicU64;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
struct Meter;
#[global_allocator]
static METER: Meter = Meter;
// SAFETY: forward layouts and pointers unchanged. The counter never allocates.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn benchmark(cx: &mut App) {
    use gpui::{Modifiers, MouseButton as B, PlatformInput as E};
    let opening = open_gallery_window(cx);
    cx.spawn(async move |cx| {
        let handle = opening.await.unwrap();
        let scene = std::env::var("SCENE").unwrap();
        let scene = scene.as_str();
        let count: u64 = std::env::var("COUNT").unwrap().parse().unwrap();
        let step: u64 = std::env::var("STEP").unwrap().parse().unwrap();
        let probe = std::env::var_os("PROBE").is_some();
        macro_rules! wait_ms {
            ($ms:expr) => {
                cx.background_executor()
                    .timer(Duration::from_millis($ms))
                    .await
            };
        }
        // Let GPUI flush the press before release, including host notifications.
        macro_rules! key {
            ($k:expr) => {{
                handle
                    .update(cx, |_, window, cx| {
                        let key = $k;
                        let keystroke =
                            gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
                        let handled = window.dispatch_keystroke(keystroke, cx);
                        // A coincident animation frame cannot prove a key was consumed.
                        if matches!(key, "space" | "right" | "left" | "down") {
                            assert!(handled, "unhandled {key} on {scene}");
                        }
                    })
                    .unwrap();
                let after = cx.background_executor().now();
                wait_ms!(21);
                handle
                    .update(cx, |_, window, cx| {
                        let keystroke =
                            gpui::Keystroke::parse_with_os($k, cx.platform_info().os).unwrap();
                        window.dispatch_event(E::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
                    })
                    .unwrap();
                after
            }};
        }
        macro_rules! snapshot {
            () => {
                handle
                    .update(cx, |_, window, _| {
                        (
                            window.frame_duration_snapshot(),
                            window.input_latency_snapshot(),
                        )
                    })
                    .unwrap()
            };
        }
        // Only navigation is direct. All measured changes go through input handlers.
        handle
            .update(cx, |root, window, cx| {
                let gallery = root.downcast::<Gallery>().unwrap();
                gallery.update(cx, |gallery, cx| {
                    let index = gallery
                        .entries
                        .iter()
                        .position(|entry| entry.name.starts_with(scene))
                        .unwrap();
                    gallery.selected = index;
                    gallery.active_demo = Some((gallery.entries[index].render)(cx));
                    gallery.active_demo_index = Some(index);
                    cx.notify();
                });
                apply_theme_mode(window, cx, ThemeMode::Light);
            })
            .unwrap();
        wait_ms!(850);
        let (x, y) = match scene {
            "Settings" => (1067., 385.),
            "Segmented" => (375., 252.),
            _ => (540., 400.),
        };
        let position = gpui::point(px(x), px(y));
        let modifiers = Modifiers::none();
        handle
            .update(cx, |_, window, cx| {
                println!(
                    "READY {:?} {:?}",
                    window.viewport_size(),
                    window.refresh_interval(cx)
                );
                window.dispatch_event(
                    E::MouseMove(gpui::MouseMoveEvent {
                        position,
                        modifiers,
                        pressed_button: None,
                    }),
                    cx,
                );
                window.dispatch_event(
                    E::MouseDown(gpui::MouseDownEvent {
                        position,
                        modifiers,
                        button: B::Left,
                        click_count: 1,
                        first_mouse: false,
                    }),
                    cx,
                );
            })
            .unwrap();
        wait_ms!(60);
        handle
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    E::MouseUp(gpui::MouseUpEvent {
                        position,
                        modifiers,
                        button: B::Left,
                        click_count: 1,
                    }),
                    cx,
                );
            })
            .unwrap();
        handle
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    E::MouseMove(gpui::MouseMoveEvent {
                        position: gpui::point(px(290.), px(450.)),
                        modifiers,
                        pressed_button: None,
                    }),
                    cx,
                );
            })
            .unwrap();
        wait_ms!(450);
        gpui::profiler::set_trace_enabled(true);
        let action = |i: u64| match scene {
            "Settings" => "space",
            "Segmented" => ["right", "right", "left", "left"][i as usize % 4],
            _ => "down",
        };
        for i in 0..12 {
            key!(action(i));
            wait_ms!(75);
        }
        wait_ms!(600);
        println!("WARM");
        if probe {
            wait_ms!(600);
        }
        // Discard launch, focus and warm-up. Use absolute deadlines to avoid drift.
        let (start, inputs) = snapshot!();
        let mut times = Vec::with_capacity(count as usize);
        let mut frames = gpui::profiler::FrameTimingCollector::new();
        let allocs = ALLOCS.load(Ordering::Relaxed);
        let now = std::time::Instant::now();
        println!("START");
        for i in 0..count {
            let sent = cx.background_executor().now();
            let after = key!(action(i));
            times.push((sent, after));
            cx.background_executor()
                .timer(Duration::from_millis(step * (i + 1)).saturating_sub(now.elapsed()))
                .await;
        }
        // Stop counting before collecting frame events and sorting samples.
        let elapsed = now.elapsed().as_millis();
        let total = ALLOCS.load(Ordering::Relaxed) - allocs;
        println!("END {elapsed} {total}");
        let (mut end, mut latency) = snapshot!();
        end.draw_duration_histogram
            .subtract(&start.draw_duration_histogram)
            .unwrap();
        latency
            .latency_histogram
            .subtract(&inputs.latency_histogram)
            .unwrap();
        for (label, h) in [
            ("DRAW", end.draw_duration_histogram),
            ("INPUT", latency.latency_histogram),
        ] {
            println!(
                "{label} {} {} {} {} {} {}",
                h.len(),
                h.value_at_quantile(0.5),
                h.value_at_quantile(0.95),
                h.value_at_quantile(0.99),
                h.count_between(16_666_667, u64::MAX),
                h.count_between(33_333_334, u64::MAX)
            );
        }
        use gpui::profiler::FrameEvent;
        let events = frames.collect_unseen();
        let mut draws = vec![];
        let mut presents = vec![];
        let mut costs = vec![];
        for event in events {
            match event {
                FrameEvent::Draw(draw) => {
                    draws.push(draw.draw_start);
                    costs.push([
                        draw.phases.request_layout.as_nanos(),
                        draw.phases.prepaint.as_nanos(),
                        draw.phases.paint.as_nanos(),
                    ]);
                }
                FrameEvent::Present(p) => presents.push(p.present_end),
            }
        }
        // Pair input with a new draw and its first completed submission.
        let mut samples = vec![];
        let mut dispatch = vec![];
        for (time, after) in times {
            dispatch.push(after.duration_since(time).as_nanos());
            if let Some(draw) = draws.iter().find(|&&at| at >= time)
                && let Some(end) = presents.iter().find(|at| *at >= draw)
            {
                samples.push(end.duration_since(time).as_nanos());
            }
        }
        for (name, mut values) in [
            ("FEEDBACK", samples),
            ("DISPATCH", dispatch),
            ("LAYOUT", costs.iter().map(|c| c[0]).collect()),
            ("PREPAINT", costs.iter().map(|c| c[1]).collect()),
            ("PAINT", costs.iter().map(|c| c[2]).collect()),
        ] {
            values.sort_unstable();
            let n = values.len();
            if n > 0 {
                println!(
                    "{name} {n} {} {} {} {}",
                    values[n.div_ceil(2) - 1],
                    values[(95 * n).div_ceil(100) - 1],
                    values[(99 * n).div_ceil(100) - 1],
                    values.iter().filter(|&&v| v > 33_333_333).count()
                );
            }
        }
        wait_ms!(800);
        let before = snapshot!().0.draw_duration_histogram.len();
        println!("IDLE");
        wait_ms!(1500);
        println!(
            "REST {}",
            snapshot!().0.draw_duration_histogram.len() - before
        );
        // Keep /proc counters available until the observer takes its last sample.
        let mut ack = String::new();
        std::io::stdin().read_line(&mut ack).unwrap();
        assert_eq!(ack.trim(), "sampled");
        // Lifecycle probes are separate from the five timed runs. Only keep weak
        // views so the probe itself cannot retain a dismissed popup or window.
        if probe {
            if scene == "Segmented" {
                key!("tab");
                wait_ms!(80);
                key!("tab");
                wait_ms!(80);
                let trigger = handle
                    .update(cx, |_, w, cx| w.focused(cx).unwrap())
                    .unwrap();
                let mut dismissed = Vec::new();
                for _ in 0..100 {
                    key!("enter");
                    wait_ms!(120);
                    dismissed.push(cx.update(|cx| {
                        let entries = &cx.global::<liora_core::ActivePopover>().0;
                        assert_eq!(entries.len(), 1);
                        entries[0].view.downgrade()
                    }));
                    key!("escape");
                    wait_ms!(100);
                    handle
                        .update(cx, |_, w, cx| {
                            assert!(trigger.is_focused(w));
                            assert!(cx.global::<liora_core::ActivePopover>().0.is_empty());
                        })
                        .unwrap();
                }
                wait_ms!(600);
                assert!(dismissed.iter().all(|view| view.upgrade().is_none()));
                println!("RELEASED {}", dismissed.len());
            }
            // Give the observer time to switch focus or cover the whole window.
            for phase in ["BACKGROUND", "COVERED"] {
                println!("PREPARE {phase}");
                wait_ms!(850);
                let active = handle.update(cx, |_, w, _| w.is_window_active()).unwrap();
                let before = snapshot!().0.draw_duration_histogram.len();
                wait_ms!(1500);
                println!(
                    "{phase} {active} {}",
                    snapshot!().0.draw_duration_histogram.len() - before
                );
            }
            // Linux normally quits on removal of the last window. Keep the
            // event loop alive long enough to check the weak root after cleanup.
            cx.update(|cx| cx.set_quit_mode(gpui::QuitMode::Explicit));
            let root = handle
                .update(cx, |root, w, _| {
                    w.remove_window();
                    root.downgrade()
                })
                .unwrap();
            wait_ms!(500);
            assert!(root.upgrade().is_none());
            println!("CLOSED");
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}
