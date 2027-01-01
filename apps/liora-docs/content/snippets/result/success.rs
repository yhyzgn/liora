//! Show an order confirmation with two follow-up actions.
//! Allow a narrow panel to move the primary action to its own row.

use gpui::IntoElement;
use liora_components::{Button, Result, ResultStatus, Space};

pub fn success_result() -> Result {
    Result::new("成功购买云服务器")
        .status(ResultStatus::Success)
        .sub_title("订单编号：2017182818828182881，请耐心等待审核。")
        .extra(|_, _| {
            Space::new()
                .wrap()
                .gap_md()
                .child(Button::new("返回列表"))
                .child(Button::new("查看详情").primary())
                .into_any_element()
        })
}
