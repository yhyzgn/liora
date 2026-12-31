mod preferences;

use gpui::{AnyView, App, Context, Render, Window, prelude::*, px};
use liora_components::layout_helpers::{section, showcase_card_wide, showcase_stack};
use liora_components::{
    Button, Input, Select, SettingsGroup, SettingsItem, SettingsPage, Space, Switch, Text,
};
use liora_icons_lucide::IconName;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| SettingsDemo::new(cx)).into()
}

struct SettingsDemo {
    // Retain the entire pilot across Gallery theme and layout changes.
    preferences: gpui::Entity<preferences::Preferences>,
    auto_save: gpui::Entity<Switch>,
    telemetry: gpui::Entity<Switch>,
    theme: gpui::Entity<Select>,
    font_size: gpui::Entity<Input>,
}

impl SettingsDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            preferences: cx.new(preferences::Preferences::new),
            auto_save: cx.new(|cx| Switch::new(true, cx).aria_label("Auto save")),
            telemetry: cx.new(|cx| Switch::new(false, cx).aria_label("Telemetry")),
            theme: cx.new(|cx| Select::new(vec!["System", "Light", "Dark"], Some(0), cx)),
            font_size: cx.new(|cx| Input::new("14", cx).aria_label("Font size").width(px(88.0))),
        }
    }
}

impl Render for SettingsDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Gallery already renders the page heading above this view.
        Space::new().vertical().gap_xl()
            .child(self.preferences.clone())
            .child(section(
                "Settings showcase",
                "SettingsPage、SettingsGroup 和 SettingsItem 统一设置页、设置分组和设置项布局。",
                showcase_stack(vec![
                    showcase_card_wide(
                        "完整设置页",
                        "设置页不是新的表单校验系统，而是 app settings 的信息架构和视觉布局。",
                        SettingsPage::new("Application Settings")
                            .max_width(px(720.0))
                            .description("All rows use Liora theme tokens and can host any component as control or extra content.")
                            .group(SettingsGroup::new("Editor").description("Editing and save behavior")
                                .item(SettingsItem::new("Auto save").description("Save files when focus leaves the editor.").icon(IconName::Save).control(self.auto_save.clone()).primary())
                                .item(SettingsItem::new("Font size").description("Controls editor UI font size.").icon(IconName::CaseSensitive).control(self.font_size.clone()).extra(Text::new("Recommended range: 12-18 px").xs()))
                            )
                            .group(SettingsGroup::new("Appearance")
                                .item(SettingsItem::new("Theme mode").description("Follow system or force a light/dark theme.").icon(IconName::Palette).control(self.theme.clone()))
                                .item(SettingsItem::new("Compact rows").description("Dense setting rows for advanced panels.").icon(IconName::Rows3).compact().control(Button::new("Preview").small()))
                            ),
                    )
                    .into_any_element(),
                    showcase_card_wide(
                        "敏感设置",
                        "Danger tone 用于破坏性或隐私敏感选项，disabled 表达不可用策略。",
                        SettingsPage::new("Sensitive settings")
                            .max_width(px(720.0))
                            .group(SettingsGroup::new("Privacy")
                                .item(SettingsItem::new("Telemetry").description("Share anonymous product diagnostics.").icon(IconName::Activity).control(self.telemetry.clone()))
                                .item(SettingsItem::new("Delete local cache").description("Remove generated indexes and temporary package files.").icon(IconName::Trash2).danger().control(Button::new("Delete").danger().small()))
                                .item(SettingsItem::new("Enterprise policy").description("Managed by organization policy.").icon(IconName::Lock).disabled(true).control(Button::new("Locked").small().disabled(true)))),
                    )
                    .into_any_element(),
                ]),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsDemo;
    use gpui::{AppContext, Element, IntoElement, Render, TestAppContext, accesskit::Node};

    #[gpui::test]
    fn gallery_settings_font_size_emits_accessible_name(cx: &mut TestAppContext) {
        cx.update(liora_components::init_liora);
        let demo = cx.new(|cx| SettingsDemo::new(cx));
        let font_size = cx.update(|cx| demo.read(cx).font_size.clone());

        cx.add_empty_window().update(|window, cx| {
            font_size.update(cx, |input, cx| {
                let element = input.render(window, cx).into_element();
                assert_eq!(element.a11y_role(), Some(gpui::Role::TextInput));
                let mut node = Node::new(gpui::Role::TextInput);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Font size"));
            });
        });
    }
}
