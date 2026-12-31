//! Host-supplied candidates and find events, matching the live Composer companion section.

use gpui::{App, Context, Entity, Render, Subscription, Window, prelude::*};
use liora_components::{
    Button, CandidateBar, CandidateBarEvent, CandidateItem, FindBar, FindBarEvent, Space, Text,
};

fn companions(cx: &mut App) -> Entity<CompanionDemo> {
    cx.new(CompanionDemo::new)
}

struct CompanionDemo {
    candidates: Entity<CandidateBar>,
    find: Entity<FindBar>,
    candidate_status: String,
    find_status: String,
    find_visible: bool,
    restore_candidate_focus: bool,
    _subscriptions: Vec<Subscription>,
}

impl CompanionDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let candidates = cx.new(CandidateBar::new);
        candidates.update(cx, |bar, cx| {
            bar.set_composition("design", cx);
            bar.page_size(3, cx);
            bar.set_items(
                [
                    "Design brief",
                    "Design review",
                    "Design tokens",
                    "Design system",
                    "Design notes",
                ]
                .into_iter()
                .map(CandidateItem::new)
                .collect(),
                cx,
            );
        });
        let find = cx.new(FindBar::new);
        let candidate_subscription = cx.subscribe(&candidates, |this, _, event, cx| {
            this.candidate_status = match event {
                CandidateBarEvent::Selected { index, value } => {
                    format!("Selected {}: {}", index + 1, value)
                }
                CandidateBarEvent::CommittedLiteral { composition } => {
                    format!("Literal: {composition}")
                }
                CandidateBarEvent::Cancelled => "Candidates cancelled".into(),
                CandidateBarEvent::PageChanged { page } => format!("Candidate page: {}", page + 1),
            };
            cx.notify();
        });
        let find_subscription = cx.subscribe(&find, |this, _, event, cx| {
            this.find_status = match event {
                FindBarEvent::QueryChanged { query } => format!("Find query: {query}"),
                FindBarEvent::Previous => "Find previous requested".into(),
                FindBarEvent::Next => "Find next requested".into(),
                FindBarEvent::Closed => {
                    this.find_visible = false;
                    this.restore_candidate_focus = true;
                    "Find closed".into()
                }
            };
            cx.notify();
        });
        Self {
            candidates,
            find,
            candidate_status: "No candidate event".into(),
            find_status: "No find event".into(),
            find_visible: true,
            restore_candidate_focus: false,
            _subscriptions: vec![candidate_subscription, find_subscription],
        }
    }
}

impl Render for CompanionDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.restore_candidate_focus) {
            self.candidates.update(cx, |bar, cx| bar.focus(window, cx));
        }
        Space::new()
            .vertical()
            .gap_sm()
            .child(
                Button::new("Focus candidates").on_click(cx.listener(|this, _, window, cx| {
                    this.candidates.update(cx, |bar, cx| bar.focus(window, cx));
                })),
            )
            .child(self.candidates.clone())
            .child(Text::new(self.candidate_status.clone()))
            .child(
                Button::new("Open find").on_click(cx.listener(|this, _, window, cx| {
                    this.find_visible = true;
                    this.find.update(cx, |bar, cx| bar.focus(window, cx));
                    cx.notify();
                })),
            )
            .when(self.find_visible, |space| space.child(self.find.clone()))
            .child(Text::new(self.find_status.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Focusable, VisualTestContext};
    use liora_components::AppWindowFrame;

    struct Surface(Entity<CompanionDemo>);

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            AppWindowFrame::new("Docs Composer candidates", self.0.clone())
        }
    }

    fn key(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
        });
    }

    #[gpui::test]
    fn docs_find_query_navigation_and_close_reopen_reach_host_callbacks(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(liora_components::init_liora);
        let demo = cx.update(companions);
        let find = cx.update(|cx| demo.read(cx).find.clone());
        let query_focus = cx.update(|cx| find.read(cx).focus_handle(cx));
        let candidate_focus = cx.update(|cx| demo.read(cx).candidates.read(cx).focus_handle(cx));
        let handle = cx.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&query_focus, cx);
        });
        key(&mut window, "shift-tab");
        let reopen_focus = window.update(|window, cx| window.focused(cx)).unwrap();
        assert_ne!(reopen_focus, query_focus);
        key(&mut window, "tab");
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(query_focus.clone())
        );
        key(&mut window, "n");
        assert_eq!(
            cx.update(|cx| demo.read(cx).find_status.clone()),
            "Find query: n"
        );
        key(&mut window, "enter");
        assert_eq!(
            cx.update(|cx| demo.read(cx).find_status.clone()),
            "Find next requested"
        );
        key(&mut window, "shift-enter");
        assert_eq!(
            cx.update(|cx| demo.read(cx).find_status.clone()),
            "Find previous requested"
        );
        key(&mut window, "escape");
        assert!(!cx.update(|cx| demo.read(cx).find_visible));
        assert_eq!(
            cx.update(|cx| demo.read(cx).find_status.clone()),
            "Find closed"
        );
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(candidate_focus)
        );

        window.update(|window, cx| window.focus(&reopen_focus, cx));
        key(&mut window, "enter");
        assert!(cx.update(|cx| demo.read(cx).find_visible));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(query_focus)
        );
        assert_eq!(cx.update(|cx| find.read(cx).query(cx)).as_ref(), "n");
        key(&mut window, "enter");
        assert_eq!(
            cx.update(|cx| demo.read(cx).find_status.clone()),
            "Find next requested"
        );
    }

    #[gpui::test]
    fn docs_composer_candidate_bar_is_tab_reachable_and_commits_through_callbacks(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(liora_components::init_liora);
        let demo = cx.update(companions);
        let candidates = cx.update(|cx| demo.read(cx).candidates.clone());
        let root = cx.update(|cx| candidates.read(cx).focus_handle(cx));
        let handle = cx.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), cx);

        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&root, cx);
        });
        key(&mut window, "shift-tab");
        assert_ne!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        key(&mut window, "tab");
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        key(&mut window, "enter");
        assert_eq!(
            cx.update(|cx| demo.read(cx).candidate_status.clone()),
            "Literal: design"
        );

        key(&mut window, "tab");
        let child = window.update(|window, cx| window.focused(cx)).unwrap();
        assert_ne!(child, root);
        key(&mut window, "shift-tab");
        assert_eq!(window.update(|window, cx| window.focused(cx)), Some(root));
        key(&mut window, "tab");
        key(&mut window, "enter");
        assert_eq!(
            cx.update(|cx| demo.read(cx).candidate_status.clone()),
            "Selected 1: Design brief"
        );
    }
}
