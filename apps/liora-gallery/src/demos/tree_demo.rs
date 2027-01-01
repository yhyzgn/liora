use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{Card, Space, Tree, TreeNode, toast_info};

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| TreeDemo {
        tree: cx.new(|_| {
            Tree::new(vec![
                TreeNode::new("1", "一级 1")
                    .child(
                        TreeNode::new("1-1", "二级 1-1")
                            .child(TreeNode::new("1-1-1", "三级 1-1-1"))
                            .child(TreeNode::new("1-1-2", "三级 1-1-2")),
                    )
                    .child(TreeNode::new("1-2", "二级 1-2")),
                TreeNode::new("2", "一级 2")
                    .child(TreeNode::new("2-1", "二级 2-1"))
                    .child(TreeNode::new("2-2", "二级 2-2")),
                TreeNode::new("3", "一级 3")
                    .child(TreeNode::new("3-1", "二级 3-1"))
                    .child(TreeNode::new("3-2", "二级 3-2")),
            ])
        }),
        checkable: cx.new(|_| {
            Tree::new(vec![
                TreeNode::new("docs", "docs").child(TreeNode::new("quick-start", "quick_start.md")),
                TreeNode::new("src", "src").child(TreeNode::new("components", "liora-components")),
            ])
            .show_checkbox(true)
            .multiple(true)
            .on_node_click(|id, _, _| toast_info!("selected node: {}", id))
        }),
    })
    .into()
}

struct TreeDemo {
    tree: Entity<Tree>,
    checkable: Entity<Tree>,
}

impl Render for TreeDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Tree 树形控件",
            "用清晰的层级结构展示信息，可展开或折叠。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "基础用法",
                    // Describe navigation separately from activation and selection.
                    "上下键移动，向右键展开或进入子项，向左键收起或返回父项。回车激活当前行。",
                    Card::new(self.tree.clone()),
                ))
                .child(section(
                    "Checkbox Tree 勾选与多选",
                    "点击复选框切换当前节点，不展开或勾选子节点。",
                    Card::new(self.checkable.clone()),
                )),
        )
    }
}
