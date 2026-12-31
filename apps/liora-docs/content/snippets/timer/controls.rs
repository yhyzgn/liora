#[cfg(test)]
use gpui::div;
use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Button, Space, Timer};
use std::time::Duration;

// The host owns elapsed time; each run gets a fresh Timer identity.
pub struct ControlledTimer {
    make_timer: fn(Duration) -> Timer,
    timer: Timer,
    running: bool,
}

impl ControlledTimer {
    pub fn new(make_timer: fn(Duration) -> Timer, elapsed: Duration) -> Self {
        Self {
            make_timer,
            timer: make_timer(elapsed).start(),
            running: true,
        }
    }

    fn pause_at(&mut self, elapsed: Duration) {
        self.timer = (self.make_timer)(elapsed).paused();
        self.running = false;
    }

    fn pause(&mut self) {
        self.pause_at(self.timer.snapshot().elapsed);
    }

    fn resume(&mut self) {
        if !self.running && !self.timer.snapshot().finished {
            self.timer = (self.make_timer)(self.timer.snapshot().elapsed).start();
            self.running = true;
        }
    }

    fn reset(&mut self) {
        self.pause_at(Duration::ZERO);
    }
}

pub fn controlled_timer(
    cx: &mut App,
    make_timer: fn(Duration) -> Timer,
    elapsed: Duration,
) -> AnyView {
    cx.new(|_| ControlledTimer::new(make_timer, elapsed)).into()
}

impl Render for ControlledTimer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let snapshot = self.timer.snapshot();
        let label = if self.running {
            "Pause"
        } else if snapshot.elapsed.is_zero() {
            "Start"
        } else {
            "Resume"
        };
        let toggle = Button::new(label)
            .id("controlled-timer-toggle")
            .disabled(snapshot.finished)
            .on_click(cx.listener(|this, _, _, cx| {
                if this.running {
                    this.pause();
                } else {
                    this.resume();
                }
                cx.notify();
            }));
        let reset = Button::new("Reset").on_click(cx.listener(|this, _, _, cx| {
            this.reset();
            cx.notify();
        }));
        #[cfg(test)]
        let toggle = div()
            .debug_selector(|| "controlled-timer-toggle".into())
            .child(toggle);
        #[cfg(test)]
        let reset = div()
            .debug_selector(|| "controlled-timer-reset".into())
            .child(reset);
        Space::new()
            .vertical()
            .gap_md()
            .child(self.timer.clone())
            .child(Space::new().gap_md().child(toggle).child(reset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(
        window: &mut gpui::VisualTestContext,
        key: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        window.simulate_keystrokes(key);
        let keystroke =
            window.update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))?;
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
        });
        Ok(())
    }

    #[test]
    fn pause_resume_reset_preserves_elapsed_and_countdown_duration() {
        let mut state = ControlledTimer::new(
            |elapsed| Timer::count_down(Duration::from_secs(30), elapsed),
            Duration::ZERO,
        );
        // Inject the pause snapshot without sleeps or a native window.
        state.pause_at(Duration::from_secs(12));
        assert_eq!(state.timer.snapshot().elapsed, Duration::from_secs(12));
        assert_eq!(
            state.timer.snapshot().remaining,
            Some(Duration::from_secs(18))
        );
        state.resume();
        assert!(state.running);
        assert_eq!(
            state.timer.clone().paused().snapshot().elapsed,
            Duration::from_secs(12)
        );
        assert!(state.timer.snapshot().elapsed >= Duration::from_secs(12));
        state.pause_at(Duration::from_secs(40));
        state.resume();
        assert!(!state.running);
        assert_eq!(state.timer.snapshot().remaining, Some(Duration::ZERO));
        state.reset();
        assert!(!state.running);
        assert_eq!(state.timer.snapshot().elapsed, Duration::ZERO);
        assert_eq!(
            state.timer.snapshot().remaining,
            Some(Duration::from_secs(30))
        );
        state.resume();
        assert!(state.running);
    }

    #[test]
    fn completed_countdown_skips_disabled_toggle_and_reset_reenables_keyboard_start()
    -> Result<(), Box<dyn std::error::Error>> {
        std::thread_local! {
            static FACTORY_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }
        FACTORY_CALLS.set(0);
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let root = app.add_window(|_, _| {
            ControlledTimer::new(
                |elapsed| {
                    FACTORY_CALLS.set(FACTORY_CALLS.get() + 1);
                    Timer::count_down(Duration::from_secs(30), elapsed)
                },
                Duration::from_secs(40),
            )
        });
        let mut window = gpui::VisualTestContext::from_window(root.into(), &app);
        let reset_focus = window
            .update(|window, cx| {
                window.draw(cx);
                window.focus_next(cx);
                window.focused(cx)
            })
            .ok_or("completed countdown must retain a Reset tab stop")?;
        press(&mut window, "shift-tab")?;
        window.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&reset_focus)));
        assert_eq!(FACTORY_CALLS.get(), 1);
        root.update(&mut app, |state, _, _| {
            assert!(state.timer.snapshot().finished)
        })?;

        press(&mut window, "enter")?;
        assert_eq!(FACTORY_CALLS.get(), 2);
        root.update(&mut app, |state, _, _| {
            assert!(!state.running);
            assert_eq!(state.timer.snapshot().elapsed, Duration::ZERO);
            assert_eq!(
                state.timer.snapshot().remaining,
                Some(Duration::from_secs(30))
            );
            assert!(!state.timer.snapshot().finished);
        })?;
        window.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&reset_focus)));
        press(&mut window, "shift-tab")?;
        let toggle_focus = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Reset must reenable the Start tab stop")?;
        assert_ne!(toggle_focus, reset_focus);
        press(&mut window, "enter")?;
        assert_eq!(FACTORY_CALLS.get(), 3);
        root.update(&mut app, |state, _, _| assert!(state.running))?;
        window.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&toggle_focus)));
        press(&mut window, "space")?;
        assert_eq!(FACTORY_CALLS.get(), 4);
        root.update(&mut app, |state, _, _| assert!(!state.running))?;
        window.update(|window, cx| assert_eq!(window.focused(cx).as_ref(), Some(&toggle_focus)));
        app.quit();
        Ok(())
    }

    #[test]
    fn keyboard_toggle_retains_focus_and_activates_once_across_labels_and_reset()
    -> Result<(), Box<dyn std::error::Error>> {
        std::thread_local! {
            static FACTORY_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }

        for countdown in [false, true] {
            FACTORY_CALLS.set(0);
            let make_timer: fn(Duration) -> Timer = if countdown {
                |elapsed| {
                    FACTORY_CALLS.set(FACTORY_CALLS.get() + 1);
                    Timer::count_down(Duration::from_secs(30), elapsed)
                }
            } else {
                |elapsed| {
                    FACTORY_CALLS.set(FACTORY_CALLS.get() + 1);
                    Timer::count_up(elapsed)
                }
            };
            let mut app = gpui::TestAppContext::single();
            app.update(liora_components::init_liora);
            let root = app
                .add_window(move |_, _| ControlledTimer::new(make_timer, Duration::from_secs(12)));
            let mut window = gpui::VisualTestContext::from_window(root.into(), &app);
            let toggle_focus = window
                .update(|window, cx| {
                    window.draw(cx);
                    window.focus_next(cx);
                    window.focused(cx)
                })
                .ok_or("toggle must hold focus")?;
            assert_eq!(FACTORY_CALLS.get(), 1);

            for (key, running, calls) in [("enter", false, 2), ("space", true, 3)] {
                press(&mut window, key)?;
                root.update(&mut app, |state, _, _| {
                    assert_eq!(state.running, running);
                    assert!(state.timer.snapshot().elapsed >= Duration::from_secs(12));
                })?;
                assert_eq!(FACTORY_CALLS.get(), calls);
                window.update(|window, cx| {
                    assert_eq!(window.focused(cx).as_ref(), Some(&toggle_focus));
                });
            }

            press(&mut window, "tab")?;
            let reset_focus = window
                .update(|window, cx| window.focused(cx))
                .ok_or("reset must hold focus")?;
            assert_ne!(reset_focus, toggle_focus);
            press(&mut window, "enter")?;
            root.update(&mut app, |state, _, _| {
                assert!(!state.running);
                assert_eq!(state.timer.snapshot().elapsed, Duration::ZERO);
            })?;
            assert_eq!(FACTORY_CALLS.get(), 4);
            window.update(|window, cx| {
                assert_eq!(window.focused(cx).as_ref(), Some(&reset_focus));
            });

            press(&mut window, "shift-tab")?;
            window.update(|window, cx| {
                assert_eq!(window.focused(cx).as_ref(), Some(&toggle_focus));
            });
            for (key, running, calls) in [("space", true, 5), ("enter", false, 6)] {
                press(&mut window, key)?;
                root.update(&mut app, |state, _, _| assert_eq!(state.running, running))?;
                assert_eq!(FACTORY_CALLS.get(), calls);
                window.update(|window, cx| {
                    assert_eq!(window.focused(cx).as_ref(), Some(&toggle_focus));
                });
            }
            app.quit();
        }
        Ok(())
    }

    #[test]
    fn completed_countdown_ignores_disabled_pointer_toggle_and_reset_reenables_start()
    -> Result<(), Box<dyn std::error::Error>> {
        std::thread_local! {
            static FACTORY_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }
        FACTORY_CALLS.set(0);
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let root = app.add_window(|_, _| {
            ControlledTimer::new(
                |elapsed| {
                    FACTORY_CALLS.set(FACTORY_CALLS.get() + 1);
                    Timer::count_down(Duration::from_secs(30), elapsed)
                },
                Duration::from_secs(40),
            )
        });
        let mut window = gpui::VisualTestContext::from_window(root.into(), &app);
        window.update(|window, cx| window.draw(cx));

        let toggle = window
            .debug_bounds("controlled-timer-toggle")
            .ok_or("completed countdown toggle bounds missing")?;
        window.simulate_click(toggle.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        root.update(&mut app, |state, _, _| {
            assert!(state.running);
            assert!(state.timer.snapshot().elapsed >= Duration::from_secs(40));
            assert!(state.timer.snapshot().finished);
        })?;
        assert_eq!(FACTORY_CALLS.get(), 1);

        let reset = window
            .debug_bounds("controlled-timer-reset")
            .ok_or("reset bounds missing")?;
        window.simulate_click(reset.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        root.update(&mut app, |state, _, _| {
            assert!(!state.running);
            assert_eq!(state.timer.snapshot().elapsed, Duration::ZERO);
            assert_eq!(
                state.timer.snapshot().remaining,
                Some(Duration::from_secs(30))
            );
            assert!(!state.timer.snapshot().finished);
        })?;
        assert_eq!(FACTORY_CALLS.get(), 2);

        let toggle = window
            .debug_bounds("controlled-timer-toggle")
            .ok_or("reset must restore the toggle bounds")?;
        window.simulate_click(toggle.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        root.update(&mut app, |state, _, _| assert!(state.running))?;
        assert_eq!(FACTORY_CALLS.get(), 3);
        app.quit();
        Ok(())
    }
}
