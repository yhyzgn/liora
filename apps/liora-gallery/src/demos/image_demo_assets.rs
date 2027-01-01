use gpui::{App, Window};
use liora_components::Button;

pub(super) const PHOTO: &[u8] = include_bytes!("../../assets/local.jpeg");
pub(super) const LOGO: &[u8] = include_bytes!("../../assets/app-icons/liora-gallery-128.png");
pub(super) const INVALID_IMAGE: &[u8] = b"Invalid image data";
pub(super) const REMOTE_PHOTO: &str =
    "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg";

// Each mounted demo opts in separately. The normal render path never fetches a URL.
pub(super) fn remote_sample(
    window: &mut Window,
    cx: &mut App,
    key: &'static str,
) -> (bool, Button) {
    let state = window.use_keyed_state(key, cx, |_, _| false);
    let remote = *state.read(cx);
    let button = Button::new(if remote {
        "Use embedded image"
    } else {
        "Load remote image"
    })
    .id((key, state.entity_id()))
    .small()
    .on_click(move |_, _, cx| {
        state.update(cx, |remote, cx| {
            *remote = !*remote;
            cx.notify();
        });
    });
    (remote, button)
}
