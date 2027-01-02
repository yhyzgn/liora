use super::*;
use gpui::{
    Context, InputEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Point, Render,
    TestAppContext, VisualTestContext, WindowHandle, point, size,
};
use std::{error::Error, rc::Weak};

type TestResult = Result<(), Box<dyn Error>>;

const SLIDES: [&str; 3] = ["slide-a", "slide-b", "slide-c"];

struct Surface {
    mounted: bool,
    count: usize,
    autoplay: bool,
    direction: CarouselDirection,
    interval_ms: u64,
    pause_on_hover: bool,
    active_index: Option<usize>,
    accept_changes: bool,
    listen: bool,
    clip_height: Option<Pixels>,
    callback_update: Option<fn(&mut Surface)>,
    changes: Rc<RefCell<Vec<usize>>>,
    callback_lifetime: Weak<()>,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_8()
            .pt_8()
            .when_some(self.clip_height, |root, height| {
                root.h(height).overflow_hidden()
            })
            .when(self.mounted, |root| {
                let view = cx.entity().downgrade();
                let changes = self.changes.clone();
                let lifetime = self.callback_lifetime.upgrade();
                let items = SLIDES[..self.count]
                    .iter()
                    .map(|&slide| {
                        CarouselItem::new(slide)
                            .content(div().h(px(1.)).debug_selector(|| slide.into()))
                    })
                    .collect();
                root.child(
                    Carousel::new(items)
                        .autoplay(self.autoplay)
                        .direction(self.direction)
                        .interval_ms(self.interval_ms)
                        .pause_on_hover(self.pause_on_hover)
                        .indicators_outside()
                        .when_some(self.active_index, Carousel::active_index)
                        .when(self.listen, |carousel| {
                            carousel.on_change(move |index, window, cx| {
                                let _ = &lifetime;
                                changes.borrow_mut().push(index);
                                let redraw = view
                                    .update(cx, |surface, cx| {
                                        if surface.accept_changes {
                                            surface.active_index = Some(index);
                                            cx.notify();
                                        }
                                        if let Some(update) = surface.callback_update {
                                            update(surface);
                                            cx.notify();
                                            true
                                        } else {
                                            false
                                        }
                                    })
                                    .unwrap_or(false);
                                if redraw {
                                    window.draw(cx);
                                }
                            })
                        }),
                )
            })
    }
}

struct Mounted {
    app: TestAppContext,
    handle: WindowHandle<Surface>,
    window: VisualTestContext,
    changes: Rc<RefCell<Vec<usize>>>,
    callback_lifetime: Weak<()>,
}

impl Mounted {
    fn new(configure: impl FnOnce(&mut Surface)) -> Self {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let lifetime = Rc::new(());
        let callback_lifetime = Rc::downgrade(&lifetime);
        let handle = app.open_window(size(px(480.), px(400.)), |_, _| {
            let mut surface = Surface {
                mounted: true,
                count: 3,
                autoplay: true,
                direction: CarouselDirection::Horizontal,
                interval_ms: 500,
                pause_on_hover: true,
                active_index: None,
                accept_changes: false,
                listen: true,
                clip_height: None,
                callback_update: None,
                changes: changes.clone(),
                callback_lifetime: callback_lifetime.clone(),
            };
            configure(&mut surface);
            surface
        });
        let window = VisualTestContext::from_window(handle.into(), &app);
        let mut mounted = Self {
            app,
            handle,
            window,
            changes,
            callback_lifetime,
        };
        mounted.draw();
        mounted
    }

    fn draw(&mut self) {
        self.window.update(|window, cx| window.draw(cx));
        self.drain_ready();
    }

    fn advance(&mut self, ms: u64) {
        self.app.advance_clock(Duration::from_millis(ms));
        self.drain_ready();
    }

    fn drain_ready(&self) {
        let parked = (0..100).any(|_| !self.app.tick());
        assert!(parked, "GPUI tasks did not park within 100 ticks");
    }

    fn dispatch(&mut self, event: impl InputEvent) {
        self.window.update(|window, cx| {
            window.dispatch_event(event.to_platform_input(), cx);
        });
        self.drain_ready();
    }

    fn move_mouse(&mut self, position: Point<Pixels>) {
        self.dispatch(MouseMoveEvent {
            position,
            ..Default::default()
        });
    }

    fn update(&mut self, change: impl FnOnce(&mut Surface)) -> TestResult {
        self.handle.update(&mut self.app, |surface, _, cx| {
            change(surface);
            cx.notify();
        })?;
        self.draw();
        Ok(())
    }

    fn click(&mut self, selector: &'static str) -> TestResult {
        let target = self
            .window
            .debug_bounds(selector)
            .ok_or("Missing carousel control.")?
            .center();
        self.dispatch(MouseDownEvent {
            position: target,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        });
        self.dispatch(MouseUpEvent {
            position: target,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        });
        self.draw();
        Ok(())
    }

    fn expect(&mut self, active: Option<usize>, changes: &[usize]) {
        assert_eq!(self.changes.borrow().as_slice(), changes);
        for (index, slide) in SLIDES.into_iter().enumerate() {
            assert_eq!(
                self.window.debug_bounds(slide).is_some(),
                active == Some(index)
            );
        }
    }
}

impl Drop for Mounted {
    fn drop(&mut self) {
        self.app.quit();
    }
}

#[test]
fn content_stays_clear_of_both_navigation_arrows() -> TestResult {
    let mut carousel = Mounted::new(|surface| surface.autoplay = false);
    let content = carousel
        .window
        .debug_bounds(SLIDES[0])
        .ok_or("Missing carousel element.")?;
    let previous = carousel
        .window
        .debug_bounds("carousel-previous")
        .ok_or("Missing carousel element.")?;
    let next = carousel
        .window
        .debug_bounds("carousel-next")
        .ok_or("Missing carousel element.")?;
    assert!(content.left() >= previous.right() + px(8.));
    assert!(content.right() <= next.left() - px(8.));
    Ok(())
}

#[test]
fn autoplay_requests_one_change_at_each_interval_and_wraps() {
    let mut carousel = Mounted::new(|_| {});
    carousel.expect(Some(0), &[]);
    for (step, active) in [1, 2, 0, 1].into_iter().enumerate() {
        let before = [1, 2, 0, 1];
        carousel.advance(499);
        carousel.draw();
        assert_eq!(carousel.changes.borrow().as_slice(), &before[..step]);
        carousel.advance(1);
        carousel.draw();
        carousel.expect(Some(active), &before[..=step]);
    }
}

#[test]
fn mounted_autoplay_keeps_deadlines_and_authority_across_reduced_motion_toggles() {
    // The app preference limits animation wrappers, not autoplay's documented requests.
    for (controlled_index, active_indices, requests) in [
        (None, [0, 1, 2, 0, 1, 2], [1, 2, 0, 1, 2]),
        (Some(1), [1; 6], [2; 5]),
    ] {
        let mut carousel = Mounted::new(|surface| surface.active_index = controlled_index);
        carousel.app.update(|cx| cx.set_reduce_motion(false));
        carousel.draw();
        carousel.expect(Some(active_indices[0]), &[]);

        for (step, reduce_motion) in [None, Some(true), None, Some(false), None]
            .into_iter()
            .enumerate()
        {
            if let Some(reduce_motion) = reduce_motion {
                carousel.advance(250);
                carousel.draw();
                carousel.expect(Some(active_indices[step]), &requests[..step]);
                carousel
                    .app
                    .update(|cx| cx.set_reduce_motion(reduce_motion));
                carousel.draw();
                carousel.expect(Some(active_indices[step]), &requests[..step]);
                carousel.advance(249);
            } else {
                carousel.advance(499);
            }
            carousel.draw();
            carousel.expect(Some(active_indices[step]), &requests[..step]);
            assert_eq!(
                carousel
                    .window
                    .update(|window, cx| window.run_next_frame_callbacks(cx)),
                0,
                "autoplay must wait for its timer, not request animation frames"
            );

            carousel.advance(1);
            assert_eq!(carousel.changes.borrow().as_slice(), &requests[..=step]);
            carousel.draw();
            carousel.expect(Some(active_indices[step + 1]), &requests[..=step]);
            assert_eq!(
                carousel
                    .window
                    .update(|window, cx| window.run_next_frame_callbacks(cx)),
                0,
                "the painted slide must not start a continuous animation frame loop"
            );
        }
    }
}

#[test]
fn minimum_interval_is_250_milliseconds() {
    let mut carousel = Mounted::new(|surface| surface.interval_ms = 0);
    carousel.advance(249);
    carousel.draw();
    carousel.expect(Some(0), &[]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
}

#[test]
fn extreme_interval_stays_in_native_range_without_immediate_navigation() {
    let configured = Carousel::new(Vec::new()).interval_ms(u64::MAX);
    assert!(Duration::from_millis(configured.interval_ms).as_nanos() <= i64::MAX as u128);
    let mut carousel = Mounted::new(|surface| surface.interval_ms = u64::MAX);
    carousel.advance(10_000);
    carousel.draw();
    carousel.expect(Some(0), &[]);
}

#[test]
fn hovering_outside_indicators_pauses_and_leaving_restarts_the_interval() -> TestResult {
    let mut carousel = Mounted::new(|_| {});
    carousel.advance(200);
    let dot = carousel
        .window
        .debug_bounds("carousel-dot-1")
        .ok_or("Missing carousel element.")?
        .center();
    carousel.move_mouse(dot);
    carousel.advance(1000);
    carousel.draw();
    carousel.expect(Some(0), &[]);

    carousel.move_mouse(point(px(8.), px(8.)));
    carousel.draw();
    carousel.advance(499);
    carousel.expect(Some(0), &[]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    Ok(())
}

#[test]
fn clipped_indicators_do_not_pause_but_revealing_them_under_the_pointer_does() -> TestResult {
    let mut carousel = Mounted::new(|_| {});
    let dot = carousel
        .window
        .debug_bounds("carousel-dot-1")
        .ok_or("Missing carousel element.")?
        .center();
    carousel.update(|surface| surface.clip_height = Some(px(120.)))?;
    carousel.move_mouse(dot);
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(1), &[1]);

    carousel.update(|surface| surface.clip_height = None)?;
    carousel.advance(1000);
    carousel.draw();
    carousel.expect(Some(1), &[1]);

    carousel.move_mouse(point(px(8.), px(8.)));
    carousel.draw();
    carousel.advance(499);
    carousel.expect(Some(1), &[1]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(2), &[1, 2]);
    Ok(())
}

#[test]
fn carousel_controls_wire_pointer_events_to_on_change() -> TestResult {
    let mut carousel = Mounted::new(|surface| surface.pause_on_hover = false);
    carousel.advance(400);
    carousel.click("carousel-next")?;
    carousel.expect(Some(1), &[1]);
    carousel.click("carousel-previous")?;
    carousel.expect(Some(0), &[1, 0]);
    carousel.click("carousel-dot-2")?;
    carousel.expect(Some(2), &[1, 0, 2]);
    let dot = carousel
        .window
        .debug_bounds("carousel-dot-2")
        .ok_or("Missing carousel element.")?
        .center();
    carousel.move_mouse(dot);
    carousel.advance(499);
    carousel.draw();
    carousel.expect(Some(2), &[1, 0, 2]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(0), &[1, 0, 2, 0]);
    Ok(())
}

#[test]
fn uncontrolled_navigation_does_not_require_a_callback() -> TestResult {
    let mut carousel = Mounted::new(|surface| {
        surface.listen = false;
        surface.pause_on_hover = false;
    });
    carousel.click("carousel-next")?;
    carousel.expect(Some(1), &[]);
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(2), &[]);
    Ok(())
}

#[test]
fn explicit_index_stays_authoritative_and_sync_does_not_emit() -> TestResult {
    let mut carousel = Mounted::new(|surface| {
        surface.active_index = Some(1);
        surface.pause_on_hover = false;
    });
    carousel.click("carousel-next")?;
    carousel.expect(Some(1), &[2]);
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(1), &[2, 2]);
    carousel.update(|surface| {
        surface.active_index = Some(2);
        surface.accept_changes = true;
    })?;
    carousel.expect(Some(2), &[2, 2]);
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(0), &[2, 2, 0]);
    carousel.click("carousel-dot-2")?;
    carousel.expect(Some(2), &[2, 2, 0, 2]);
    Ok(())
}

#[test]
fn leaving_controlled_mode_retains_the_last_synchronized_index() -> TestResult {
    let mut carousel = Mounted::new(|surface| {
        surface.autoplay = false;
        surface.active_index = Some(2);
    });
    carousel.click("carousel-next")?;
    carousel.expect(Some(2), &[0]);
    carousel.update(|surface| surface.active_index = None)?;
    carousel.expect(Some(2), &[0]);
    carousel.click("carousel-previous")?;
    carousel.expect(Some(1), &[0, 1]);

    carousel.update(|surface| surface.active_index = Some(0))?;
    carousel.expect(Some(0), &[0, 1]);
    carousel.update(|surface| surface.active_index = None)?;
    carousel.click("carousel-previous")?;
    carousel.expect(Some(2), &[0, 1, 2]);
    Ok(())
}

#[test]
fn zero_or_one_item_cancels_autoplay_and_count_changes_clamp_silently() -> TestResult {
    let mut carousel = Mounted::new(|surface| surface.count = 0);
    carousel.advance(1000);
    carousel.expect(None, &[]);
    carousel.update(|surface| surface.count = 1)?;
    carousel.advance(1000);
    carousel.expect(Some(0), &[]);
    carousel.update(|surface| surface.count = 3)?;
    for _ in 0..2 {
        carousel.advance(500);
        carousel.draw();
    }
    carousel.expect(Some(2), &[1, 2]);
    carousel.update(|surface| surface.count = 2)?;
    carousel.expect(Some(1), &[1, 2]);
    carousel.update(|surface| surface.count = 1)?;
    carousel.advance(1000);
    carousel.draw();
    carousel.expect(Some(0), &[1, 2]);
    Ok(())
}

#[test]
fn emptying_before_pending_wake_cancels_and_restoring_restarts_full_interval() -> TestResult {
    let mut carousel = Mounted::new(|_| {});
    carousel.expect(Some(0), &[]);
    carousel.advance(499);
    carousel.draw();
    carousel.expect(Some(0), &[]);

    carousel.update(|surface| surface.count = 0)?;
    carousel.expect(None, &[]);
    for selector in [
        "carousel-previous",
        "carousel-next",
        "carousel-dot-0",
        "carousel-dot-1",
        "carousel-dot-2",
    ] {
        assert!(carousel.window.debug_bounds(selector).is_none());
    }
    carousel.advance(1);
    carousel.draw();
    carousel.expect(None, &[]);
    for _ in 0..3 {
        carousel.advance(500);
        carousel.draw();
        carousel.expect(None, &[]);
    }

    carousel.update(|surface| surface.count = 3)?;
    carousel.expect(Some(0), &[]);
    carousel.advance(499);
    carousel.draw();
    carousel.expect(Some(0), &[]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    Ok(())
}

#[test]
fn changing_interval_or_disabling_replaces_pending_wake() -> TestResult {
    let mut carousel = Mounted::new(|_| {});
    carousel.advance(400);
    carousel.update(|surface| surface.interval_ms = 1000)?;
    carousel.advance(999);
    carousel.draw();
    carousel.expect(Some(0), &[]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    carousel.update(|surface| surface.autoplay = false)?;
    carousel.advance(1500);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    carousel.update(|surface| surface.autoplay = true)?;
    carousel.advance(1000);
    carousel.draw();
    carousel.expect(Some(2), &[1, 2]);
    Ok(())
}

#[test]
fn callback_can_redraw_with_a_new_count_and_interval() {
    let mut carousel = Mounted::new(|surface| {
        surface.callback_update = Some(|surface| {
            surface.count = 2;
            surface.interval_ms = 1000;
            surface.callback_update = None;
        });
    });
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    carousel.advance(999);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(0), &[1, 0]);
}

#[test]
fn callback_can_redraw_and_unmount_its_own_carousel() {
    let mut carousel = Mounted::new(|surface| {
        surface.callback_update = Some(|surface| {
            surface.mounted = false;
            surface.callback_update = None;
        });
    });
    carousel.advance(500);
    carousel.expect(None, &[1]);
    assert!(carousel.callback_lifetime.upgrade().is_none());
    carousel.advance(1000);
    carousel.expect(None, &[1]);
}

#[test]
fn unmount_drops_callback_and_remount_starts_fresh() -> TestResult {
    let mut carousel = Mounted::new(|_| {});
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    assert!(carousel.callback_lifetime.upgrade().is_some());
    carousel.update(|surface| surface.mounted = false)?;
    assert!(carousel.callback_lifetime.upgrade().is_none());
    carousel.advance(1000);
    carousel.expect(None, &[1]);
    carousel.update(|surface| surface.mounted = true)?;
    carousel.expect(Some(0), &[1]);
    carousel.advance(500);
    carousel.draw();
    carousel.expect(Some(1), &[1, 1]);
    Ok(())
}

#[test]
fn closing_the_window_drops_callback_before_its_pending_wake() {
    let mut carousel = Mounted::new(|_| {});
    carousel.advance(499);
    assert!(carousel.callback_lifetime.upgrade().is_some());
    carousel.window.update(|window, _| window.remove_window());
    carousel.drain_ready();
    assert!(carousel.callback_lifetime.upgrade().is_none());
    carousel.advance(1000);
    assert!(carousel.changes.borrow().is_empty());
}

#[test]
fn clipped_frame_restarts_a_full_interval_when_revealed() -> TestResult {
    let mut carousel = Mounted::new(|_| {});
    carousel.advance(490);
    carousel.update(|surface| surface.clip_height = Some(px(0.)))?;
    carousel.advance(2_000);
    assert!(carousel.changes.borrow().is_empty());
    carousel.update(|surface| surface.clip_height = None)?;
    carousel.advance(499);
    carousel.expect(Some(0), &[]);
    carousel.advance(1);
    carousel.draw();
    carousel.expect(Some(1), &[1]);
    Ok(())
}

#[test]
fn dragging_takes_over_autoplay_and_reverses_without_stale_ticks() {
    for direction in [CarouselDirection::Horizontal, CarouselDirection::Vertical] {
        let mut carousel = Mounted::new(|surface| {
            surface.pause_on_hover = false;
            surface.direction = direction;
        });
        let origin = point(px(240.), px(150.));
        let endpoint = |distance| match direction {
            CarouselDirection::Horizontal => point(origin.x + px(distance), origin.y),
            CarouselDirection::Vertical => point(origin.x, origin.y + px(distance)),
        };
        let mut changes = Vec::new();
        // Cross the previous timer deadline with the pointer held on every drag.
        for index in 0..20 {
            carousel.advance(490);
            carousel.dispatch(MouseDownEvent {
                button: MouseButton::Left,
                position: origin,
                ..Default::default()
            });
            let position = endpoint(if index % 2 == 0 { -60. } else { 60. });
            carousel.dispatch(MouseMoveEvent {
                pressed_button: Some(MouseButton::Left),
                position,
                ..Default::default()
            });
            carousel.draw();
            carousel.advance(50);
            assert_eq!(*carousel.changes.borrow(), changes);
            carousel.dispatch(MouseUpEvent {
                button: MouseButton::Left,
                position,
                ..Default::default()
            });
            carousel.draw();
            changes.push(1 - index % 2);
            carousel.expect(changes.last().copied(), &changes);
        }
        for position in [endpoint(6.), point(px(8.), px(8.))] {
            carousel.dispatch(MouseDownEvent {
                button: MouseButton::Left,
                position: origin,
                ..Default::default()
            });
            carousel.dispatch(MouseUpEvent {
                button: MouseButton::Left,
                position,
                ..Default::default()
            });
            carousel.draw();
            carousel.expect(Some(0), &changes);
        }
        carousel.advance(499);
        carousel.expect(Some(0), &changes);
        carousel.advance(1);
        carousel.draw();
        changes.push(1);
        carousel.expect(Some(1), &changes);
    }
}
