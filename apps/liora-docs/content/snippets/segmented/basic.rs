//! Listen for changes made by the user.
//! Reuse the same entity when restoring the host's preferred interval.

use gpui::{App, Entity};
use liora_components::{Segmented, SegmentedOption, toast_info};

pub fn basic_segmented() -> Segmented {
    Segmented::new(vec![
        SegmentedOption::new("Daily", "daily"),
        SegmentedOption::new("Weekly", "weekly"),
        SegmentedOption::new("Monthly", "monthly"),
        SegmentedOption::new("Quarterly", "quarterly"),
        SegmentedOption::new("Yearly", "yearly"),
    ])
    .id("docs-segmented-basic")
    .on_change(|value, _, _| toast_info!("Selected: {}", value))
}

pub fn reset_interval(group: &Entity<Segmented>, cx: &mut App) {
    // A host reset should not emit the selection toast.
    group.update(cx, |group, cx| group.set_value("daily", cx));
}
