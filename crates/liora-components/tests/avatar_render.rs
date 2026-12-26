use gpui::{
    Context, Hsla, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, prelude::*,
    px, rgb,
};
use liora_components::{Avatar, AvatarShape, AvatarSize, init_liora};
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

struct AvatarSurface {
    size: AvatarSize,
    shape: AvatarShape,
    background: Hsla,
}

impl Render for AvatarSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let size = match self.size {
            AvatarSize::Small => px(24.),
            AvatarSize::Default => px(40.),
            AvatarSize::Large => px(56.),
        };
        div().child(
            div().size(size).debug_selector(|| "avatar".into()).child(
                Avatar::new()
                    .size(self.size)
                    .shape(self.shape)
                    .background(self.background),
            ),
        )
    }
}

fn assert_avatar(
    window: &mut VisualTestContext,
    size: f32,
    radius: f32,
    background: Hsla,
    stale_background: Option<Hsla>,
) -> TestResult {
    let (scale, quads) = window.update(|window, cx| {
        window.draw(cx).clear(cx);
        (window.scale_factor(), window.painted_quads())
    });
    let expected_size = gpui::size(px(size).scale(scale), px(size).scale(scale));
    assert!(
        quads.iter().any(|quad| {
            quad.bounds.size == expected_size
                && quad.background.as_solid() == Some(background)
                && quad.corner_radii.top_left == px(radius).scale(scale)
                && quad.corner_radii.top_right == px(radius).scale(scale)
                && quad.corner_radii.bottom_right == px(radius).scale(scale)
                && quad.corner_radii.bottom_left == px(radius).scale(scale)
        }),
        "Avatar should paint a full-size background with the current shape"
    );
    if let Some(stale_background) = stale_background {
        assert!(
            !quads
                .iter()
                .any(|quad| quad.background.as_solid() == Some(stale_background)),
            "previous Avatar background must not remain after the update"
        );
    }
    Ok(())
}

#[test]
fn public_avatar_render_tracks_size_shape_and_background_updates() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let background = rgb(0x2476b8).into();
    let handle = app.add_window(|_, _| AvatarSurface {
        size: AvatarSize::Small,
        shape: AvatarShape::Circle,
        background,
    });
    let surface = handle.entity(&app)?;
    let mut window = VisualTestContext::from_window(handle.into(), &app);

    assert_avatar(&mut window, 24., 12., background, None)?;

    surface.update(&mut app, |surface, cx| {
        surface.size = AvatarSize::Large;
        surface.shape = AvatarShape::Square;
        surface.background = rgb(0xd94774).into();
        cx.notify();
    });
    assert_avatar(&mut window, 56., 4., rgb(0xd94774).into(), Some(background))?;

    app.quit();
    Ok(())
}
