use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{
    Card, Segmented, SegmentedOption, Space, Text, Tree, TreeCheckStrategy, TreeNode, toast_info,
};

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    let checkable = cx.new(|_| {
        Tree::new(vec![
            TreeNode::new("docs", "docs")
                .child(TreeNode::new("quick-start", "quick_start.md"))
                .child(TreeNode::new("theme-guide", "theme_guide.md")),
            TreeNode::new("src", "src")
                .child(
                    TreeNode::new("crates", "crates")
                        .child(TreeNode::new("components", "liora-components"))
                        .child(TreeNode::new("theme", "liora-theme")),
                )
                .child(TreeNode::new("apps", "apps")),
        ])
        .show_checkbox(true)
        .multiple(true)
        .on_node_click(|id, _, _| toast_info!("toggled node: {}", id))
    });
    let checkable_for_strategy = checkable.clone();
    let strategy_picker = cx.new(|_| {
        Segmented::new(vec![
            SegmentedOption::new("all", "全选级联"),
            SegmentedOption::new("half", "含中间层级"),
            SegmentedOption::new("leaf", "仅叶子节点"),
            SegmentedOption::new("parent", "满选合并父级"),
            SegmentedOption::new("independent", "独立勾选"),
        ])
        .on_change(move |value, _, cx| {
            let strategy = match value.as_ref() {
                "half" => TreeCheckStrategy::AllWithHalfChecked,
                "leaf" => TreeCheckStrategy::LeafOnly,
                "parent" => TreeCheckStrategy::ParentWhenAllSelected,
                "independent" => TreeCheckStrategy::Independent,
                _ => TreeCheckStrategy::All,
            };
            checkable_for_strategy.update(cx, |tree, cx| tree.set_check_strategy(strategy, cx));
        })
    });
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
        checkable,
        strategy_picker,
    })
    .into()
}

struct TreeDemo {
    tree: Entity<Tree>,
    checkable: Entity<Tree>,
    strategy_picker: Entity<Segmented>,
}

impl Render for TreeDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut selected = self
            .checkable
            .read(cx)
            .selected_keys()
            .iter()
            .map(|k| k.to_string())
            .collect::<Vec<_>>();
        selected.sort();
        let mut half = self
            .checkable
            .read(cx)
            .half_checked_keys()
            .iter()
            .map(|k| k.to_string())
            .collect::<Vec<_>>();
        half.sort();
        let summary = format!(
            "已计入选中 ({}): [{}]  |  中间链路半选 ({}): [{}]",
            selected.len(),
            selected.join(", "),
            half.len(),
            half.join(", ")
        );
        page(
            "Tree 树形控件",
            "用清晰的层级结构展示信息，支持展开折叠、三态级联复选与中间层级选中策略配置。",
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
                    "Checkbox Tree 三态级联与中间层级策略",
                    "部分选中子节点时，所有中间祖先链路呈现半选态；可按需配置中间层级是否计入选中结果。",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(self.strategy_picker.clone())
                            .child(Text::new(summary).wrap())
                            .child(self.checkable.clone()),
                    ),
                )),
        )
    }
}
