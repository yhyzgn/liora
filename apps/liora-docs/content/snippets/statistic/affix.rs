//! Statistic prefix and suffix elements

use gpui::IntoElement;
use liora_components::{Space, Statistic, Text};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

pub fn affix_statistics() -> impl IntoElement {
    Space::new().wrap().gap_lg().children(vec![
        Statistic::new("增长率", "12.5").suffix(Icon::new(IconName::TrendingUp)),
        Statistic::new("月活下降", "5.2").suffix(Icon::new(IconName::TrendingDown)),
        Statistic::new("待办事项", "12").prefix(Icon::new(IconName::ListTodo)),
        Statistic::new("Affix order left", "42.5")
            .prefix(Text::new("USD"))
            .icon(IconName::Bell)
            .icon_left()
            .icon_color(gpui::red())
            .suffix(Text::new("/ day")),
        Statistic::new("Affix order right", "42.5")
            .prefix(Text::new("USD"))
            .icon(IconName::Bell)
            .icon_right()
            .icon_color(gpui::red())
            .suffix(Text::new("/ day")),
    ])
}
