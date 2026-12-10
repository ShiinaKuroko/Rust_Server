//! 属性快照：与客户端同步协议直接对接的两个上限。
//!
//! 属性的【计算】在 crate::prop（原厂 CActor::RecalculateProp 的 Rust 版）。
//! 这里只保留同步协议需要的投影，避免 sync 模块依赖整个 ActorProp。
//!
//! 为什么只有两个字段：客户端 SC_SyncProp 里能接受的血蓝上限 selector 是
//! 3（HP_Max）和 5（MP_Max），其余属性要么客户端不认（攻防暴击），
//! 要么走出生包／装备包另发。所以同步层只需要这两个。

use crate::prop::ActorProp;

/// 一次算出来的属性快照（服务端权威值，下发给客户端的就是这些）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorAttributes {
    /// 血量上限（对应 `SACTORPROP_SNYC::base_.nHPMaxCur`）。
    pub hp_max: i32,
    /// 内力上限（对应 `SACTORPROP_SNYC::base_.nMPMaxCur`）。
    pub mp_max: i32,
}

impl From<ActorProp> for ActorAttributes {
    fn from(prop: ActorProp) -> Self {
        Self {
            hp_max: prop.hp_max,
            mp_max: prop.mp_max,
        }
    }
}

impl From<&ActorProp> for ActorAttributes {
    fn from(prop: &ActorProp) -> Self {
        Self::from(*prop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_keeps_only_the_two_caps() {
        let prop = ActorProp {
            hp_max: 533,
            mp_max: 205,
            close_a: 99,
            ..ActorProp::default()
        };
        let attributes = ActorAttributes::from(prop);
        assert_eq!(attributes.hp_max, 533);
        assert_eq!(attributes.mp_max, 205);
    }

    #[test]
    fn reference_projection_matches_value_projection() {
        let prop = ActorProp {
            hp_max: 300,
            mp_max: 400,
            ..ActorProp::default()
        };
        assert_eq!(ActorAttributes::from(&prop), ActorAttributes::from(prop));
    }
}
