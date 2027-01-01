//! Open a lightweight panel on any edge with explicit Cancel and Apply actions.
//! Each opening gets a unique ID so an older panel cannot dismiss a newer one.

use liora_components::{Button, Drawer, DrawerPlacement, Space, Text};
use liora_icons_lucide::IconName;

pub fn drawer_sheet_buttons() -> Space {
    use DrawerPlacement::*;
    Space::new()
        .wrap()
        .gap_md()
        .child(sheet_button(
            Right,
            "Right inspector",
            IconName::PanelRightOpen,
            "Inspector",
            "Review properties before applying changes.",
        ))
        .child(sheet_button(
            Left,
            "Left navigator",
            IconName::PanelLeftOpen,
            "Navigator",
            "Jump across workspaces without leaving context.",
        ))
        .child(sheet_button(
            Top,
            "Top command",
            IconName::PanelTopOpen,
            "Command",
            "Run a temporary command flow.",
        ))
        .child(sheet_button(
            Bottom,
            "Bottom actions",
            IconName::PanelBottomOpen,
            "Actions",
            "Review available actions.",
        ))
}

fn sheet_button(
    placement: DrawerPlacement,
    label: &'static str,
    icon: IconName,
    title: &'static str,
    detail: &'static str,
) -> Button {
    Button::new(label)
        .icon_start(icon)
        .on_click(move |_, _, cx| {
            let id = liora_core::unique_id("example-sheet");
            let drawer = Drawer::sheet()
                .id(id.clone())
                .title(title)
                .placement(placement);
            let drawer = match placement {
                DrawerPlacement::Top | DrawerPlacement::Bottom => drawer.height_sm(),
                DrawerPlacement::Left | DrawerPlacement::Right => drawer,
            };
            drawer
                .content_view(move |_| {
                    // A host with a draft would save it before closing from Apply.
                    let cancel = id.clone();
                    let apply = id.clone();
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(Text::new(detail).wrap())
                        .child(
                            Space::new()
                                .gap_sm()
                                .child(Button::new("Cancel").on_click(move |_, _, cx| {
                                    Drawer::close_id(cancel.clone(), cx);
                                }))
                                .child(Button::new("Apply").primary().on_click(move |_, _, cx| {
                                    Drawer::close_id(apply.clone(), cx);
                                })),
                        )
                })
                .show(cx);
        })
}
