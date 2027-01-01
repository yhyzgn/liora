use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Window, div, px,
};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    Button, Card, Flex, NavigationMenu, NavigationMenuMode, Sidebar, SidebarCollapseMode, Space,
    Text,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use liora_theme::Theme;

pub fn render(cx: &mut App) -> Entity<SidebarDemo> {
    cx.new(|cx| SidebarDemo {
        menu: cx.new(|_| workspace_menu()),
        continuity: cx.new(SidebarContinuity::new),
        inspector_menu: cx.new(|_| inspector_menu()),
        icon_menu: cx.new(|_| icon_only_menu()),
    })
}

pub struct SidebarDemo {
    menu: Entity<NavigationMenu>,
    continuity: Entity<SidebarContinuity>,
    inspector_menu: Entity<NavigationMenu>,
    icon_menu: Entity<NavigationMenu>,
}

impl Render for SidebarDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        page(
            "Sidebar 侧栏",
            "单独展示 Sidebar 的品牌头部、左右位置、折叠策略、固定 header/footer、滚动内容区和完全自定义插槽。所有背景、边框和文字都来自当前主题 token。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "Brand workspace sidebar",
                    "常见应用导航：顶部 logo + brand、可滚动菜单、底部操作区、独立宽度和圆角。",
                    Card::new(demo_surface(&theme, 392.0).child(
                        Sidebar::new()
                            .id("sidebar-brand-demo")
                            .left()
                            .position(liora_components::SidebarPosition::Left)
                            .expanded_width_units(286.0)
                            .min_width_units(220.0)
                            .max_width_units(360.0)
                            .resizable()
                            .header_padding_units(14.0)
                            .content_padding_units(8.0)
                            .footer_padding_units(12.0)
                            .gap_units(8.0)
                            .rounded_units(16.0)
                            .background(theme.neutral.card)
                            .border_color(theme.neutral.border)
                            .border(true)
                            .brand("Liora Workspace")
                            .brand_subtitle("Native GPUI shell")
                            .logo(liora_logo_tile(&theme))
                            .brand_action(
                                Button::new("+")
                                    .small()
                                    .primary()
                                    .aria_label(liora_core::locales::common::add),
                            )
                            .scrollable()
                            .child(self.menu.clone())
                            .footer(
                                Space::new()
                                    .gap_sm()
                                    .child(Button::new("New").small())
                                    .child(Button::new("Settings").small()),
                            ),
                    ))
                    .no_shadow(),
                ))
                .child(section(
                    "Scrollable product navigation",
                    "滚动并选中一行，然后切换图标或隐藏模式。恢复时仍可从同一位置继续。",
                    self.continuity.clone(),
                ))
                .child(section(
                    "Right inspector sidebar",
                    "右侧检查器适合属性面板、预览详情或辅助信息；边框会自动切换到左侧。",
                    Card::new(
                        demo_surface(&theme, 340.0)
                            .justify_end()
                            .child(
                                Sidebar::new()
                                    .id("sidebar-inspector-demo")
                                    .right()
                                    .expanded_width_units(268.0)
                                    .header_padding_units(12.0)
                                    .content_padding_units(10.0)
                                    .footer_padding_units(12.0)
                                    .gap_units(6.0)
                                    .background(theme.neutral.popover)
                                    .border_color(theme.neutral.border)
                                    .rounded_units(14.0)
                                    .brand("Inspector")
                                    .brand_subtitle("Selection details")
                                    .logo(Icon::new(IconName::PanelRight).size_units(20.0))
                                    .brand_action(Button::new("Pin").small())
                                    .scrollable()
                                    .child(self.inspector_menu.clone())
                                    .content(property_stack(&theme))
                                    .footer(
                                        Text::new("Updates when selection changes.")
                                            .xs()
                                            .text_color(theme.neutral.text_3),
                                    ),
                            ),
                    )
                    .no_shadow(),
                ))
                .child(section(
                    "Collapsed icon rail",
                    "IconsOnly 模式使用 collapsed_width，适合极窄导航栏或可折叠 shell。",
                    Card::new(demo_surface(&theme, 316.0).child(
                        Sidebar::new()
                            .id("sidebar-icon-rail-demo")
                            .collapse_mode(liora_components::SidebarCollapseMode::IconsOnly)
                            .collapsed_width_units(72.0)
                            .expanded_width_units(260.0)
                            .header_padding_units(10.0)
                            .content_padding_units(8.0)
                            .footer_padding_units(10.0)
                            .gap_units(8.0)
                            .background(theme.primary.light_9)
                            .border_color(theme.primary.light_7)
                            .rounded_units(18.0)
                            .logo(liora_logo_tile(&theme))
                            .scrollable()
                            .child(self.icon_menu.clone())
                            .footer(
                                Flex::new()
                                    .row()
                                    .justify_center()
                                    .child(Icon::new(IconName::Settings).size_units(18.0)),
                            ),
                    ))
                    .no_shadow(),
                ))
                .child(section(
                    "Fully custom slots",
                    "当品牌 API 不够用时，可直接替换 header/content/footer，并用 children 批量组合任何 Liora 元素。",
                    Card::new(demo_surface(&theme, 336.0).child(
                        Sidebar::new()
                            .id("sidebar-custom-slots-demo")
                            .expanded_width_units(320.0)
                            .header_padding_units(14.0)
                            .content_padding_units(12.0)
                            .footer_padding_units(14.0)
                            .gap_units(10.0)
                            .background(theme.warning.light_9)
                            .border(false)
                            .rounded_units(20.0)
                            .header(custom_header(&theme))
                            .children([
                                quick_stat(&theme, "Open PRs", "12", theme.warning.base),
                                quick_stat(&theme, "Queued jobs", "7", theme.info.base),
                                quick_stat(&theme, "Warnings", "3", theme.danger.base),
                            ])
                            .footer(
                                Space::new()
                                    .vertical()
                                    .gap_sm()
                                    .child(
                                        Text::new("Custom footer slot")
                                            .xs()
                                            .bold()
                                            .text_color(theme.neutral.text_2),
                                    )
                                    .child(Button::new("Review release").small().primary()),
                            ),
                    ))
                    .no_shadow(),
                )),
        )
    }
}

fn workspace_menu() -> NavigationMenu {
    NavigationMenu::new()
        .id("sidebar-demo-menu")
        .mode(NavigationMenuMode::Vertical)
        .default_active("dashboard")
        .item("dashboard", "Dashboard", Some(IconName::LayoutDashboard))
        .item("projects", "Projects", Some(IconName::Blocks))
        .item("components", "Components", Some(IconName::Component))
        .item("settings", "Settings", Some(IconName::Settings))
}

const WORKSPACE_PAGES: [(&str, IconName); 12] = [
    ("Overview", IconName::LayoutDashboard),
    ("Activity", IconName::Activity),
    ("Inbox", IconName::Inbox),
    ("Calendar", IconName::CalendarDays),
    ("Files", IconName::Files),
    ("Components", IconName::Component),
    ("Packages", IconName::Package),
    ("Experiments", IconName::FlaskConical),
    ("Reports", IconName::FileText),
    ("Integrations", IconName::Plug),
    ("Members", IconName::Users),
    ("Settings", IconName::Settings),
];

struct SidebarContinuity {
    mode: SidebarCollapseMode,
    selected: usize,
    row_focus: [FocusHandle; WORKSPACE_PAGES.len()],
}

impl SidebarContinuity {
    fn new(cx: &mut Context<Self>) -> Self {
        // Keep row identity with the host so hiding content cannot replace its focus targets.
        Self {
            mode: SidebarCollapseMode::Full,
            selected: 0,
            row_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
        }
    }

    // Both input paths update the same host selection and retain the mounted row identity.
    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected = index;
        cx.notify();
    }
}

impl Render for SidebarContinuity {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let full = self.mode == SidebarCollapseMode::Full;
        let next_label = match self.mode {
            SidebarCollapseMode::Full => "Show icons",
            SidebarCollapseMode::IconsOnly => "Hide navigation",
            SidebarCollapseMode::Hidden => "Show navigation",
        };
        let rows = (0..2).map(|group| {
            // Keep group and row heights equal across widths to preserve the visible position.
            div().flex().flex_col().px(px(4.0)).py(px(5.0)).children(
                (group * 6..group * 6 + 6).map(|index| {
                    let (label, icon) = WORKSPACE_PAGES[index];
                    let active = self.selected == index;
                    let color = if active {
                        theme.primary.base
                    } else {
                        theme.neutral.text_1
                    };
                    let accent = theme.primary.base;
                    div()
                        .id(("workspace-page", index))
                        .role(Role::Button)
                        .aria_label(label)
                        .track_focus(&self.row_focus[index])
                        .tab_index(0)
                        .flex()
                        .items_center()
                        .flex_none()
                        .h(px(34.0))
                        .gap(px(8.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(gpui::transparent_black())
                        .focus_visible(move |s| s.border_color(accent))
                        .when(full, |s| s.px(px(8.0)))
                        .when(!full, |s| s.justify_center())
                        .text_color(color)
                        .when(active, |s| {
                            s.bg(accent.opacity(0.12))
                                .a11y_synthetic_children(|builder| {
                                    builder
                                        .parent_node()
                                        .set_aria_current(gpui::accesskit::AriaCurrent::Page);
                                })
                        })
                        .hover(|s| {
                            s.bg(if active {
                                accent.opacity(0.17)
                            } else {
                                theme.neutral.hover
                            })
                        })
                        .child(Icon::new(icon).size_units(16.0).color(color))
                        // The navigation row owns the gesture over both the icon and the label.
                        .when(full, |s| s.child(Text::new(label).sm().selectable(false)))
                        .on_key_down(|event, window, cx| {
                            if event.keystroke.key == "tab" {
                                if event.keystroke.modifiers.shift {
                                    window.focus_prev(cx);
                                } else {
                                    window.focus_next(cx);
                                }
                                window.prevent_default();
                                cx.stop_propagation();
                            }
                        })
                        // GPUI commits on release inside the row and also handles keyboard
                        // and accessibility activation through the same click listener.
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.select(index, cx);
                            cx.stop_propagation();
                        }))
                }),
            )
        });
        Space::new()
            .vertical()
            .gap_sm()
            .child(
                Button::new(next_label)
                    .id("cycle-workspace-sidebar")
                    .small()
                    .on_click(cx.listener(|view, _, window, cx| {
                        // The visible toggle already receives focus before hiding. Restore it to the
                        // selected navigation row when the panel is mounted again.
                        view.mode = match view.mode {
                            SidebarCollapseMode::Full => SidebarCollapseMode::IconsOnly,
                            SidebarCollapseMode::IconsOnly => SidebarCollapseMode::Hidden,
                            SidebarCollapseMode::Hidden => {
                                view.row_focus[view.selected].focus(window, cx);
                                SidebarCollapseMode::Full
                            }
                        };
                        cx.notify();
                    })),
            )
            .child(
                Card::new(
                    demo_surface(&theme, 270.0).child(
                        Sidebar::new()
                            .id("sidebar-long-scroll-demo")
                            .collapse_mode(self.mode)
                            .expanded_width_units(264.0)
                            .collapsed_width_units(54.0)
                            .header_padding_units(6.0)
                            .footer_padding_units(6.0)
                            .rounded_units(10.0)
                            .header(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(px(24.0))
                                    .child(if full {
                                        Text::new("Workspace").bold().into_any_element()
                                    } else {
                                        liora_logo_tile(&theme).into_any_element()
                                    }),
                            )
                            .scrollable()
                            .child(div().flex().flex_col().children(rows))
                            .footer(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(px(22.0))
                                    .child(if full {
                                        Text::new("Pinned footer").xs().into_any_element()
                                    } else {
                                        Icon::new(IconName::Settings)
                                            .size_units(16.0)
                                            .into_any_element()
                                    }),
                            ),
                    ),
                )
                .no_shadow(),
            )
            // The label confirms the selected destination even when the pane is hidden.
            .child(
                Text::new(format!(
                    "Current page: {}",
                    WORKSPACE_PAGES[self.selected].0
                ))
                .sm(),
            )
    }
}

fn inspector_menu() -> NavigationMenu {
    NavigationMenu::new()
        .id("sidebar-inspector-menu")
        .mode(NavigationMenuMode::Vertical)
        .default_active("layout")
        .item("layout", "Layout", Some(IconName::PanelRight))
        .item("tokens", "Tokens", Some(IconName::Palette))
        .item("events", "Events", Some(IconName::Activity))
}

fn icon_only_menu() -> NavigationMenu {
    NavigationMenu::new()
        .id("sidebar-icon-only-menu")
        .mode(NavigationMenuMode::Vertical)
        .default_active("home")
        .collapse(true)
        .item("home", "Home", Some(IconName::House))
        .item("search", "Search", Some(IconName::Search))
        .item("inbox", "Inbox", Some(IconName::Inbox))
        .item("settings", "Settings", Some(IconName::Settings))
}

fn demo_surface(theme: &Theme, height: f32) -> Flex {
    shell_stage(theme)
        .height_units(height)
        .row()
        .align_start()
        .overflow_hidden()
}

fn shell_stage(theme: &Theme) -> Flex {
    Flex::new()
        .w_full()
        .rounded_units(18.0)
        .border()
        .border_color(theme.neutral.border)
        .bg(theme.neutral.body)
        .padding_md()
}

fn liora_logo_tile(theme: &Theme) -> Icon {
    Icon::new(IconName::Sparkles)
        .size_units(20.0)
        .color(theme.primary.base)
}

fn property_stack(theme: &Theme) -> Space {
    Space::new()
        .vertical()
        .gap_sm()
        .child(property_row(theme, "Width", "268 px"))
        .child(property_row(theme, "Mode", "Full"))
        .child(property_row(theme, "Pinned", "Yes"))
}

fn property_row(theme: &Theme, label: &'static str, value: &'static str) -> Flex {
    Flex::new()
        .row()
        .justify_between()
        .padding_x_units(8.0)
        .padding_y_px(4.0)
        .rounded_units(8.0)
        .bg(theme.neutral.hover)
        .child(Text::new(label).xs().text_color(theme.neutral.text_3))
        .child(
            Text::new(value)
                .xs()
                .bold()
                .text_color(theme.neutral.text_1),
        )
}

fn custom_header(theme: &Theme) -> Space {
    Space::new()
        .vertical()
        .gap_sm()
        .child(
            Text::new("Release cockpit")
                .bold()
                .text_color(theme.neutral.text_1),
        )
        .child(
            Text::new("Everything here is supplied by the app.")
                .xs()
                .text_color(theme.neutral.text_3),
        )
}

fn quick_stat(theme: &Theme, label: &'static str, value: &'static str, color: gpui::Hsla) -> Flex {
    Flex::new()
        .row()
        .justify_between()
        .align_center()
        .padding_x_units(12.0)
        .padding_y_px(8.0)
        .rounded_units(12.0)
        .bg(theme.neutral.card)
        .border()
        .border_color(color.opacity(0.24))
        .child(Text::new(label).sm().text_color(theme.neutral.text_2))
        .child(Text::new(value).bold().text_color(color))
}
