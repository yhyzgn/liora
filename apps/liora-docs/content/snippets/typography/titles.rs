use gpui::IntoElement;
use liora_components::{Space, Title};

pub fn title_levels() -> Space {
    Space::new().vertical().gap_sm().children(vec![
        Title::new("h1. Liora UI Title").h1().into_any_element(),
        Title::new("h2. Liora UI Title").h2().into_any_element(),
        Title::new("h3. Liora UI Title").h3().into_any_element(),
        Title::new("h4. Liora UI Title").h4().into_any_element(),
        Title::new("h5. Liora UI Title").h5().into_any_element(),
        Title::new("h6. Liora UI Title").h6().into_any_element(),
    ])
}
