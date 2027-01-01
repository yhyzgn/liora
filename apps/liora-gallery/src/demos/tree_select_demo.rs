use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{Card, Space, TreeSelect, TreeSelectNode, toast_success};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| TreeSelectDemo {
        single: cx.new(|cx| {
            TreeSelect::new(nodes(), cx)
                .placeholder("Choose documentation page")
                .selected(["quick_start"])
                .on_change(|keys, _, _| toast_success!("selected {:?}", keys))
        }),
        multiple: cx.new(|cx| {
            TreeSelect::new(nodes(), cx)
                .multiple(true)
                .selected(["button", "line_chart"])
                .disabled_keys(["internal"])
                .placeholder("Choose multiple modules")
        }),
        filterable: cx.new(|cx| {
            TreeSelect::new(nodes(), cx)
                .filterable(true)
                .placeholder("Search docs tree")
        }),
    })
    .into()
}

struct TreeSelectDemo {
    single: Entity<TreeSelect>,
    multiple: Entity<TreeSelect>,
    filterable: Entity<TreeSelect>,
}

fn nodes() -> Vec<TreeSelectNode> {
    vec![
        TreeSelectNode::new("guide", "Guide")
            .child(TreeSelectNode::new("overview", "Overview"))
            .child(TreeSelectNode::new("quick_start", "Quick Start"))
            .child(TreeSelectNode::new("internal", "Internal Draft")),
        TreeSelectNode::new("components", "Components")
            .child(TreeSelectNode::new("button", "Button"))
            .child(TreeSelectNode::new("input", "Input"))
            .child(TreeSelectNode::new("tree_select", "TreeSelect")),
        TreeSelectNode::new("charts", "Charts")
            .child(TreeSelectNode::new("line_chart", "LineChart"))
            .child(TreeSelectNode::new("ring_chart", "RingChart")),
    ]
}

impl Render for TreeSelectDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "TreeSelect 树形选择",
            "点击箭头折叠分支，点击标签选择节点。聚焦触发器时，可用左右方向键收起和展开当前分支。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "单选",
                    "选择后自动收起面板。",
                    Card::new(self.single.clone()),
                ))
                .child(section(
                    "多选与禁用节点",
                    "multiple(true) 允许勾选多个树节点，disabled_keys 禁止选择。",
                    Card::new(self.multiple.clone()),
                ))
                .child(section(
                    "搜索过滤",
                    // The demo keeps the selected IDs while search reveals a collapsed path.
                    "搜索会临时展开匹配路径。清空后恢复原有折叠状态，已选节点保持不变。",
                    Card::new(self.filterable.clone()),
                )),
        )
    }
}
