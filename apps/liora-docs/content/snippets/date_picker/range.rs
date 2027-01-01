//! Date range selection across a year boundary.
//! Only a complete interval is ready to save in the host application.

use liora_components::{DatePicker, DateValue};

pub fn date_range_picker() -> DatePicker {
    DatePicker::new()
        .id("docs-date-picker-range")
        .date_range()
        .range(
            DateValue::new(2026, 12, 29).expect("valid start"),
            DateValue::new(2027, 1, 2).expect("valid end"),
        )
        .width_lg()
        .on_range_change(|start, end, _, _| {
            if let (Some(start), Some(end)) = (start, end) {
                // Replace this with the host's save operation for the ordered interval.
                let _complete_range = (start, end);
            }
        })
}
