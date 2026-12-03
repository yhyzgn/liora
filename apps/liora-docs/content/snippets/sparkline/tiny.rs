use gpui::px;
use liora_components::Sparkline;

pub fn sparkline_tiny() -> Sparkline {
    Sparkline::new([0.0, f64::from_bits(2), f64::from_bits(4)])
        .width(px(220.0))
        .height(px(64.0))
        .smooth(false)
        .color(gpui::blue())
}
