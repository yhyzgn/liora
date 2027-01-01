use gpui::{
    AnyView, App, Context, Entity, Focusable, Render, SharedString, Subscription, Task, Window,
    prelude::*,
};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    Button, CandidateBar, CandidateBarEvent, CandidateItem, Card, Composer, ComposerAttachment,
    ComposerCandidate, ComposerEvent, ComposerReference, FindBar, FindBarEvent, Input, Space, Text,
};
use std::{ops::Range, time::Duration};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let composer = cx.new(Composer::new);
        composer.update(cx, |composer, cx| {
            composer.set_candidates(
                vec![
                    ComposerCandidate::Reference(ComposerReference::new("docs", "Documentation")),
                    ComposerCandidate::Reference(ComposerReference::new("design", "Design notes")),
                    ComposerCandidate::Command {
                        id: "summarize".into(),
                        label: "summarize".into(),
                        text: "/summarize ".into(),
                    },
                ],
                cx,
            );
        });
        let subscription =
            cx.subscribe(&composer, |this: &mut ComposerDemo, composer, event, cx| {
                match event {
                    ComposerEvent::Send(draft) => {
                        this.status = format!(
                            "Host received: {} ({} references, {} attachments)",
                            draft.text,
                            draft.references.len(),
                            draft.attachments.len()
                        );
                        composer.update(cx, |composer, cx| composer.set_busy(true, cx));
                    }
                    ComposerEvent::Stop => {
                        this.status = "Host received Stop; next draft is preserved".into();
                        composer.update(cx, |composer, cx| composer.set_busy(false, cx));
                    }
                    ComposerEvent::Paste(item) => {
                        this.status = format!(
                            "Host received {} native clipboard entries",
                            item.entries().len()
                        );
                    }
                    ComposerEvent::DraftChanged(_) => {}
                }
                cx.notify();
            });
        ComposerDemo {
            composer,
            status: "No request is executed by this demo".into(),
            companions: cx.new(CompanionDemo::new),
            _subscription: subscription,
        }
    })
    .into()
}
struct ComposerDemo {
    composer: Entity<Composer>,
    status: String,
    companions: Entity<CompanionDemo>,
    _subscription: Subscription,
}
impl Render for ComposerDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page("Composer 草稿编辑", "原生 Input、结构化引用/附件与宿主发送/停止事件。",
            Space::new().vertical().gap_lg()
                .child(section("Draft", "Enter 发送；Shift-Enter 换行；@ 与 / 支持方向键和 Enter。发送后可继续编辑下一条草稿。",
                    Card::new(self.composer.clone())))
                .child(Button::new("Host: attach design.txt").on_click(cx.listener(|this, _, _, cx| {
                    this.composer.update(cx, |composer, cx| composer.add_attachment(
                        ComposerAttachment::new("design-file", "design.txt"), cx));
                })))
                .child(Button::new("Host: complete request").on_click(cx.listener(|this, _, _, cx| {
                    this.composer.update(cx, |composer, cx| composer.set_busy(false, cx));
                    this.status = "Host completed request; draft preserved".into();
                    cx.notify();
                })))
                .child(Text::new(self.status.clone()))
                .child(section("CandidateBar + FindBar", "Explore host-provided candidates and find matches in an editable sample.", self.companions.clone())))
    }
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
    use std::{cell::RefCell, rc::Rc};

    fn key(window: &mut VisualTestContext, key: &str) -> Result<(), String> {
        let keystroke = window
            .update(|_, cx| gpui::Keystroke::parse_with_os(key, cx.platform_info().os))
            .map_err(|error| error.to_string())?;
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::ModifiersChanged(gpui::ModifiersChangedEvent {
                    modifiers: keystroke.modifiers,
                    ..Default::default()
                }),
                cx,
            );
            window.dispatch_keystroke(keystroke.clone(), cx);
        });
        window.run_until_parked();
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
        Ok(())
    }

    struct Surface(Entity<CompanionDemo>);
    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            liora_components::AppWindowFrame::new("Composer", self.0.clone())
        }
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
        assert_eq!(key(&mut window, "enter"), Ok(()));
        assert_eq!(state(cx), (2, 1, "Line 3: Design tokens".into()));
        assert_eq!(key(&mut window, "shift-enter"), Ok(()));
        assert_eq!(state(cx), (2, 0, "Line 1: Design brief".into()));

        set_query(cx, "missing");
        settle(cx);
        assert_eq!(key(&mut window, "enter"), Ok(()));
        assert_eq!(state(cx), (0, 0, String::new()));
        set_query(cx, "brief");
        cx.update(|cx| editor.update(cx, |editor, cx| editor.set_selection(0..6, cx)));
        assert_eq!(key(&mut window, "escape"), Ok(()));
        settle(cx);
        assert!(!cx.update(|cx| demo.read(cx).find_visible));
        assert_eq!(state(cx), (0, 0, String::new()));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(editor_focus)
        );
        assert_eq!(cx.update(|cx| editor.read(cx).selected_range()), 0..6);
        assert_eq!(key(&mut window, "x"), Ok(()));
        assert!(
            cx.update(|cx| editor.read(cx).value())
                .starts_with("x brief")
        );

        // Tab reaches Open find from the editor. Reopening uses the latest document.
        assert_eq!(key(&mut window, "tab"), Ok(()));
        assert_eq!(key(&mut window, "enter"), Ok(()));
        settle(cx);
        assert!(cx.update(|cx| demo.read(cx).find_visible));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(query_focus)
        );
        assert_eq!(state(cx), (1, 0, "Line 1: x brief".into()));
    }

    #[gpui::test]
    fn gallery_candidate_bar_tab_routes_actual_companion_callbacks(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        let demo = cx.new(CompanionDemo::new);
        let handle = cx.add_window(|_, _| Surface(demo.clone()));
        let candidates = cx.update(|cx| demo.read(cx).candidates.clone());
        let root = cx.update(|cx| candidates.read(cx).focus_handle(cx));
        let events = Rc::new(RefCell::new(Vec::new()));
        let subscription = cx.update(|cx| {
            cx.subscribe(&candidates, {
                let events = events.clone();
                move |_, event, _| events.borrow_mut().push(event.clone())
            })
        });
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&root, cx);
        });
        assert_eq!(key(&mut window, "shift-tab"), Ok(()));
        assert_ne!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        assert_eq!(key(&mut window, "tab"), Ok(()));
        assert_eq!(
            window.update(|window, cx| window.focused(cx)),
            Some(root.clone())
        );
        assert_eq!(
            cx.update(|cx| demo.read(cx).candidate_status.clone()),
            "No candidate event"
        );
        for (prefix, expected) in [("", "Literal: design"), ("tab", "Selected 1: Design brief")] {
            if !prefix.is_empty() {
                assert_eq!(key(&mut window, prefix), Ok(()));
                assert_ne!(
                    window.update(|window, cx| window.focused(cx)),
                    Some(root.clone())
                );
            }
            assert_eq!(key(&mut window, "enter"), Ok(()));
            assert_eq!(
                cx.update(|cx| demo.read(cx).candidate_status.clone()),
                expected
            );
        }
        assert_eq!(
            &*events.borrow(),
            &[
                CandidateBarEvent::CommittedLiteral {
                    composition: "design".into()
                },
                CandidateBarEvent::Selected {
                    index: 0,
                    value: "Design brief".into()
                },
            ]
        );
        drop(subscription);
    }
}
