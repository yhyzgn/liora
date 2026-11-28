use gpui::{AnyView, App, Context, IntoElement, Render, WeakEntity, Window, prelude::*};
use liora_components::layout_helpers::{page, section, showcase_card_wide, showcase_stack};
use liora_components::{Menu, MenuAction, MenuBar, MenuItem, Space, Tag, Text, toast_info};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| MenuDemo::default()).into()
}

#[derive(Default)]
struct MenuDemo {
    activation_count: usize,
    last_command: Option<String>,
}

impl Render for MenuDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let feedback = menu_feedback(self.activation_count, self.last_command.as_deref());
        page(
            "Menu 原生菜单",
            "平台中立的应用菜单描述和可视化预览，可用于系统菜单适配、自定义标题栏菜单和命令面板桥接。",
            Space::new().vertical().gap_xl().child(section(
                "Menu showcase",
                "同一份 descriptor 可以交给平台适配层，也可以直接用 Liora 原生预览渲染；内置常用 action，普通 item 悬停显示小手并可回调分发。",
                showcase_stack(vec![
                    showcase_card_wide(
                        "Horizontal menu bar",
                        "Tab 聚焦入口，Enter/Space 打开；Up/Down/Home/End 跳过禁用项与分隔线，Enter/Space 激活一次。Escape 返回入口，Tab/Shift+Tab 关闭并继续窗口焦点遍历。",
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(horizontal_menu_bar(view.clone()))
                            .child(feedback.clone()),
                    )
                    .into_any_element(),
                    showcase_card_wide(
                        "File menu",
                        "使用内置 New/Open/Save/Quit action，包含快捷键、分隔线、禁用项和最近文件子菜单。",
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(file_menu(view.clone()))
                            .child(feedback.clone()),
                    )
                    .into_any_element(),
                    showcase_card_wide(
                        "System dialogs",
                        "OpenFile/OpenFiles/OpenFolder/OpenFolders/SaveAs 会调用 GPUI 官方系统路径对话框；选择或取消后通过 on_paths_selected 回传。",
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(system_dialog_menu(view.clone()))
                            .child(feedback.clone()),
                    )
                    .into_any_element(),
                    showcase_card_wide(
                        "View menu",
                        "内置 command palette、sidebar/statusbar toggle、zoom action，便于自定义 TitleBar 复用。",
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(view_menu(view.clone()))
                            .child(feedback.clone()),
                    )
                    .into_any_element(),
                    showcase_card_wide(
                        "Help actions",
                        "OpenUrl/CopyText 具备通用平台行为；其他 action 通过 on_select 交给应用分发。",
                        Space::new()
                            .vertical()
                            .gap_sm()
                            .child(help_menu(view))
                            .child(feedback),
                    )
                    .into_any_element(),
                    showcase_card_wide(
                        "Action catalog",
                        "完整列出 Menu 内置 action：哪些会由 Liora 直接执行，哪些只是标准命令语义，需要应用在 on_select 中分发。",
                        action_catalog(),
                    )
                    .into_any_element(),
                ]),
            )),
        )
    }
}

fn horizontal_menu_bar(view: WeakEntity<MenuDemo>) -> impl IntoElement {
    MenuBar::new([
        file_menu(view.clone()).preview_width(gpui::px(240.0)),
        edit_menu(view.clone()).preview_width(gpui::px(220.0)),
        view_menu(view.clone()).preview_width(gpui::px(240.0)),
        help_menu(view.clone()).preview_width(gpui::px(260.0)),
    ])
    .perform_builtin_actions(false)
    .on_select(menu_selection_callback(view))
}

fn edit_menu(view: WeakEntity<MenuDemo>) -> Menu {
    Menu::new("Edit")
        .perform_builtin_actions(false)
        .item(MenuItem::undo())
        .item(MenuItem::redo())
        .item(MenuItem::separator())
        .item(MenuItem::cut())
        .item(MenuItem::copy())
        .item(MenuItem::paste().disabled(true))
        .item(MenuItem::separator())
        .item(MenuItem::new("find", "Find").shortcut("Ctrl+F"))
        .item(MenuItem::new("replace", "Replace").shortcut("Ctrl+H"))
        .on_select(menu_selection_callback(view))
}

fn file_menu(view: WeakEntity<MenuDemo>) -> Menu {
    Menu::new("File")
        .perform_builtin_actions(false)
        .item(MenuItem::new_window())
        .item(MenuItem::open())
        .item(MenuItem::open_file())
        .item(MenuItem::open_folder())
        .item(
            MenuItem::new("recent", "Open Recent")
                .child(MenuItem::new("recent-gallery", "liora-gallery"))
                .child(MenuItem::new("recent-docs", "liora-docs")),
        )
        .item(MenuItem::separator())
        .item(MenuItem::save())
        .item(MenuItem::new("publish", "Publish Release").disabled(true))
        .item(MenuItem::separator())
        .item(MenuItem::quit())
        .on_select(menu_selection_callback(view))
}

fn system_dialog_menu(view: WeakEntity<MenuDemo>) -> Menu {
    Menu::new("Dialogs")
        .preview_width(gpui::px(360.0))
        .item(MenuItem::open_file())
        .item(MenuItem::open_files())
        .item(MenuItem::open_folder())
        .item(MenuItem::open_folders())
        .item(MenuItem::separator())
        .item(MenuItem::save_as())
        .on_paths_selected(|action, paths, _| match paths {
            Some(paths) if !paths.is_empty() => {
                toast_info!(
                    "{} selected: {}",
                    action.info().name,
                    paths
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
            _ => toast_info!("{} cancelled", action.info().name),
        })
        .on_select(menu_selection_callback(view))
}

fn view_menu(view: WeakEntity<MenuDemo>) -> Menu {
    Menu::new("View")
        .perform_builtin_actions(false)
        .preview_width(gpui::px(320.0))
        .item(MenuItem::command_palette())
        .item(MenuItem::toggle_sidebar())
        .item(MenuItem::toggle_statusbar())
        .item(MenuItem::separator())
        .item(
            MenuItem::new("zoom", "Zoom")
                .child(MenuItem::action(MenuAction::ZoomIn, "Zoom In").shortcut("Ctrl++"))
                .child(MenuItem::action(MenuAction::ZoomOut, "Zoom Out").shortcut("Ctrl+-"))
                .child(MenuItem::action(MenuAction::ZoomReset, "Reset Zoom").shortcut("Ctrl+0")),
        )
        .on_select(menu_selection_callback(view))
}

fn help_menu(view: WeakEntity<MenuDemo>) -> Menu {
    Menu::new("Help")
        .perform_builtin_actions(false)
        .preview_width(gpui::px(340.0))
        .item(MenuItem::open_url(
            "Open GitHub Repository",
            "https://github.com/yhyzgn/liora",
        ))
        .item(MenuItem::copy_text("Copy crate name", "liora"))
        .item(
            MenuItem::new("check-updates", "Check for Updates")
                .with_action(MenuAction::Custom("check-updates".into())),
        )
        .on_select(menu_selection_callback(view))
}

fn menu_selection_callback(
    view: WeakEntity<MenuDemo>,
) -> impl Fn(MenuAction, &MenuItem, &mut Window, &mut App) + 'static {
    move |_, item, _, cx| {
        let label = item.label.resolve(cx).to_string();
        let _ = view.update(cx, |demo, cx| {
            demo.activation_count += 1;
            demo.last_command = Some(label);
            cx.notify();
        });
    }
}

fn menu_feedback(activation_count: usize, last_command: Option<&str>) -> Text {
    Text::new(match last_command {
        Some(label) => format!("Last command: {label} · Activation count: {activation_count}"),
        None => format!("No command activated · Activation count: {activation_count}"),
    })
    .sm()
    .wrap()
}

fn action_catalog() -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .children(MenuAction::catalog().into_iter().map(action_row))
}

fn action_row(action: MenuAction) -> impl IntoElement {
    let info = action.info();
    Space::new()
        .vertical()
        .gap_xs()
        .child(
            Space::new()
                .gap_sm()
                .wrap()
                .child(Text::new(info.name).bold())
                .child(Tag::new(info.id).info().round(true))
                .child(if info.handled_by_liora {
                    Tag::new("Liora handles").success().round(true)
                } else {
                    Tag::new("App dispatch").warning().round(true)
                }),
        )
        .child(Text::new(info.description).sm().wrap())
        .child(Text::new(info.effect).xs().wrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_demo_records_each_selected_command_once() {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.new(|_| MenuDemo::default());
        let callback = menu_selection_callback(demo.downgrade());
        let handle = app.add_window(|_, _| gpui::EmptyView);
        app.update_window(handle.into(), |_, window, cx| {
            callback(MenuAction::Save, &MenuItem::save(), window, cx);
            callback(
                MenuAction::Custom("recent-docs".into()),
                &MenuItem::new("recent-docs", "liora-docs"),
                window,
                cx,
            );
            assert_eq!(demo.read(cx).activation_count, 2);
            assert_eq!(demo.read(cx).last_command.as_deref(), Some("liora-docs"));
        })
        .unwrap();
        app.quit();
    }
}
