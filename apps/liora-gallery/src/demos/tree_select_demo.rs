use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    Card, Segmented, SegmentedOption, Space, Text, TreeCheckStrategy, TreeSelect, TreeSelectNode,
    toast_success,
};

pub fn render(cx: &mut App) -> AnyView {
    let multiple = cx.new(|cx| {
        TreeSelect::new(nodes(), cx)
            .multiple(true)
            .selected(["button", "line_chart"])
            .disabled_keys(["internal"])
            .placeholder("Choose multiple modules")
    });
    let multiple_for_strategy = multiple.clone();
    let strategy_picker = cx.new(|_| {
        Segmented::new(vec![
            SegmentedOption::new("all", "全选级联"),
            SegmentedOption::new("half", "含中间层级"),
            SegmentedOption::new("leaf", "仅叶子"),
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
            multiple_for_strategy.update(cx, |tree, cx| tree.set_check_strategy(strategy, cx));
        })
    });
    cx.new(|cx| TreeSelectDemo {
        single: cx.new(|cx| {
            TreeSelect::new(nodes(), cx)
                .placeholder("Choose documentation page")
                .selected(["quick_start"])
                .on_change(|keys, _, _| toast_success!("selected {:?}", keys))
        }),
        multiple,
        strategy_picker,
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
    strategy_picker: Entity<Segmented>,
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.multiple.read(cx).selected_keys();
        let half = self.multiple.read(cx).half_checked_keys();
        let summary = format!(
            "已计入选中 ({}): [{}]  |  中间链路半选 ({}): [{}]",
            selected.len(),
            selected
                .iter()
                .map(|k| k.as_ref())
                .collect::<Vec<_>>()
                .join(", "),
            half.len(),
            half.iter()
                .map(|k| k.as_ref())
                .collect::<Vec<_>>()
                .join(", ")
        );
        page(
            "TreeSelect 树形选择",
            "点击箭头折叠分支，点击标签选择节点。多选支持三态级联与中间层级选中策略配置。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "单选",
                    "选择后自动收起面板。",
                    Card::new(self.single.clone()),
                ))
                .child(section(
                    "多选、三态级联与禁用节点",
                    "multiple(true) 自动级联并展示父级半选态，可切换中间层级是否计入选中结果，disabled_keys 禁止选择。",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(self.strategy_picker.clone())
                            .child(Text::new(summary).wrap())
                            .child(self.multiple.clone()),
                    ),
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
