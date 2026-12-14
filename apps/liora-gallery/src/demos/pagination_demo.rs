use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{Card, Pagination, Space};

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| PaginationDemo {
        basic: cx.new(|_| {
            Pagination::new(50)
                .id("pagination-demo-basic")
                .on_change(|page, _, _| println!("Page changed to: {}", page))
        }),
        background: cx.new(|_| {
            Pagination::new(100)
                .id("pagination-demo-background")
                .background(true)
                .on_change(|page, _, _| println!("Page changed to: {}", page))
        }),
        page_sizes: cx.new(|_| {
            Pagination::new(400)
                .id("pagination-demo-page-sizes")
                .page_size(20)
                .page_sizes(vec![10, 20, 50, 100])
                .background(true)
                .layout("total, sizes, prev, pager, next, jumper")
                .on_change(|page, _, _| println!("Page changed to: {}", page))
                .on_page_size_change(|size, _, _| println!("Page size changed to: {}", size))
        }),
    })
    .into()
}

struct PaginationDemo {
    basic: Entity<Pagination>,
    background: Entity<Pagination>,
    page_sizes: Entity<Pagination>,
}

impl Render for PaginationDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Pagination 分页",
            "当数据量过多时，使用分页分解数据。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "基础分页控制。",
                    Card::new(self.basic.clone()),
                ))
                .child(section(
                    "带有背景色的分页",
                    "使用背景样式突出页码按钮。",
                    Card::new(self.background.clone()),
                ))
                .child(section(
                    "附加功能 (Total, Sizes, Jumper)",
                    "组合总数、页尺寸和跳转输入。",
                    Card::new(self.page_sizes.clone()),
                )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DemoSurface(AnyView);

    impl Render for DemoSurface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.clone()
        }
    }

    #[test]
    fn pagination_gallery_retains_actual_instances_through_keyboard_changes()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app
            .update(render)
            .downcast::<PaginationDemo>()
            .map_err(|_| "actual Pagination Gallery view")?;
        let ids = demo.read_with(&app, |demo, _| {
            [
                demo.basic.entity_id(),
                demo.background.entity_id(),
                demo.page_sizes.entity_id(),
            ]
        });
        let handle = app.add_window(|_, _| DemoSurface(demo.clone().into()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx).clear(cx));
        let first = window
            .debug_bounds("pagination-demo-page-sizes-pager-1")
            .ok_or("actual advanced Gallery pager")?;
        window.simulate_click(first.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        for _ in 0..5 {
            window.simulate_keystrokes("tab");
            window.update(|window, cx| window.draw(cx).clear(cx));
        }
        let focused = window.update(|window, cx| window.focused(cx));
        assert!(focused.is_some());
        for (key, selector) in [
            ("enter", "pagination-demo-page-sizes-pager-6"),
            ("space", "pagination-demo-page-sizes-pager-11"),
        ] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
            assert!(
                window.debug_bounds(selector).is_some(),
                "{key} changes the actual retained advanced pager by five"
            );
            assert!(
                window
                    .debug_bounds("pagination-demo-page-sizes-pager-2")
                    .is_none()
            );
            assert_eq!(window.update(|window, cx| window.focused(cx)), focused);
        }
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_ne!(window.update(|window, cx| window.focused(cx)), focused);
        window.simulate_keystrokes("tab");
        demo.update(&mut app, |_, cx| cx.notify());
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(window.update(|window, cx| window.focused(cx)), focused);
        assert_eq!(
            demo.read_with(&app, |demo, _| [
                demo.basic.entity_id(),
                demo.background.entity_id(),
                demo.page_sizes.entity_id(),
            ]),
            ids
        );
        for selector in [
            "pagination-demo-basic-pager-2",
            "pagination-demo-background-pager-2",
        ] {
            assert!(
                window.debug_bounds(selector).is_some(),
                "sibling {selector} stays unchanged"
            );
        }
        app.quit();
        Ok(())
    }
}
