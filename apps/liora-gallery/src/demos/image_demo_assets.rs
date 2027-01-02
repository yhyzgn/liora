use gpui::{App, Window};
use liora_components::Button;

pub(super) const PHOTO: &[u8] = include_bytes!("../../assets/local.jpeg");
pub(super) const LOGO: &[u8] = include_bytes!("../../assets/app-icons/liora-gallery-128.png");
pub(super) const INVALID_IMAGE: &[u8] = b"Invalid image data";

/// Verified fast public HTTPS photography samples used to exercise pooled
/// keep-alive HTTP fetching, L1/L2 caching, and high-resolution preview zoom.
pub(super) const REMOTE_PHOTOS: &[(&str, &str)] = &[
    (
        "雪山全景 (高清)",
        "https://cube.elemecdn.com/6/94/4d3ea53c084bad6931a56d5158a48jpeg.jpeg",
    ),
    (
        "林间小鹿",
        "https://fuss10.elemecdn.com/a/3f/3302e58f9a181d2509f3dc0fa68b0jpeg.jpeg",
    ),
    (
        "草原骏马",
        "https://fuss10.elemecdn.com/1/34/19aa98b1fcb2781c4fba33d850549jpeg.jpeg",
    ),
    (
        "蓝调海岸",
        "https://fuss10.elemecdn.com/0/6f/e35ff375812e6b0020b6b4e8f9583jpeg.jpeg",
    ),
];

// Used by avatar_demo to toggle between an embedded logo and an invalid/remote source.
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
