//! 通知系统：屏幕飘字、公告位、系统消息、右侧图标栏。

pub(crate) mod dropscroll;
pub(crate) mod interact;
pub(crate) mod text;

pub(crate) use dropscroll::{send_add, send_persistent_icons, send_remove};
pub(crate) use interact::send_interact_html;
pub(crate) use text::{
    money_message, push_help_notice, push_notice, push_system_message,
    send_sys_notice, NOTICE_TYPE_FLOAT,
};
