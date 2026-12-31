use super::*;
use gpui::{
    Bounds, Global, KeyUpEvent, Keystroke, Pixels, PlatformInput, TestAppContext,
    VisualTestContext, WeakFocusHandle, point, px, size,
};
use liora_components::{AppWindowFrame, WindowFrameMode};
use std::{collections::HashMap, error::Error, io};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const LINKS: [(&str, &str, f32); 4] = [
    ("基础用法", "基础用法内容区域", 400.0),
    ("API", "API 内容区域", 200.0),
    ("Attributes", "Attributes 内容区域", 400.0),
    ("Events", "Events 内容区域", 400.0),
];
const TARGET_OFFSET: f32 = 20.0;
const EPSILON: f32 = 1.0;

#[derive(Default)]
pub(super) struct PaintedTargets(HashMap<&'static str, Bounds<Pixels>>);

impl Global for PaintedTargets {}

pub(super) fn record_target(label: &'static str, bounds: Bounds<Pixels>, cx: &mut App) {
    if let Some(previous) = cx.try_global::<PaintedTargets>() {
        let next = previous
            .0
            .iter()
            .map(|(key, value)| (*key, *value))
            .chain([(label, bounds)])
            .collect();
        cx.set_global(PaintedTargets(next));
    }
}

struct Page(Entity<AnchorDemo>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppWindowFrame::new("Anchor nested keyboard", self.0.clone()).mode(WindowFrameMode::System)
    }
}

struct Harness {
    app: TestAppContext,
    window: VisualTestContext,
    scroll: ScrollHandle,
}

impl Harness {
    fn new() -> TestResult<Self> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.open_window(size(px(1000.0), px(900.0)), |_, cx| {
            Page(cx.new(AnchorDemo::new))
        });
        let demo = handle.update(&mut app, |page, _, _| page.0.clone())?;
        let scroll = demo.read_with(&app, |demo, _| demo.scroll_handle.clone());
        let window = VisualTestContext::from_window(handle.into(), &app);
        let mut harness = Self {
            app,
            window,
            scroll,
        };
        harness.draw();
        harness.window.update(|window, cx| window.focus_next(cx));
        harness.draw();
        Ok(harness)
    }

    fn draw(&mut self) {
        self.window.update(|window, cx| {
            cx.set_global(PaintedTargets::default());
            window.refresh();
            window.draw(cx);
        });
    }

    fn target(&self, index: usize) -> TestResult<Bounds<Pixels>> {
        self.app.read(|cx| {
            cx.global::<PaintedTargets>()
                .0
                .get(LINKS[index].1)
                .copied()
                .ok_or_else(|| io::Error::other("actual target was not painted").into())
        })
    }

    fn release(&mut self, key: &str) -> TestResult {
        self.window.update(|window, cx| -> TestResult {
            let keystroke = Keystroke::parse_with_os(key, cx.platform_info().os)?;
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
            Ok(())
        })?;
        self.draw();
        Ok(())
    }

    // The pinned Window API exposes no public typed a11y tree reader
    // Focus identity and activated target geometry do not prove accessible naming
    fn focus(&mut self, index: usize) -> TestResult<WeakFocusHandle> {
        self.window.update(|window, cx| {
            window
                .focused(cx)
                .map(|focus| focus.downgrade())
                .ok_or_else(|| {
                    io::Error::other(format!("no focus at expected link {}", LINKS[index].0)).into()
                })
        })
    }

    fn traverse(&mut self, key: &str, index: usize) -> TestResult<WeakFocusHandle> {
        self.window.simulate_keystrokes(key);
        self.release(key)?;
        self.focus(index)
    }

    fn assert_no_navigation(&mut self, index: usize) -> TestResult {
        let offset = self.scroll.offset();
        let bounds = self.target(index)?;
        let focus = self.focus(index)?;
        self.release("enter")?;
        assert_eq!(self.scroll.offset(), offset, "unarmed Enter release");
        for key in [
            "space",
            "ctrl-enter",
            "alt-enter",
            "shift-enter",
            "cmd-enter",
            "fn-enter",
        ] {
            self.window.simulate_keystrokes(key);
            self.draw();
            assert_eq!(self.scroll.offset(), offset, "{key} down navigated");
            self.release(key)?;
            assert_eq!(self.scroll.offset(), offset, "{key} up navigated");
            assert_eq!(self.target(index)?, bounds, "{key} moved the target");
            assert_eq!(self.focus(index)?, focus, "{key} changed focus");
        }
        Ok(())
    }

    fn activate(&mut self, index: usize) -> TestResult {
        self.scroll.set_offset(point(px(0.0), px(-37.0)));
        self.draw();
        assert_eq!(self.scroll.offset().y, px(-37.0));
        self.assert_no_navigation(index)?;
        let focus = self.focus(index)?;
        let before = self.target(index)?;
        let offset = self.scroll.offset();
        let viewport = self.scroll.bounds();
        let jump = offset.y + viewport.top() + px(TARGET_OFFSET) - before.top();
        let expected = jump.clamp(-self.scroll.max_offset().y, px(0.0));
        assert!(
            (expected - offset.y).abs() > px(EPSILON),
            "target already aligned"
        );
        let all_before = (0..LINKS.len())
            .map(|i| self.target(i))
            .collect::<TestResult<Vec<_>>>()?;
        self.window.simulate_event(gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        });
        self.draw();
        assert_eq!(self.scroll.offset(), offset, "Enter down must not navigate");
        assert_eq!(
            self.target(index)?,
            before,
            "Enter down moved target geometry"
        );
        self.release("enter")?;
        assert!((self.scroll.offset().y - expected).abs() <= px(EPSILON));
        assert_eq!(self.scroll.bounds(), viewport);
        let after = self.target(index)?;
        let aligned_top = if index == 0 {
            viewport.top()
        } else {
            viewport.top() + px(TARGET_OFFSET)
        };
        assert!(
            (after.top() - aligned_top).abs() <= px(EPSILON),
            "wrong target alignment"
        );
        for (i, previous) in all_before.iter().enumerate() {
            let current = self.target(i)?;
            assert_eq!(current.size.height, px(LINKS[i].2));
            assert!((current.top() - previous.top() - (expected - offset.y)).abs() <= px(EPSILON));
            if i != index {
                assert!((current.top() - after.top()).abs() > px(TARGET_OFFSET));
            }
        }
        assert_eq!(
            self.focus(index)?,
            focus,
            "activation changed focus identity"
        );
        Ok(())
    }
}

#[test]
fn real_nested_anchor_tab_order_and_paired_enter_targets() -> TestResult {
    let mut harness = Harness::new()?;
    let mut identities = Vec::new();
    for index in 0..LINKS.len() {
        let identity = if index == 0 {
            harness.focus(index)?
        } else {
            harness.traverse("tab", index)?
        };
        assert!(
            !identities.contains(&identity),
            "nested links share focus identity"
        );
        identities.push(identity);
        harness.activate(index)?;
    }
    for index in (0..LINKS.len() - 1).rev() {
        assert_eq!(harness.traverse("shift-tab", index)?, identities[index]);
        harness.activate(index)?;
    }
    harness.app.quit();
    Ok(())
}
