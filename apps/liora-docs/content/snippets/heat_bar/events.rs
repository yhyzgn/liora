use gpui::{IntoElement, rgb};
use liora_components::{HeatBar, HeatBarColorRange, HeatBarItem, HeatBarLegend};

pub fn heat_bar_events() -> impl IntoElement {
    let items = (0..48)
        .map(|index| {
            let value = ((index * 7 + 3) % 11) as f64;
            HeatBarItem::new(format!("t{index}"), value, rgb(0x93c5fd).into())
        })
        .collect::<Vec<_>>();
    // Match the first inclusive range at both shared boundaries.
    let errors = items.iter().filter(|item| item.value > 7.).count();
    let warnings = items
        .iter()
        .filter(|item| item.value > 3. && item.value <= 7.)
        .count();

    HeatBar::new(items)
        .legends([
            HeatBarLegend::new("错误", errors, rgb(0xef4444).into()),
            HeatBarLegend::new("警告", warnings, rgb(0xf59e0b).into()),
        ])
        .color_ranges([
            HeatBarColorRange::new(0.0, 3.0, rgb(0x93c5fd).into()),
            HeatBarColorRange::new(3.0, 7.0, rgb(0xf59e0b).into()),
            HeatBarColorRange::above(7.0, rgb(0xef4444).into()),
        ])
        .max_value(10.0)
        .x_labels(["00:00", "06:00", "12:00", "18:00", "24:00"])
}
