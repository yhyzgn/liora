use gpui::{AnyView, App, Context, Render, Window, div, prelude::*, px};
use liora_components::layout_helpers::{page, section};
use liora_components::{Button, Result, ResultStatus, Space, Text};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| ResultDemo {
        details: false,
        synced: false,
    })
    .into()
}

struct ResultDemo {
    details: bool,
    synced: bool,
}

impl Render for ResultDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keep the same action IDs and order when details or the outcome change.
        let details = self.details;
        let synced = self.synced;
        let owner = cx.weak_entity();
        let (status, title, description) = if synced {
            (
                ResultStatus::Success,
                "同步完成",
                "项目中的全部文档都已保存到云端。",
            )
        } else {
            (
                ResultStatus::Error,
                "项目文档未能全部同步",
                "网络连接中断。本地修改已保存，请检查网络连接后重试。",
            )
        };
        let result = Result::new(title)
            .status(status)
            .sub_title(description)
            .extra(move |_, _| {
                let toggle = owner.clone();
                let retry = owner.clone();
                let actions = div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap_2()
                    .child(
                        Button::new(if details {
                            "收起详情"
                        } else {
                            "查看详情"
                        })
                        .id("result-details")
                        .on_click(move |_, _, cx| {
                            let _ = toggle.update(cx, |demo, cx| {
                                demo.details = !demo.details;
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        Button::new(if synced {
                            "模拟失败"
                        } else {
                            "重新同步"
                        })
                        .id("result-retry")
                        .primary()
                        .on_click(move |_, _, cx| {
                            let _ = retry.update(cx, |demo, cx| {
                                demo.synced = !demo.synced;
                                cx.notify();
                            });
                        }),
                    );
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(actions)
                    .when(details, |s| {
                        s.child(div().text_center().child(Text::new(if synced {
                            "12 份文档已同步"
                        } else {
                            "已完成 10 份，剩余 2 份"
                        })))
                    })
                    .into_any_element()
            });

        page(
            "Result 结果页",
            "先说明结果和下一步，需要时再展开详情。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "失败与恢复",
                    "缩窄窗口，查看详情并重新同步。",
                    div().w_full().max_w(px(420.)).child(result),
                ))
                .child(section(
                    "警告",
                    "仍有事项需要处理。",
                    Result::new("存储空间即将用尽")
                        .status(ResultStatus::Warning)
                        .sub_title("请先清理不再需要的文档。"),
                ))
                .child(section(
                    "信息",
                    "任务还在处理中。",
                    Result::new("已提交申请")
                        .status(ResultStatus::Info)
                        .sub_title("审核完成后会显示处理结果。"),
                ))
                .child(section(
                    "成功",
                    "任务已经完成。",
                    Result::new("文档已导出")
                        .status(ResultStatus::Success)
                        .sub_title("文件已保存到下载目录。"),
                )),
        )
    }
}
