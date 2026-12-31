//! Exercise the native focus chain with the same frame that handles Tab in Gallery.
//! Keyboard clicks need a key release, while the switch changes on key-down.

use super::*;
use gpui::{
    EntityInputHandler, KeyUpEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext,
};
use liora_components::AppWindowFrame;
use liora_core::{ThemeMode, apply_theme_mode};

struct Surface(Entity<Preferences>);

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new("Preferences", self.0.clone())
    }
}

fn press(window: &mut VisualTestContext, key: &str) -> Result<(), Box<dyn std::error::Error>> {
    let keystroke = window.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os))?;
    window.simulate_keystrokes(key);
    window.update(|window, cx| {
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
        window.draw(cx).clear(cx);
    });
    Ok(())
}

#[test]
fn preferences_keyboard_keeps_independent_drafts_and_focus_across_themes()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let demo = app.new(Preferences::new);
    let handle = app.add_window(|_, _| Surface(demo.clone()));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let (personal, team, name, sync) = window.update(|window, cx| {
        let [personal, team] = &demo.read(cx).workspaces;
        let controls = (
            personal.focus.clone(),
            team.focus.clone(),
            team.name.clone(),
            team.sync.clone(),
        );
        window.focus(&controls.0, cx);
        window.draw(cx).clear(cx);
        controls
    });

    for (mode, draft) in [(ThemeMode::Light, "白天"), (ThemeMode::Dark, "夜间")] {
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            assert!(team.is_focused(window));
            assert_eq!(demo.read(cx).active, 0);
        });
        press(&mut window, "space")?;
        window.update(|window, cx| {
            assert_eq!(demo.read(cx).active, 1);
            assert!(team.is_focused(window));
        });
        window.simulate_keystrokes("tab");
        window.update(|window, cx| {
            apply_theme_mode(window, cx, mode);
            window.draw(cx).clear(cx);
            assert!(name.focus_handle(cx).is_focused(window));
        });
        window.simulate_keystrokes("end shift-home");
        window.simulate_input(draft);
        window.simulate_keystrokes("shift-tab up");
        window.update(|window, cx| {
            assert!(personal.is_focused(window));
            let state = demo.read(cx);
            assert_eq!(state.active, 0);
            assert_eq!(
                state.workspaces[0].name.read(cx).value().as_ref(),
                "我的笔记"
            );
            assert_ne!(state.workspaces[1].saved_name.as_ref(), draft);
        });
        window.simulate_keystrokes("down tab tab");
        let initial = window.update(|window, cx| {
            assert!(sync.focus_handle(cx).is_focused(window));
            assert_eq!(name.read(cx).value().as_ref(), draft);
            sync.read(cx).checked()
        });
        for step in 1..=10 {
            press(&mut window, "space")?;
            window.update(|window, cx| {
                assert_eq!(sync.read(cx).checked(), initial ^ (step % 2 == 1));
                assert!(sync.focus_handle(cx).is_focused(window));
            });
        }
        press(&mut window, "enter")?;
        window.simulate_keystrokes("tab");
        let button = window
            .update(|window, cx| window.focused(cx))
            .ok_or("missing save focus")?;
        press(&mut window, "space")?;
        window.update(|window, cx| {
            let workspace = &demo.read(cx).workspaces[1];
            assert!(button.is_focused(window));
            assert_eq!(workspace.saved_name.as_ref(), draft);
            assert_eq!(workspace.saved_sync, !initial);
        });
        window.simulate_keystrokes("shift-tab shift-tab shift-tab shift-tab");
        press(&mut window, "enter")?;
        window.update(|window, cx| {
            assert_eq!(demo.read(cx).active, 0);
            assert!(personal.is_focused(window));
        });
    }
    app.quit();
    Ok(())
}

#[test]
fn preferences_submit_protects_preedit_and_trims_only_committed_text()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(liora_components::init_liora);
    let demo = app.new(Preferences::new);
    let handle = app.add_window(|_, _| Surface(demo.clone()));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let name = window.update(|window, cx| {
        let name = demo.read(cx).workspaces[0].name.clone();
        window.focus(&name.focus_handle(cx), cx);
        window.draw(cx).clear(cx);
        name.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(Some(0..4), "zhong", None, window, cx);
        });
        name
    });
    press(&mut window, "enter")?;
    window.simulate_keystrokes("tab");
    for _ in 0..10 {
        press(&mut window, "space")?;
    }
    window.simulate_keystrokes("shift-tab");
    window.update(|window, cx| {
        assert!(name.focus_handle(cx).is_focused(window));
        assert!(name.read(cx).is_composing());
        assert_eq!(demo.read(cx).workspaces[0].saved_name.as_ref(), "我的笔记");
        name.update(cx, |input, cx| {
            input.replace_text_in_range(None, " 中文 ", window, cx)
        });
    });
    press(&mut window, "enter")?;
    window.update(|window, cx| {
        assert!(name.focus_handle(cx).is_focused(window));
        assert_eq!(name.read(cx).value().as_ref(), "中文");
        assert_eq!(demo.read(cx).workspaces[0].saved_name.as_ref(), "中文");
    });
    // A rejected save must return to the field without overwriting the last snapshot.
    window.simulate_keystrokes("end shift-home backspace tab tab");
    press(&mut window, "enter")?;
    window.update(|window, cx| {
        assert!(name.focus_handle(cx).is_focused(window));
        assert!(name.read(cx).value().is_empty());
        assert_eq!(demo.read(cx).workspaces[0].saved_name.as_ref(), "中文");
    });
    app.quit();
    Ok(())
}
