//! Host-supplied candidates and find events in the Composer companion section.
//! An editable document demonstrates search result ownership and focus restoration.

use gpui::{
    App, Context, Entity, Focusable, Render, SharedString, Subscription, Task, Window, prelude::*,
};
use liora_components::{
    Button, CandidateBar, CandidateBarEvent, CandidateItem, FindBar, FindBarEvent, Input, Space,
    Text,
};

use std::{ops::Range, time::Duration};

fn companions(cx: &mut App) -> Entity<CompanionDemo> {
    cx.new(CompanionDemo::new)
}

struct CompanionDemo {
    candidates: Entity<CandidateBar>,
    find: Entity<FindBar>,
    candidate_status: String,
    editor: Entity<Input>,
    document: SharedString,
    find_visible: bool,
    restore_editor_focus: bool,
    search: Option<Task<()>>,
    matches: Vec<Range<usize>>,
    current_match: usize,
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
        // Keep the sample editor alive so closing find restores its exact selection.
        let editor = cx
            .new(|cx| Input::new("Design brief\nReview the draft\nDesign tokens", cx).min_rows(3));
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
        let find_subscription = cx.subscribe(&find, |this, _, event, cx| match event {
            FindBarEvent::QueryChanged { query } => this.search(query.clone(), cx),
            FindBarEvent::Previous => this.navigate(false, cx),
            FindBarEvent::Next => this.navigate(true, cx),
            FindBarEvent::Closed => {
                this.find_visible = false;
                this.restore_editor_focus = true;
                this.search.take();
                cx.notify();
            }
        });
        let document_subscription = cx.observe(&editor, |this, _, cx| {
            // Cursor and blink notifications also arrive here, so compare the document snapshot.
            let document = this.editor.read(cx).value();
            if this.document != document {
                this.document = document;
                if this.find_visible {
                    this.search(this.find.read(cx).query(cx), cx);
                }
            }
        });
        let document = editor.read(cx).value();
        Self {
            candidates,
            find,
            candidate_status: "No candidate event".into(),
            editor,
            document,
            find_visible: true,
            restore_editor_focus: false,
            search: None,
            matches: Vec::new(),
            current_match: 0,
            _subscriptions: vec![
                candidate_subscription,
                find_subscription,
                document_subscription,
            ],
        }
    }

    fn search(&mut self, query: SharedString, cx: &mut Context<Self>) {
        // Replacing the owned task cancels pending work when the query or document changes.
        self.search.take();
        self.matches.clear();
        self.current_match = 0;
        self.find.update(cx, |bar, cx| {
            bar.set_match_status(if query.is_empty() { "" } else { "Searching…" }, cx);
        });
        cx.notify();
        if !self.find_visible || query.is_empty() {
            return;
        }
        let document = self.document.clone();
        let timer = cx.background_executor().timer(Duration::from_millis(120));
        self.search = Some(cx.spawn(async move |this, cx| {
            timer.await;
            // This local sample uses ASCII folding, which preserves the UTF-8 byte offsets.
            let needle = query.to_ascii_lowercase();
            let matches = document
                .to_ascii_lowercase()
                .match_indices(&needle)
                .map(|(start, found)| start..start + found.len())
                .collect();
            let _ = this.update(cx, |demo, cx| {
                if demo.find_visible
                    && demo.find.read(cx).query(cx) == query
                    && demo.document == document
                {
                    demo.matches = matches;
                    demo.show_match(cx);
                }
            });
        }));
    }

    fn navigate(&mut self, forward: bool, cx: &mut Context<Self>) {
        // Pending and empty queries cannot navigate the stale result set.
        let count = self.matches.len();
        if count == 0 {
            return;
        }
        self.current_match = if forward {
            (self.current_match + 1) % count
        } else {
            (self.current_match + count - 1) % count
        };
        self.show_match(cx);
    }

    fn show_match(&self, cx: &mut Context<Self>) {
        let status = if self.matches.is_empty() {
            "No results".into()
        } else {
            format!("{} of {}", self.current_match + 1, self.matches.len())
        };
        self.find
            .update(cx, |bar, cx| bar.set_match_status(status, cx));
        cx.notify();
    }

    fn match_preview(&self) -> String {
        // Preview the active line independently of the editor's caret and selection.
        let Some(range) = self.matches.get(self.current_match) else {
            return String::new();
        };
        let line = self.document[..range.start]
            .bytes()
            .filter(|&b| b == b'\n')
            .count()
            + 1;
        let start = self.document[..range.start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end = self.document[range.end..]
            .find('\n')
            .map_or(self.document.len(), |index| range.end + index);
        format!("Line {line}: {}", &self.document[start..end])
    }
}

impl Render for CompanionDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.restore_editor_focus) {
            let focus = self.editor.read(cx).focus_handle(cx);
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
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
            .child(Text::new("Editable document"))
            .child(self.editor.clone())
            .child(
                Button::new("Open find").on_click(cx.listener(|this, _, window, cx| {
                    if !this.find_visible {
                        this.find_visible = true;
                        this.search(this.find.read(cx).query(cx), cx);
                    }
                    this.find.update(cx, |bar, cx| bar.focus(window, cx));
                    cx.notify();
                })),
            )
            .when(self.find_visible, |space| {
                space
                    .child(self.find.clone())
                    .child(Text::new(self.match_preview()))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::VisualTestContext;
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
    fn find_replaces_pending_results_and_restores_the_editor(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        let demo = cx.new(CompanionDemo::new);
        let (find, editor) = cx.update(|cx| {
            let demo = demo.read(cx);
            (demo.find.clone(), demo.editor.clone())
        });
        let query_focus = cx.update(|cx| find.read(cx).focus_handle(cx));
        let editor_focus = cx.update(|cx| editor.read(cx).focus_handle(cx));
        let handle = cx.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&query_focus, cx);
        });
        let state = |cx: &mut gpui::TestAppContext| {
            cx.update(|cx| {
                let demo = demo.read(cx);
                (demo.matches.len(), demo.current_match, demo.match_preview())
            })
        };
        let settle = |cx: &mut gpui::TestAppContext| {
            cx.run_until_parked();
            cx.advance_clock(Duration::from_millis(120));
        };
        let set_query = |cx: &mut gpui::TestAppContext, query: &str| {
            cx.update(|cx| find.update(cx, |bar, cx| bar.set_query(query, cx)));
        };

        // The failed query is replaced before its timer expires.
        set_query(cx, "missing");
        cx.run_until_parked();
        cx.advance_clock(Duration::from_millis(60));
        set_query(cx, "DESIGN");
        cx.advance_clock(Duration::from_millis(60));
        assert_eq!(state(cx), (0, 0, String::new()));
        settle(cx);
        assert_eq!(state(cx), (2, 0, "Line 1: Design brief".into()));
        key(&mut window, "enter");
        assert_eq!(state(cx), (2, 1, "Line 3: Design tokens".into()));
        key(&mut window, "shift-enter");
        assert_eq!(state(cx), (2, 0, "Line 1: Design brief".into()));

        set_query(cx, "missing");
        settle(cx);
        key(&mut window, "enter");
        assert_eq!(state(cx), (0, 0, String::new()));
        set_query(cx, "brief");
        cx.update(|cx| editor.update(cx, |editor, cx| editor.set_selection(0..6, cx)));
        key(&mut window, "escape");
        settle(cx);
        assert!(!cx.update(|cx| demo.read(cx).find_visible));
        assert_eq!(state(cx), (0, 0, String::new()));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(editor_focus)
        );
        assert_eq!(cx.update(|cx| editor.read(cx).selected_range()), 0..6);
        key(&mut window, "x");
        assert!(
            cx.update(|cx| editor.read(cx).value())
                .starts_with("x brief")
        );

        // Tab reaches Open find from the editor. Reopening uses the latest document.
        key(&mut window, "tab");
        key(&mut window, "enter");
        settle(cx);
        assert!(cx.update(|cx| demo.read(cx).find_visible));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(query_focus)
        );
        assert_eq!(state(cx), (1, 0, "Line 1: x brief".into()));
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
