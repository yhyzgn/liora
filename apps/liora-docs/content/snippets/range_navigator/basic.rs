//! RangeNavigator timeline waveform brush example.

use gpui::{AppContext, Context, Entity, IntoElement, Render, Window, rgb};
use liora_components::RangeNavigator;

struct RangeNavigatorBasic {
    navigator: Entity<RangeNavigator>,
}

impl RangeNavigatorBasic {
    fn new(cx: &mut Context<Self>) -> Self {
        let navigator = cx.new(|cx| {
            RangeNavigator::new(
                [14.0, 18.0, 62.0, 22.0, 15.0, 84.0, 28.0, 19.0, 52.0, 16.0],
                cx,
            )
            .id("docs-range-navigator-basic")
            .labels("Nov 9", "Nov 12")
            .range(0.15, 0.85)
            .color(rgb(0x38bdf8).into())
        });
        Self { navigator }
    }
}

impl Render for RangeNavigatorBasic {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.navigator.clone()
    }
}
