//! A small in-memory task list demonstrates how three controls share one filter.
//! Only committed choices change the list, so cancelling a preview needs no rollback.

use gpui::{Context, Entity, Render, SharedString, Window, div, prelude::*, px};
use liora_components::{Button, Popover, Segmented, SegmentedOption, Select, Space};
use liora_core::{Config, Placement, clear_popover, is_popover_active};
use liora_icons_lucide::IconName;

const PROJECTS: [&str; 4] = ["全部项目", "产品设计", "客户端", "使用指南"];
const STATUSES: [&str; 3] = ["全部", "进行中", "已完成"];
// Rows index the two option lists, whose zero entries mean "no restriction".
const TASKS: [(&str, usize, usize); 6] = [
    ("调整侧栏间距", 1, 1),
    ("检查键盘导航", 2, 1),
    ("更新快捷键说明", 3, 2),
    ("校准深色主题", 1, 2),
    ("验证窗口恢复", 2, 2),
    ("检查输入法切换", 2, 1),
];

pub(super) struct Toolbar {
    statuses: Entity<Segmented>,
    projects: Entity<Select>,
    status: SharedString,
    summary_id: SharedString,
}

impl Toolbar {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let owner = cx.weak_entity();
        let statuses = cx.new(|_| {
            Segmented::new(
                STATUSES
                    .map(|label| SegmentedOption::new(label, label))
                    .into(),
            )
            .id("toolbar-status")
            .block(true)
            .on_change(move |status, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    this.status = status;
                    cx.notify();
                });
            })
        });
        let projects = cx.new(|cx| Select::new(PROJECTS.to_vec(), Some(0), cx).width(px(148.0)));
        // Read selection directly from Select, including after a silent reset.
        cx.observe(&projects, |_, _, cx| cx.notify()).detach();
        Self {
            statuses,
            projects,
            status: STATUSES[0].into(),
            summary_id: liora_core::unique_id("toolbar-summary"),
        }
    }

    fn matching_tasks(
        &self,
        project: usize,
    ) -> impl Iterator<Item = (&'static str, usize, usize)> + Clone + '_ {
        TASKS.into_iter().filter(move |&(_, group, status)| {
            (project == 0 || group == project)
                && (self.status == STATUSES[0] || self.status == STATUSES[status])
        })
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.status = STATUSES[0].into();
        self.statuses
            .update(cx, |group, cx| group.set_value(self.status.clone(), cx));
        self.projects
            .update(cx, |select, cx| select.set_selected_idx(Some(0), cx));
        cx.notify();
    }
}

impl Render for Toolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let project = self.projects.read(cx).selected_index().unwrap_or(0);
        let tasks = self.matching_tasks(project);
        let count = tasks.clone().count();
        let status = self.status.clone();
        let id = self.summary_id.clone();
        // The read-only popover leaves focus on its trigger. Tab dismisses it before
        // the next control can change the filters described by the snapshot.
        let summary = div()
            .capture_key_down(move |event, _, cx| {
                if event.keystroke.key == "tab" && is_popover_active(&id, cx) {
                    clear_popover(&id, cx);
                }
            })
            .child(
                Popover::new(
                    Button::new("筛选详情")
                        .id("toolbar-details")
                        .icon_end(IconName::ChevronDown),
                )
                .id(self.summary_id.clone())
                .placement(Placement::BottomStart)
                .offset(px(4.0))
                .content(move |_, cx| {
                    let theme = &cx.global::<Config>().theme;
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .text_sm()
                        .text_color(theme.neutral.text_1)
                        .child(format!("状态　{status}"))
                        .child(format!("项目　{}", PROJECTS[project]))
                        .child(format!("匹配　{count} / {} 项任务", TASKS.len()))
                }),
            );
        let controls = Space::new()
            .wrap()
            .align_center()
            .gap_md()
            .child(div().w(px(252.0)).child(self.statuses.clone()))
            .child(self.projects.clone())
            .child(summary)
            .child(
                Button::new("重置")
                    .id("toolbar-reset")
                    .text()
                    .on_click(cx.listener(|this, _, _, cx| this.reset(cx))),
            );
        div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(760.0))
            .gap_3()
            .text_sm()
            .text_color(theme.neutral.text_1)
            .child(controls)
            .child(
                div()
                    .text_color(theme.neutral.text_2)
                    .child(format!("任务列表 · {count} 项")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .when(count == 0, |list| {
                        list.child(div().py_4().child("没有匹配的任务，请更改筛选条件。"))
                    })
                    .children(tasks.map(|(title, project, status)| {
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .py_2()
                            .border_t_1()
                            .border_color(theme.neutral.divider)
                            .child(div().flex_1().child(title))
                            .child(
                                div()
                                    .w(px(100.0))
                                    .text_color(theme.neutral.text_2)
                                    .child(PROJECTS[project]),
                            )
                            .child(div().w(px(66.0)).child(STATUSES[status]))
                    })),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Focusable, KeyUpEvent, Keystroke, PlatformInput, TestAppContext, VisualTestContext,
    };
    use liora_components::{AppWindowFrame, PortalLayer};
    use liora_core::{ThemeMode, apply_theme_mode, render_active_popover_in_window};

    struct Surface(Entity<Toolbar>);

    impl Render for Surface {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            render_active_popover_in_window(window, cx);
            AppWindowFrame::new(
                "Filters",
                div().size_full().child(self.0.clone()).child(PortalLayer),
            )
        }
    }

    // Buttons activate on key-up. Include it so the popup uses the native return target.
    fn press(window: &mut VisualTestContext, key: &str) -> Result<(), Box<dyn std::error::Error>> {
        let keystroke =
            window.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os))?;
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
            window.draw(cx).clear(cx);
        });
        Ok(())
    }

    #[test]
    fn toolbar_applies_only_committed_filters_and_restores_trigger_focus()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.new(Toolbar::new);
        let handle = app.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let (projects, summary) = demo.read_with(&app, |this, _| {
            (this.projects.clone(), this.summary_id.clone())
        });
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            window.update(|window, cx| {
                apply_theme_mode(window, cx, mode);
                window.focus(&projects.focus_handle(cx), cx);
                window.draw(cx).clear(cx);
            });
            window.simulate_keystrokes(
                "shift-tab right right left right right right tab down down down",
            );
            press(&mut window, "escape")?;
            window.update(|window, cx| {
                assert!(projects.focus_handle(cx).is_focused(window));
                assert_eq!(projects.read(cx).selected_index(), Some(0));
                assert_eq!(demo.read(cx).matching_tasks(0).count(), 3);
            });
            window.simulate_keystrokes("down down enter tab");
            let trigger = window
                .update(|window, cx| window.focused(cx))
                .ok_or("missing details trigger")?;
            press(&mut window, "enter")?;
            window.update(|_, cx| {
                assert!(is_popover_active(&summary, cx));
                assert_eq!(projects.read(cx).selected_index(), Some(2));
                let rows = demo
                    .read(cx)
                    .matching_tasks(2)
                    .map(|row| row.0)
                    .collect::<Vec<_>>();
                assert_eq!(rows, ["检查键盘导航", "检查输入法切换"]);
            });
            press(&mut window, "escape")?;
            window.update(|window, cx| {
                assert!(!is_popover_active(&summary, cx));
                assert!(trigger.is_focused(window));
            });
            press(&mut window, "space")?;
            window.simulate_keystrokes("shift-tab end enter");
            window.update(|_, cx| {
                assert!(!is_popover_active(&summary, cx));
                assert_eq!(projects.read(cx).selected_index(), Some(3));
                assert_eq!(demo.read(cx).matching_tasks(3).count(), 0);
            });
            window.simulate_keystrokes("tab tab");
            press(&mut window, "space")?;
            window.update(|_, cx| {
                assert_eq!(projects.read(cx).selected_index(), Some(0));
                assert_eq!(demo.read(cx).matching_tasks(0).count(), TASKS.len());
            });
        }
        app.quit();
        Ok(())
    }
}
