#[path = "support/paint.rs"]
mod paint;

use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
};
use liora_components::{Button, ButtonGroup, ButtonSize, init_liora};
use liora_core::Config;
use liora_icons_lucide::IconName;
use liora_theme::Theme;
use std::error::Error;

struct Surface {
    width: f32,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_4().child(
            div()
                .w(px(self.width))
                .debug_selector(|| "button-group-scope".into())
                .child(
                    ButtonGroup::new()
                        .button(
                            Button::new("Back")
                                .icon_only(IconName::ArrowLeft)
                                .small()
                                .primary(),
                        )
                        .button(Button::new("Edit").icon_only(IconName::Pencil).info())
                        .button(
                            Button::new("Delete")
                                .icon_only(IconName::Trash2)
                                .large()
                                .danger(),
                        ),
                ),
        )
    }
}

fn assert_close(actual: gpui::ScaledPixels, expected: gpui::ScaledPixels) {
    assert!(
        (actual.0 - expected.0).abs() <= 0.5,
        "expected {expected:?} within half a device pixel, got {actual:?}"
    );
}

#[test]
fn grouped_buttons_stay_adjacent_and_centered_across_width_and_theme_changes()
-> Result<(), Box<dyn Error>> {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.add_window(|_, _| Surface { width: 400. });
    let root = handle.entity(&app)?;
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let light = Theme::light();
    let dark = Theme::dark();
    assert_ne!(light.primary.base, dark.primary.base);
    assert_ne!(light.info.base, dark.info.base);
    assert_ne!(light.danger.base, dark.danger.base);
    for width in [400., 104.] {
        root.update(&mut app, |surface, cx| {
            surface.width = width;
            cx.notify();
        });
        for theme in [&light, &dark, &light] {
            app.update(|cx| cx.global_mut::<Config>().theme = theme.clone());
            let (scale, quads) = window.update(|window, cx| {
                window.refresh();
                window.draw(cx);
                (window.scale_factor(), paint::painted_fills(window))
            });
            let scope = window
                .debug_bounds("button-group-scope")
                .ok_or("missing ButtonGroup container")?
                .scale(scale);
            assert_close(scope.size.width, px(width).scale(scale));
            assert_close(
                scope.size.height,
                px(ButtonSize::Large.height()).scale(scale),
            );

            // This surface has only the three button backgrounds. Identify them by
            // position independently of color so a stale or extra fill cannot pass.
            let mut buttons: Vec<_> = quads
                .iter()
                .filter(|quad| {
                    let visible = quad.bounds.intersect(&quad.content_mask.bounds);
                    visible.intersects(&scope) && !quad.background.is_transparent()
                })
                .collect();
            buttons.sort_unstable_by(|a, b| a.bounds.left().0.total_cmp(&b.bounds.left().0));
            assert_eq!(buttons.len(), 3, "unexpected backgrounds at {width}px");
            let mut previous_right = None;
            for (quad, (size, fill)) in buttons.into_iter().zip([
                (ButtonSize::Small, theme.primary.base),
                (ButtonSize::Default, theme.info.base),
                (ButtonSize::Large, theme.danger.base),
            ]) {
                assert_eq!(
                    quad.background.as_solid(),
                    Some(fill),
                    "{size:?} at {width}px"
                );
                let bounds = quad.bounds;
                let visible = bounds
                    .intersect(&quad.content_mask.bounds)
                    .intersect(&scope);
                let side = px(size.height()).scale(scale);
                assert_close(bounds.size.width, side);
                assert_close(bounds.size.height, side);
                assert_close(visible.size.width, bounds.size.width);
                assert_close(visible.size.height, bounds.size.height);
                assert_close(bounds.center().y, scope.center().y);
                if let Some(right) = previous_right {
                    assert_close(bounds.left(), right);
                }
                previous_right = Some(bounds.right());
            }
        }
    }
    app.quit();
    Ok(())
}
