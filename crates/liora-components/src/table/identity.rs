use gpui::{App, Div, ElementId, SharedString, Window, div};
use std::{
    cell::Cell,
    panic::Location,
    rc::{Rc, Weak},
};

pub(crate) enum TableId {
    Explicit(SharedString),
    Automatic(&'static Location<'static>),
}

impl TableId {
    #[track_caller]
    pub(crate) fn automatic() -> Self {
        Self::Automatic(Location::caller())
    }

    pub(crate) fn resolve(
        self,
        prefix: &'static str,
        window: &mut Window,
        cx: &mut App,
    ) -> (SharedString, Div) {
        match self {
            Self::Explicit(id) => (id, div()),
            Self::Automatic(site) => {
                window.with_global_id(ElementId::CodeLocation(*site), |key, window| {
                    // The arena owns the strong references only for this draw, even without animation frames
                    let slots =
                        window.with_element_state(key, |previous: Option<Weak<Cell<usize>>>, _| {
                            let slots =
                                previous.and_then(|weak| weak.upgrade()).unwrap_or_default();
                            let next = Rc::downgrade(&slots);
                            (slots, next)
                        });
                    let index = slots.get();
                    slots.set(index + 1);
                    let id = liora_core::stable_unique_id(
                        format!("{prefix}-{index}"),
                        prefix,
                        window,
                        cx,
                    );
                    let root = div().on_children_prepainted(move |_, _, _| {
                        let _ = &slots;
                    });
                    (id, root)
                })
            }
        }
    }
}
