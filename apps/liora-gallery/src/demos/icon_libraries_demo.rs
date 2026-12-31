use gpui::{AnyView, App, Context, Entity, IntoElement, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section, showcase_card, showcase_grid};
use liora_components::{CopyButton, Grid, GridItem, Space, Tag, Text};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_antd::IconName as AntdIconName;
use liora_icons_carbon::IconName as CarbonIconName;
use liora_icons_ionic::IconName as IonicIconName;
use liora_icons_lucide::IconName;
use liora_icons_material::IconName as MaterialIconName;
use liora_icons_tabler::IconName as TablerIconName;

const COPY_PATHS: [&str; 6] = [
    "liora::icons_lucide::IconName::Settings",
    "liora::icons_antd::IconName::SaveOutlined",
    "liora::icons_ionic::IconName::AddCircleOutline",
    "liora::icons_tabler::IconName::HomeFilled",
    "liora::icons_carbon::IconName::CheckmarkFilled",
    "liora::icons_material::IconName::SearchOutlined",
];

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| IconLibrariesDemo {
        copies: COPY_PATHS.map(|path| cx.new(|cx| CopyButton::new(path, path, cx))),
    })
    .into()
}

struct IconLibrariesDemo {
    copies: [Entity<CopyButton>; 6],
}

impl Render for IconLibrariesDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        page(
            "Icon Libraries 图标库",
            "六套内置 SVG 图标库均通过同一套 liora_icons::Icon API 渲染；完整 IconName 清单在 Docs 中可点击复制。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "Unified API",
                    "不同图标库只替换 IconName 来源，尺寸、颜色、主题继承、按钮图标等用法完全一致。",
                    showcase_grid(vec![
                        library_card(
                            "Lucide",
                            "liora::icons_lucide::IconName",
                            "线性、简洁，适合作为默认应用图标集。",
                            vec![
                                icon_sample("lucide", Icon::new(IconName::Settings).size_lg().color(theme.primary.base), "Settings"),
                                icon_sample("lucide", Icon::new(IconName::Search).size_lg().color(theme.info.base), "Search"),
                                icon_sample("lucide", Icon::new(IconName::CircleCheck).size_lg().color(theme.success.base), "CircleCheck"),
                            ],
                        )
                        .into_any_element(),
                        library_card(
                            "Ant Design",
                            "liora::icons_antd::IconName",
                            "Filled / Outlined / Twotone 风格保留在类型名中。",
                            vec![
                                icon_sample("antd", Icon::new(AntdIconName::SaveOutlined).size_lg().color(theme.primary.base), "SaveOutlined"),
                                icon_sample("antd", Icon::new(AntdIconName::SettingOutlined).size_lg().color(theme.info.base), "SettingOutlined"),
                                icon_sample("antd", Icon::new(AntdIconName::CheckCircleOutlined).size_lg().color(theme.success.base), "CheckCircleOutlined"),
                            ],
                        )
                        .into_any_element(),
                        library_card(
                            "Ionicons",
                            "liora::icons_ionic::IconName",
                            "Outline / Sharp 等平台风格后缀可直接选择。",
                            vec![
                                icon_sample("ionic", Icon::new(IonicIconName::AddCircleOutline).size_lg().color(theme.primary.base), "AddCircleOutline"),
                                icon_sample("ionic", Icon::new(IonicIconName::SearchOutline).size_lg().color(theme.info.base), "SearchOutline"),
                                icon_sample("ionic", Icon::new(IonicIconName::CheckmarkCircleOutline).size_lg().color(theme.success.base), "CheckmarkCircleOutline"),
                            ],
                        )
                        .into_any_element(),
                        library_card(
                            "Tabler",
                            "liora::icons_tabler::IconName",
                            "覆盖大量产品、数据和编辑场景，filled 图标追加 Filled。",
                            vec![
                                icon_sample("tabler", Icon::new(TablerIconName::HomeFilled).size_lg().color(theme.primary.base), "HomeFilled"),
                                icon_sample("tabler", Icon::new(TablerIconName::Search).size_lg().color(theme.info.base), "Search"),
                                icon_sample("tabler", Icon::new(TablerIconName::CircleCheck).size_lg().color(theme.success.base), "CircleCheck"),
                            ],
                        )
                        .into_any_element(),
                        library_card(
                            "Carbon",
                            "liora::icons_carbon::IconName",
                            "IBM Carbon 图标适合企业产品、数据平台和工具应用。",
                            vec![
                                icon_sample("carbon", Icon::new(CarbonIconName::CheckmarkFilled).size_lg().color(theme.success.base), "CheckmarkFilled"),
                                icon_sample("carbon", Icon::new(CarbonIconName::Search).size_lg().color(theme.info.base), "Search"),
                                icon_sample("carbon", Icon::new(CarbonIconName::Settings).size_lg().color(theme.primary.base), "Settings"),
                            ],
                        )
                        .into_any_element(),
                        library_card(
                            "Material",
                            "liora::icons_material::IconName",
                            "Material Symbols 支持 Outlined / Round / Sharp / Twotone 等命名后缀。",
                            vec![
                                icon_sample("material", Icon::new(MaterialIconName::SearchOutlined).size_lg().color(theme.info.base), "SearchOutlined"),
                                icon_sample("material", Icon::new(MaterialIconName::SettingsOutlined).size_lg().color(theme.primary.base), "SettingsOutlined"),
                                icon_sample("material", Icon::new(MaterialIconName::CheckCircleOutlined).size_lg().color(theme.success.base), "CheckCircleOutlined"),
                            ],
                        )
                        .into_any_element(),
                    ]),
                ))
                .child(section(
                    "Copy-ready imports",
                    "Gallery 展示常用入口；Docs 的 Icon Libraries 页面提供全量 IconName 清单，点击行或 Copy 按钮即可复制完整 Rust 路径。",
                    Space::new().wrap().gap_md().children(
                        self.copies.iter().enumerate().map(|(index, copy)| {
                            Space::new()
                                .gap_xs()
                                .child(Text::new(COPY_PATHS[index]).xs())
                                .child(copy.clone())
                        }),
                    ),
                )),
        )
    }
}

fn library_card(
    title: &'static str,
    module: &'static str,
    description: &'static str,
    icons: Vec<impl IntoElement>,
) -> impl IntoElement {
    showcase_card(
        title,
        description,
        Space::new()
            .vertical()
            .gap_md()
            .child(Tag::new(module).info().plain())
            .child(Grid::new().fit_item_lg().gap_md().children(icons)),
    )
}

fn icon_sample(library: &'static str, icon: Icon, label: &'static str) -> impl IntoElement {
    let group = format!("icon-library-sample-{library}-{label}");
    let icon_group = group.clone();
    let text_group = group.clone();

    GridItem::new(
        Space::new()
            .vertical()
            .align_center()
            .gap_md()
            .child(icon.size_xl().group_hover_primary(icon_group))
            .child(
                Text::new(label)
                    .xs()
                    .nowrap()
                    .selectable(false)
                    .group_hover_primary(text_group),
            ),
    )
    .hover_group(group)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Focusable;
    use gpui::Platform as _;

    struct IconHost(Entity<IconLibrariesDemo>);
    impl Render for IconHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            liora_components::AppWindowFrame::new("Icon copy test", self.0.clone())
        }
    }

    #[gpui::test]
    fn icon_copy_factory_traverses_retained_owners_and_copies_exact_paths(
        app: &mut gpui::TestAppContext,
    ) {
        app.update(liora_components::init_liora);
        let demo = app.update(|cx| render(cx).downcast::<IconLibrariesDemo>().ok().unwrap());
        let copies = demo.read_with(app, |demo, _| demo.copies.clone());
        let ids = copies.each_ref().map(Entity::entity_id);
        let handle = app.add_window(|_, _| IconHost(demo.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), app);
        window.update(|window, cx| {
            window.resize(gpui::size(gpui::px(1600.), gpui::px(1800.)));
            window.focus(&copies[0].focus_handle(cx), cx);
            window.draw(cx);
        });
        for (index, path) in COPY_PATHS.into_iter().enumerate() {
            if index > 0 {
                window.simulate_keystrokes("tab");
            }
            window.update(|window, cx| {
                window.draw(cx);
                assert!(copies[index].focus_handle(cx).is_focused(window));
            });
            app.platform().write_clipboard(
                gpui::ClipboardKind::Standard,
                gpui::ClipboardItem::new_string("sentinel".into()),
            );
            window.simulate_event(gpui::KeyDownEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
                is_held: false,
                prefer_character_input: false,
            });
            assert_eq!(
                app.platform()
                    .read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("sentinel")
            );
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse("enter").unwrap(),
                    }),
                    cx,
                );
                window.draw(cx);
            });
            assert_eq!(
                app.platform()
                    .read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(path)
            );
        }
        demo.update(app, |_, cx| cx.notify());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            demo.read_with(app, |demo, _| demo.copies.each_ref().map(Entity::entity_id)),
            ids
        );
        app.quit();
    }
}
