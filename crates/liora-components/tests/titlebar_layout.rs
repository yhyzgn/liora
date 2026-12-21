use gpui::{
    Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    size,
};
use liora_components::{TitleBar, init_liora};
use std::error::Error;

struct TitleBarHost {
    height: f32,
    window_controls: bool,
}

impl Render for TitleBarHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            div()
                .w_full()
                .debug_selector(|| "titlebar-host".into())
                .child(
                    TitleBar::new()
                        .title("Consumer titlebar")
                        .height_units(self.height)
                        .window_controls(self.window_controls),
                ),
        )
    }
}

fn measured_height(height: f32, window_controls: bool) -> Result<f32, Box<dyn Error>> {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let handle = app.open_window(size(px(640.0), px(480.0)), move |_, _| TitleBarHost {
        height,
        window_controls,
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let height = window
        .debug_bounds("titlebar-host")
        .ok_or_else(|| {
            std::io::Error::other("consumer-owned TitleBar host should have layout bounds")
        })?
        .size
        .height
        .as_f32();
    Ok(height)
}

#[test]
fn public_titlebar_height_is_applied_with_controls_enabled_or_disabled()
-> Result<(), Box<dyn Error>> {
    let enabled = measured_height(58.0, true)?;
    let embedded = measured_height(58.0, false)?;

    assert_eq!(enabled, 58.0, "window titlebar should honor public height");
    assert_eq!(
        embedded, 58.0,
        "embedded titlebar should honor public height"
    );
    Ok(())
}
