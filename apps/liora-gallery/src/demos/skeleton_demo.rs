use gpui::{AnyElement, AnyView, App, Context, Hsla, Render, Window, div, prelude::*, px};
use liora_components::{Avatar, Button, Skeleton, SkeletonItem, SkeletonVariant, Space, Text};
use liora_core::Config;

use liora_components::layout_helpers::{page, row, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| SkeletonDemo { loading: true }).into()
}

struct SkeletonDemo {
    loading: bool,
}

impl Render for SkeletonDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let loading = self.loading;

        page(
            "Skeleton 骨架屏",
            "在页面数据加载时展示占位内容。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(
                    Space::new()
                        .gap_lg()
                        .child(Text::new("预览加载状态").nowrap())
                        .child(
                            Button::new(if loading {
                                "停止加载"
                            } else {
                                "开始加载"
                            })
                            .id("skeleton-loading-toggle")
                            .on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.loading = !this.loading;
                                    cx.notify();
                                },
                            )),
                        ),
                )
                .child(section(
                    "基础用法",
                    "切换后，四行占位会在原处换成同步记录。",
                    Skeleton::new().loading(loading).rows(4).child(sync_log()),
                ))
                .child(section(
                    "流光扫过动效（Shimmer）",
                    "开启 .shimmer(true) 后使用柔和斜向流光扫过占位条，并在减少动态效果模式下自动退化。",
                    Skeleton::new()
                        .loading(loading)
                        .rows(3)
                        .shimmer(true)
                        .child(sync_log()),
                ))
                .child(section(
                    "常见占位类型",
                    "提供圆形、方形、图片和段落占位。",
                    {
                        let variants = row(vec![
                            SkeletonItem::new(SkeletonVariant::Circle),
                            SkeletonItem::new(SkeletonVariant::Square),
                            SkeletonItem::new(SkeletonVariant::Image),
                        ]);
                        // Measure the next section without adding a wrapper in the application.
                        #[cfg(test)]
                        let variants = div()
                            .w_full()
                            .debug_selector(|| "skeleton-variants".into())
                            .child(variants);
                        variants
                    },
                ))
                .child(section(
                    "自定义模板",
                    "组合 SkeletonItem、Skeleton 与真实内容，加载结束后显示业务内容。",
                    Skeleton::new()
                        .loading(loading)
                        .template(|_, _| skeleton_template())
                        .child(loaded_content(theme.primary.base)),
                )),
        )
    }
}

// Match the paragraph's row height and rem-based gap so the following section
// remains stationary when the same records replace the four placeholders.
fn sync_log() -> impl IntoElement {
    div().w_full().flex().flex_col().gap_3().children(
        ["读取本地设置", "同步快捷键", "更新主题偏好", "同步完成"]
            .map(|line| div().text_sm().line_height(px(16.)).child(line)),
    )
}

fn skeleton_template() -> AnyElement {
    Space::new()
        .align_start()
        .gap_lg()
        .child(SkeletonItem::new(SkeletonVariant::Circle))
        .child(
            Space::new()
                .vertical()
                .grow()
                .gap_sm()
                .child(SkeletonItem::new(SkeletonVariant::Paragraph).width_2_5())
                .child(Skeleton::new().rows(2)),
        )
        .into_any_element()
}

fn loaded_content(avatar_bg: Hsla) -> impl IntoElement {
    Space::new()
        .align_start()
        .gap_lg()
        .child(Avatar::new().background(avatar_bg))
        .child(
            Space::new()
                .vertical()
                .grow()
                .gap_sm()
                .child(Text::new("Zed Industries").bold())
                .child(Text::new(
                    "GPUI 是一套基于 GPU 加速的 Rust UI 框架，用于构建 Zed 编辑器。",
                )),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext, size};
    use liora_components::AppWindowFrame;
    use std::{cell::Cell, rc::Rc};

    struct CachedGallery(AnyView, gpui::FocusHandle);

    impl Render for CachedGallery {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let style = gpui::div().size_full().style().clone();
            AppWindowFrame::new(
                "Skeleton keyboard regression",
                gpui::div()
                    .size_full()
                    .track_focus(&self.1)
                    .child(self.0.clone().cached(style)),
            )
        }
    }

    fn press(window: &mut VisualTestContext, key: &str) {
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke: keystroke.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        window.run_until_parked();
    }

    fn content_avatar_is_painted(window: &mut VisualTestContext) -> bool {
        window.update(|window, cx| {
            let color = cx.global::<Config>().theme.primary.base;
            window.painted_quads().into_iter().any(|quad| {
                let diameter = quad.bounds.size.width.0;
                let radius = diameter / 2.0;
                quad.background == gpui::Background::from(color)
                    && diameter > 0.0
                    && quad.bounds.size.height.0 == diameter
                    && quad.corner_radii.top_left.0 == radius
                    && quad.corner_radii.top_right.0 == radius
                    && quad.corner_radii.bottom_left.0 == radius
                    && quad.corner_radii.bottom_right.0 == radius
                    && !quad.bounds.intersect(&quad.content_mask.bounds).is_empty()
            })
        })
    }

    #[test]
    fn retained_gallery_keyboard_replaces_skeleton_and_content_without_motion() {
        for key in ["enter", "space"] {
            let mut app = TestAppContext::single();
            app.update(|cx| {
                liora_components::init_liora(cx);
                cx.set_reduce_motion(true);
            });
            let demo = app.update(render);
            let owner = demo.clone().downcast::<SkeletonDemo>().ok().unwrap();
            let demand = Rc::new(Cell::new(false));
            let requested = demand.clone();
            let _subscription =
                app.update(|cx| cx.observe(&owner, move |_, _| requested.set(true)));
            let handle = app.open_window(size(px(1280.0), px(1800.0)), |window, cx| {
                // Route the initial Tab through the frame before the demo owns focus.
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                CachedGallery(demo, focus)
            });
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| window.draw(cx));
            assert!(!content_avatar_is_painted(&mut window));

            let variants = window.debug_bounds("skeleton-variants").unwrap();
            // Tab's own dirty-gated key-up draw installs the actual focused Button listeners.
            press(&mut window, "tab");
            window.update(|window, cx| assert!(window.focused(cx).is_some()));

            for (label, content_visible) in [("停止加载", true), ("开始加载", false)] {
                demand.set(false);
                press(&mut window, key);

                // External tests cannot obtain TestWindow's scheduled-frame driver. Serve
                // only the owner's real notification; never refresh the cached view.
                if demand.replace(false) {
                    window.update(|window, cx| window.draw(cx));
                }
                assert_eq!(window.debug_bounds("skeleton-variants"), Some(variants));
                assert_eq!(
                    content_avatar_is_painted(&mut window),
                    content_visible,
                    "{key} on the focused {label} button left the previous branch painted"
                );
            }
            app.quit();
        }
    }
}
