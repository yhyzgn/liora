use gpui::{AnyView, App, Context, Entity, IntoElement, Render, Window, prelude::*, px};
use liora_components::layout_helpers::{page, section};
use liora_components::{Divider, Space, Statistic, Text, TreeNode, VirtualizedTree, toast_success};

pub fn render(cx: &mut App) -> AnyView {
    let basic = cx.new(|cx| {
        let tree = VirtualizedTree::new(large_tree(), cx)
            .height(px(420.0))
            .row_height(px(36.0))
            .default_expanded_keys(vec!["dept-0".into(), "dept-0-team-0".into()]);
        // The demo page has a second scroll container outside each tree.
        tree.list_state()
            .set_scroll_handler(|_, _, cx| cx.stop_propagation());
        tree
    });
    // Count flattened rows before interaction, independently of the viewport.
    let initial_visible = basic.read(cx).visible_len();
    cx.new(|cx| VirtualizedTreeDemo {
        initial_visible,
        basic,
        checkable: cx.new(|cx| {
            let tree = VirtualizedTree::new(large_tree(), cx)
                .height(px(420.0))
                .row_height(px(36.0))
                .show_checkbox(true)
                .multiple(true)
                .default_expanded_keys(vec!["dept-1".into(), "dept-1-team-2".into()])
                .default_selected_keys(vec!["dept-1-team-2-member-4".into()])
                .on_node_click(|id, _, _| {
                    toast_success!("VirtualizedTree selected: {}", id);
                });
            tree.list_state()
                .set_scroll_handler(|_, _, cx| cx.stop_propagation());
            tree
        }),
    })
    .into()
}

struct VirtualizedTreeDemo {
    initial_visible: usize,
    basic: Entity<VirtualizedTree>,
    checkable: Entity<VirtualizedTree>,
}

impl Render for VirtualizedTreeDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "VirtualizedTree 虚拟树",
            "只渲染当前可见节点的大型层级树，适合组织架构、文件树和权限树。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(virtualized_tree_metrics(self.initial_visible))
                .child(section(
                    "大型组织树",
                    "展开或收起分支时更新行索引，只为视口和预渲染区域创建行。",
                    self.basic.clone(),
                ))
                .child(section(
                    "多选与回调",
                    "开启 show_checkbox(true) + multiple(true) 后可在大树中多选节点并接收回调。",
                    self.checkable.clone(),
                ))
                .child(Text::new("示例数据包含 40 个部门、每部门 12 个团队、每团队 18 位成员，全部节点不会一次性渲染成元素。")),
        )
    }
}

fn virtualized_tree_metrics(initial_visible: usize) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(Text::new("虚拟化性能表现").bold())
        .child(
            Space::new()
                .gap_lg()
                .wrap()
                .child(Statistic::new("Total nodes", "9,160").icon(liora_icons_lucide::IconName::Network))
                .child(Statistic::new("Initial rows", initial_visible.to_string()).icon(liora_icons_lucide::IconName::Eye))
                .child(Statistic::new("Viewport", "420 px").icon(liora_icons_lucide::IconName::Gauge)),
        )
        .child(Text::new("VirtualizedTree 只 flatten 当前展开分支，并把可见节点交给 ListState；未展开分支不会生成行元素。").wrap())
        .child(Divider::new())
}

fn large_tree() -> Vec<TreeNode> {
    (0..40)
        .map(|dept| {
            let mut node = TreeNode::new(
                format!("dept-{dept}"),
                format!("Department {:02}", dept + 1),
            );
            for team in 0..12 {
                let mut team_node = TreeNode::new(
                    format!("dept-{dept}-team-{team}"),
                    format!("Team {:02}-{:02}", dept + 1, team + 1),
                );
                for member in 0..18 {
                    team_node = team_node.child(TreeNode::new(
                        format!("dept-{dept}-team-{team}-member-{member}"),
                        format!("Member {:02}-{:02}-{:02}", dept + 1, team + 1, member + 1),
                    ));
                }
                node = node.child(team_node);
            }
            node
        })
        .collect()
}
