use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Window, px, rgb};
use liora_components::{
    Button, LineChart, LineChartStream, LineChartStreamCurve, LineChartStreamSeries,
    RangeNavigator, Space, Text, Title,
};

const HISTORY_SAMPLES: &[f64] = &[
    14.0, 16.0, 15.0, 22.0, 18.0, 15.0, 38.0, 16.0, 14.0, 13.0, 16.0, 19.0, 17.0, 15.0, 44.0, 18.0,
    16.0, 88.0, 74.0, 24.0, 21.0, 19.0, 17.0, 15.0, 14.0, 16.0, 18.0, 22.0, 19.0, 15.0, 14.0, 16.0,
    56.0, 24.0, 18.0, 16.0, 19.0, 22.0, 25.0, 21.0, 78.0, 82.0, 46.0, 20.0, 16.0, 14.0, 15.0, 17.0,
    16.0, 62.0, 22.0, 17.0, 15.0, 18.0, 44.0, 21.0, 16.0, 14.0, 15.0, 17.0,
];

pub fn render(cx: &mut App) -> Entity<RangeNavigatorDemo> {
    cx.new(RangeNavigatorDemo::new)
}

pub struct RangeNavigatorDemo {
    detail: Entity<LineChartStream>,
    navigator: Entity<RangeNavigator>,
    range: (f32, f32),
}

impl RangeNavigatorDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let initial = (0.15_f32, 0.85_f32);
        let detail = cx.new(|cx| {
            let slice = slice_range(HISTORY_SAMPLES, initial.0, initial.1);
            LineChart::stream(slice.len().max(2), cx)
                .id("gallery-range-nav-detail")
                .title("CPU History Window")
                .unit("%")
                .curve(LineChartStreamCurve::Step)
                .y_domain(0.0, 100.0)
                .height(px(150.0))
                .series(
                    LineChartStreamSeries::new("CPU")
                        .color(rgb(0x38bdf8).into())
                        .samples(slice.iter().copied()),
                )
        });

        let demo_weak = cx.weak_entity();
        let navigator = cx.new(|cx| {
            RangeNavigator::new(HISTORY_SAMPLES.iter().copied(), cx)
                .id("gallery-range-nav")
                .labels("11月9日", "11月12日")
                .range(initial.0, initial.1)
                .color(rgb(0x38bdf8).into())
                .on_change(move |start, end, _window, cx| {
                    if let Some(demo) = demo_weak.upgrade() {
                        demo.update(cx, |this, cx| this.apply_range(start, end, cx));
                    }
                })
        });

        Self {
            detail,
            navigator,
            range: initial,
        }
    }

    fn apply_range(&mut self, start: f32, end: f32, cx: &mut Context<Self>) {
        self.range = (start, end);
        let slice = slice_range(HISTORY_SAMPLES, start, end);
        self.detail = cx.new(|cx| {
            LineChart::stream(slice.len().max(2), cx)
                .id("gallery-range-nav-detail")
                .title("CPU History Window")
                .unit("%")
                .curve(LineChartStreamCurve::Step)
                .y_domain(0.0, 100.0)
                .height(px(150.0))
                .series(
                    LineChartStreamSeries::new("CPU")
                        .color(rgb(0x38bdf8).into())
                        .samples(slice.iter().copied()),
                )
        });
        cx.notify();
    }
}

fn slice_range(items: &[f64], start: f32, end: f32) -> &[f64] {
    let len = items.len();
    let lo = ((start * len as f32).floor() as usize).min(len - 1);
    let hi = ((end * len as f32).ceil() as usize).clamp(lo + 1, len);
    &items[lo..hi]
}

impl Render for RangeNavigatorDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (start, end) = self.range;
        let nav = self.navigator.clone();
        let demo = cx.weak_entity();

        Space::new()
            .vertical()
            .gap_lg()
            .child(Title::new("Timeline Waveform Range Navigator").h3())
            .child(
                Text::new(format!(
                    "拖动左右手柄缩放区间、拖动高亮窗平移视口、双击或按 Home 重置。当前窗口：{:.0}% – {:.0}%",
                    start * 100.0,
                    end * 100.0
                ))
                .sm(),
            )
            .child(self.detail.clone())
            .child(self.navigator.clone())
            .child(
                Space::new().gap_sm().child(
                    Button::new("重置为全时段")
                        .id("range-nav-reset-btn")
                        .small()
                        .on_click(move |_, _, cx| {
                            nav.update(cx, |n, cx| n.set_range(0.0, 1.0, cx));
                            if let Some(demo) = demo.upgrade() {
                                demo.update(cx, |this, cx| this.apply_range(0.0, 1.0, cx));
                            }
                        }),
                ),
            )
    }
}
