//! Bordered Descriptions with an action area.
//! Long labels share the available width with the corresponding value.

use liora_components::{Button, Descriptions};

pub fn bordered_descriptions() -> Descriptions {
    Descriptions::new()
        .title("用户信息")
        // Use fewer columns for long labels and values.
        .column(2)
        .border(true)
        .extra(Button::new("操作").primary().small())
        .item("用户名", "kooriookami", 1)
        .item("手机号", "18100000000", 1)
        .item("居住地", "苏州市", 1)
        .item("默认收件地址备注", "学校北门值班室代收", 1)
        .item("联系地址", "江苏省苏州市吴中区越溪街道月苑路", 2)
}
