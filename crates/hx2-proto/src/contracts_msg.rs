//! 由 tools/rustgen/gen_contracts.py 从 Common/DMsgFormat.h 生成，请勿手改。
//! 160 个结构体 / 409 个字段，全部 #[repr(C, packed)] 复刻 VC6 的 #pragma pack(1)。
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

// ===== 源码里的数组长度常量（值见 docs/HX2/P3-Rust架构映射.md 第 5 节）=====
pub const ACTOR_NAME_LEN: usize = 18;
pub const CREATURE_SHORTCUT_BUF_LEN: usize = 138;
pub const GENERAL_NAME_LEN: usize = 32;
pub const enBattleAch_MAX: usize = 10;
pub const enEquipPos_MAX: usize = 20;
pub const enEquipPos_MAX_Client: usize = 13;

use crate::types::{POINT, POINTS};

/// SC_LOGIN_HEAD  (Common/DMsgFormat.h:34)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_LOGIN_HEAD {
    pub m_wKeyRoot: u16,
    pub m_wKeyMain: u16,
}

impl Default for SC_LOGIN_HEAD {
    fn default() -> Self {
        Self {
            m_wKeyRoot: 0,
            m_wKeyMain: 0,
        }
    }
}

/// CS_LOGIN_HEAD  (Common/DMsgFormat.h:56)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_LOGIN_HEAD {
    pub m_wKeyRoot: u16,
    pub m_wKeyMain: u16,
}

impl Default for CS_LOGIN_HEAD {
    fn default() -> Self {
        Self {
            m_wKeyRoot: 0,
            m_wKeyMain: 0,
        }
    }
}

/// SC_SELECTACTOR_HEAD  (Common/DMsgFormat.h:78)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_SELECTACTOR_HEAD {
    pub m_wKeyRoot: u16,
    pub m_wKeyMain: u16,
}

impl Default for SC_SELECTACTOR_HEAD {
    fn default() -> Self {
        Self {
            m_wKeyRoot: 0,
            m_wKeyMain: 0,
        }
    }
}

/// SC_SELECTACTOR_ENTERCODE  (Common/DMsgFormat.h:96)  size=8, base=SC_SELECTACTOR_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_SELECTACTOR_ENTERCODE {
    pub base_: SC_SELECTACTOR_HEAD,
    pub m_dwEnterCode: u32,
}

impl Default for SC_SELECTACTOR_ENTERCODE {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_dwEnterCode: 0,
        }
    }
}

/// CS_SELECTACTOR_HEAD  (Common/DMsgFormat.h:117)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_SELECTACTOR_HEAD {
    pub m_wKeyRoot: u16,
    pub m_wKeyMain: u16,
}

impl Default for CS_SELECTACTOR_HEAD {
    fn default() -> Self {
        Self {
            m_wKeyRoot: 0,
            m_wKeyMain: 0,
        }
    }
}

/// CS_SELECTACTOR_SELECT_HEAD  (Common/DMsgFormat.h:130)  size=94, base=CS_SELECTACTOR_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_SELECTACTOR_SELECT_HEAD {
    pub base_: CS_SELECTACTOR_HEAD,
    pub m_szUserName: [u8; 33],
    pub m_szPassword: [u8; 33],
    pub m_dwSelActorID: u32,
    pub szSerialNO: [u8; 20],
}

impl Default for CS_SELECTACTOR_SELECT_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_szUserName: [0u8; 33],
            m_szPassword: [0u8; 33],
            m_dwSelActorID: 0,
            szSerialNO: [0u8; 20],
        }
    }
}

/// CS_SELECTACTOR_MAC_HEAD  (Common/DMsgFormat.h:160)  size=337, base=CS_SELECTACTOR_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_SELECTACTOR_MAC_HEAD {
    pub base_: CS_SELECTACTOR_HEAD,
    pub m_MACBuf: [u8; 128],
    pub BuffHD: [u8; 64],
    pub RandChar16_V: [u8; 16],
    pub szSerialNO: [u8; 20],
    pub m_dwUserID: u32,
    pub BuffBios: [u8; 64],
    pub m_dwActorID: u32,
    pub BuffCpu: [u8; 32],
    pub lQQFlag: u8,
}

impl Default for CS_SELECTACTOR_MAC_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_MACBuf: [0u8; 128],
            BuffHD: [0u8; 64],
            RandChar16_V: [0u8; 16],
            szSerialNO: [0u8; 20],
            m_dwUserID: 0,
            BuffBios: [0u8; 64],
            m_dwActorID: 0,
            BuffCpu: [0u8; 32],
            lQQFlag: 0,
        }
    }
}

/// SC_THING_HEAD  (Common/DMsgFormat.h:192)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_THING_HEAD {
    pub m_wKeyRoot: u16,
    pub m_wKeyMain: u16,
}

impl Default for SC_THING_HEAD {
    fn default() -> Self {
        Self {
            m_wKeyRoot: 0,
            m_wKeyMain: 0,
        }
    }
}

/// SC_THING_PRIVATE_HEAD  (Common/DMsgFormat.h:205)  size=16, base=SC_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_THING_PRIVATE_HEAD {
    pub base_: SC_THING_HEAD,
    pub m_uidThing: i64,
    pub m_wThingClassID: u16,
    pub m_wReserved: u16,
}

impl Default for SC_THING_PRIVATE_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_uidThing: 0,
            m_wThingClassID: 0,
            m_wReserved: 0,
        }
    }
}

/// SC_THING_PRIVATE_MULTI_HEAD  (Common/DMsgFormat.h:222)  size=8, base=SC_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_THING_PRIVATE_MULTI_HEAD {
    pub base_: SC_THING_HEAD,
    pub m_wThingClassID: u16,
    pub m_wNum: u16,
}

impl Default for SC_THING_PRIVATE_MULTI_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_wThingClassID: 0,
            m_wNum: 0,
        }
    }
}

/// SC_THING_PUBLIC_HEAD  (Common/DMsgFormat.h:239)  size=16, base=SC_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_THING_PUBLIC_HEAD {
    pub base_: SC_THING_HEAD,
    pub m_uidThing: i64,
    pub m_wThingClassID: u16,
    pub m_wReserved: u16,
}

impl Default for SC_THING_PUBLIC_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_uidThing: 0,
            m_wThingClassID: 0,
            m_wReserved: 0,
        }
    }
}

/// SC_THING_ACTION_HEAD  (Common/DMsgFormat.h:256)  size=14, base=SC_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_THING_ACTION_HEAD {
    pub base_: SC_THING_HEAD,
    pub m_uidThing: i64,
    pub m_wKeySub: u16,
}

impl Default for SC_THING_ACTION_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_uidThing: 0,
            m_wKeySub: 0,
        }
    }
}

/// SC_Endure_Change  (Common/DMsgFormat.h:271)  size=3
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_Endure_Change {
    pub chPos: u8,
    pub wEndureRank: u16,
}

impl Default for SC_Endure_Change {
    fn default() -> Self {
        Self {
            chPos: 0,
            wEndureRank: 0,
        }
    }
}

/// SC_THING_CHANAGEMAP_HEAD  (Common/DMsgFormat.h:284)  size=29, base=SC_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_THING_CHANAGEMAP_HEAD {
    pub base_: SC_THING_HEAD,
    pub m_dwChangeMode: u32,
    pub m_nMapID: i32,
    pub m_ptWorld: POINT,
    pub m_nDynamMapID: i32,
    pub m_bServerID: u8,
    pub m_dwVersion: u32,
}

impl Default for SC_THING_CHANAGEMAP_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_dwChangeMode: 0,
            m_nMapID: 0,
            m_ptWorld: Default::default(),
            m_nDynamMapID: 0,
            m_bServerID: 0,
            m_dwVersion: 0,
        }
    }
}

/// SC_ChangeMap_Zone  (Common/DMsgFormat.h:308)  size=79, base=SC_THING_CHANAGEMAP_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ChangeMap_Zone {
    pub base_: SC_THING_CHANAGEMAP_HEAD,
    pub szIP: [u8; GENERAL_NAME_LEN],
    pub wPort: u16,
    pub ValidationCode: [u32; 4],
}

impl Default for SC_ChangeMap_Zone {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            szIP: [0u8; GENERAL_NAME_LEN],
            wPort: 0,
            ValidationCode: [0u32; 4],
        }
    }
}

/// SC_Select  (Common/DMsgFormat.h:325)  size=20, base=SC_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_Select {
    pub base_: SC_THING_HEAD,
    pub ValidationCode: [u32; 4],
}

impl Default for SC_Select {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            ValidationCode: [0u32; 4],
        }
    }
}

/// SC_Loading  (Common/DMsgFormat.h:338)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_Loading {
    pub byType: u8,
}

impl Default for SC_Loading {
    fn default() -> Self {
        Self {
            byType: 0,
        }
    }
}

/// SC_Monitor  (Common/DMsgFormat.h:350)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_Monitor {
    pub chType: u8,
}

impl Default for SC_Monitor {
    fn default() -> Self {
        Self {
            chType: 0,
        }
    }
}

/// CS_THING_HEAD  (Common/DMsgFormat.h:365)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_THING_HEAD {
    pub m_wKeyRoot: u16,
    pub m_wKeyMain: u16,
}

impl Default for CS_THING_HEAD {
    fn default() -> Self {
        Self {
            m_wKeyRoot: 0,
            m_wKeyMain: 0,
        }
    }
}

/// CS_ACTION_HEAD  (Common/DMsgFormat.h:378)  size=6, base=CS_THING_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ACTION_HEAD {
    pub base_: CS_THING_HEAD,
    pub m_wKeySub: u16,
}

impl Default for CS_ACTION_HEAD {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_wKeySub: 0,
        }
    }
}

/// CS_ACTION_HEAD_EX  (Common/DMsgFormat.h:398)  size=10, base=CS_ACTION_HEAD
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ACTION_HEAD_EX {
    pub base_: CS_ACTION_HEAD,
    pub m_dwTimeTick: u32,
}

impl Default for CS_ACTION_HEAD_EX {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            m_dwTimeTick: 0,
        }
    }
}

/// SC_MSG_PLAYERLOGOUT_CONTEXT  (Common/DMsgFormat.h:420)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_PLAYERLOGOUT_CONTEXT {
    pub dwStateFlag: u32,
    pub dwTimeLeft: u32,
}

impl Default for SC_MSG_PLAYERLOGOUT_CONTEXT {
    fn default() -> Self {
        Self {
            dwStateFlag: 0,
            dwTimeLeft: 0,
        }
    }
}

/// SC_MSG_CLEAN_SHOW_CONTEXT  (Common/DMsgFormat.h:438)  size=91
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_CLEAN_SHOW_CONTEXT {
    pub stShowRes: [SHOWRES; enEquipPos_MAX_Client],
}

impl Default for SC_MSG_CLEAN_SHOW_CONTEXT {
    fn default() -> Self {
        Self {
            stShowRes: std::array::from_fn(|_| Default::default()),
        }
    }
}

/// SHOWRES  (Common/DMsgFormat.h:440)  size=7
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SHOWRES {
    pub dwGoodsID: u32,
    pub aEquipedColor: [u8; 3],
}

impl Default for SHOWRES {
    fn default() -> Self {
        Self {
            dwGoodsID: 0,
            aEquipedColor: [0u8; 3],
        }
    }
}

/// SC_MAGICRELIVE_CONTEXT  (Common/DMsgFormat.h:461)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MAGICRELIVE_CONTEXT {
    pub uidMagicer: i64,
}

impl Default for SC_MAGICRELIVE_CONTEXT {
    fn default() -> Self {
        Self {
            uidMagicer: 0,
        }
    }
}

/// CS_MAGICRELIVE_CONTEXT  (Common/DMsgFormat.h:471)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_MAGICRELIVE_CONTEXT {
    pub uidMagicer: i64,
    pub bAgree: i32,
}

impl Default for CS_MAGICRELIVE_CONTEXT {
    fn default() -> Self {
        Self {
            uidMagicer: 0,
            bAgree: 0,
        }
    }
}

/// SC_RELIVE_TIME_CONTEXT  (Common/DMsgFormat.h:489)  size=16
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_RELIVE_TIME_CONTEXT {
    pub nReliveTimeLeft: i32,
    pub nStaticMapID: i32,
    pub ptReliveLoc: POINT,
}

impl Default for SC_RELIVE_TIME_CONTEXT {
    fn default() -> Self {
        Self {
            nReliveTimeLeft: 0,
            nStaticMapID: 0,
            ptReliveLoc: Default::default(),
        }
    }
}

/// CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT  (Common/DMsgFormat.h:507)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT {
    pub uidMaster: i64,
}

impl Default for CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT {
    fn default() -> Self {
        Self {
            uidMaster: 0,
        }
    }
}

/// SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT  (Common/DMsgFormat.h:517)  size=216
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT {
    pub uidMaster: i64,
    pub uidEquip: [i64; enEquipPos_MAX],
    pub wClose_A: u16,
    pub wPowder_A: u16,
    pub wMagic_A: u16,
    pub wBuilder_A: u16,
    pub wCommA_Time: u16,
    pub nClose_D: u16,
    pub nPowder_D: u16,
    pub nMagic_D: u16,
    pub nBuilder_D: u16,
    pub nAll_D: u16,
    pub nClose_Dead: u16,
    pub nPowder_Dead: u16,
    pub nMagic_Dead: u16,
    pub nBuilder_Dead: u16,
    pub nClose_Dead_L: i16,
    pub nPowder_Dead_L: i16,
    pub nMagic_Dead_L: i16,
    pub nBuilder_Dead_L: i16,
    pub nDead_Def: u16,
    pub nDead_Hurt: u16,
    pub wHit: u16,
    pub wMiss: u16,
    pub dwContainerID_Equip: u32,
}

impl Default for SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT {
    fn default() -> Self {
        Self {
            uidMaster: 0,
            uidEquip: [0i64; enEquipPos_MAX],
            wClose_A: 0,
            wPowder_A: 0,
            wMagic_A: 0,
            wBuilder_A: 0,
            wCommA_Time: 0,
            nClose_D: 0,
            nPowder_D: 0,
            nMagic_D: 0,
            nBuilder_D: 0,
            nAll_D: 0,
            nClose_Dead: 0,
            nPowder_Dead: 0,
            nMagic_Dead: 0,
            nBuilder_Dead: 0,
            nClose_Dead_L: 0,
            nPowder_Dead_L: 0,
            nMagic_Dead_L: 0,
            nBuilder_Dead_L: 0,
            nDead_Def: 0,
            nDead_Hurt: 0,
            wHit: 0,
            wMiss: 0,
            dwContainerID_Equip: 0,
        }
    }
}

/// CS_USEMEDICAMENT_CONTEXT  (Common/DMsgFormat.h:567)  size=24
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_USEMEDICAMENT_CONTEXT {
    pub uidMedicament: i64,
    pub uidTarget: i64,
    pub ptTarget: POINTS,
    pub nPos: i32,
}

impl Default for CS_USEMEDICAMENT_CONTEXT {
    fn default() -> Self {
        Self {
            uidMedicament: 0,
            uidTarget: 0,
            ptTarget: Default::default(),
            nPos: 0,
        }
    }
}

/// CS_GoodsUse_LUA  (Common/DMsgFormat.h:589)  size=25
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_GoodsUse_LUA {
    pub uidGoods: i64,
    pub uidTarget: i64,
    pub nTarget_MapID: i32,
    pub ptTarget: POINTS,
    pub nPos: u8,
}

impl Default for CS_GoodsUse_LUA {
    fn default() -> Self {
        Self {
            uidGoods: 0,
            uidTarget: 0,
            nTarget_MapID: 0,
            ptTarget: Default::default(),
            nPos: 0,
        }
    }
}

/// SC_MSG_CONJURE_CONTEXT  (Common/DMsgFormat.h:618)  size=20
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_CONJURE_CONTEXT {
    pub uidMaster: i64,
    pub uidChief: i64,
    pub dwPawnCount: u32,
}

impl Default for SC_MSG_CONJURE_CONTEXT {
    fn default() -> Self {
        Self {
            uidMaster: 0,
            uidChief: 0,
            dwPawnCount: 0,
        }
    }
}

/// CS_MSG_CONJURE_CONTEXT  (Common/DMsgFormat.h:626)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_MSG_CONJURE_CONTEXT {
    pub uidMaster: i64,
}

impl Default for CS_MSG_CONJURE_CONTEXT {
    fn default() -> Self {
        Self {
            uidMaster: 0,
        }
    }
}

/// SC_MSG_LOOK_ACTOR_DATA_CONTEXT  (Common/DMsgFormat.h:642)  size=55
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_LOOK_ACTOR_DATA_CONTEXT {
    pub uidActor: i64,
    pub dwStaticMapID: u16,
    pub dwDynamicMapID: u16,
    pub ptLoc: POINTS,
    pub nCurActState: u8,
    pub nHPCur: u16,
    pub nHPMaxCur: u16,
    pub nMPCur: u16,
    pub nMPMaxCur: u16,
    pub nSex: u8,
    pub nCampID: u8,
    pub nExploitLevel: u8,
    pub nClanID: i32,
    pub nIsFighting: u8,
    pub nActorDBID: i32,
    pub szName: [u8; ACTOR_NAME_LEN],
}

impl Default for SC_MSG_LOOK_ACTOR_DATA_CONTEXT {
    fn default() -> Self {
        Self {
            uidActor: 0,
            dwStaticMapID: 0,
            dwDynamicMapID: 0,
            ptLoc: Default::default(),
            nCurActState: 0,
            nHPCur: 0,
            nHPMaxCur: 0,
            nMPCur: 0,
            nMPMaxCur: 0,
            nSex: 0,
            nCampID: 0,
            nExploitLevel: 0,
            nClanID: 0,
            nIsFighting: 0,
            nActorDBID: 0,
            szName: [0u8; ACTOR_NAME_LEN],
        }
    }
}

/// CS_MSG_LOOK_ACTOR_DATA_CONTEXT  (Common/DMsgFormat.h:675)  size=20
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_MSG_LOOK_ACTOR_DATA_CONTEXT {
    pub dwActorDBID: [u32; 5],
}

impl Default for CS_MSG_LOOK_ACTOR_DATA_CONTEXT {
    fn default() -> Self {
        Self {
            dwActorDBID: [0u32; 5],
        }
    }
}

/// SC_MSG_PEERAGE  (Common/DMsgFormat.h:690)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_PEERAGE {
    pub wExploitLevel: u16,
    pub wPeerageLevel: u16,
    pub nNextExploit: i32,
}

impl Default for SC_MSG_PEERAGE {
    fn default() -> Self {
        Self {
            wExploitLevel: 0,
            wPeerageLevel: 0,
            nNextExploit: 0,
        }
    }
}

/// SC_MSG_CONTAINER  (Common/DMsgFormat.h:713)  size=16
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_CONTAINER {
    pub nCMD: i32,
    pub nContainerID: i32,
    pub nCSize: i32,
    pub nLocation: i32,
}

impl Default for SC_MSG_CONTAINER {
    fn default() -> Self {
        Self {
            nCMD: 0,
            nContainerID: 0,
            nCSize: 0,
            nLocation: 0,
        }
    }
}

/// SC_Observer_Loc  (Common/DMsgFormat.h:732)  size=13
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_Observer_Loc {
    pub dwKey: u32,
    pub nClass: u8,
    pub nSubClass: u8,
    pub wMapID: u16,
    pub ptsNew: POINTS,
    pub nNameLen: u8,
}

impl Default for SC_Observer_Loc {
    fn default() -> Self {
        Self {
            dwKey: 0,
            nClass: 0,
            nSubClass: 0,
            wMapID: 0,
            ptsNew: Default::default(),
            nNameLen: 0,
        }
    }
}

/// CS_MSG_SHORTCUT_CONTEXT  (Common/DMsgFormat.h:758)  size=138
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_MSG_SHORTCUT_CONTEXT {
    pub szShortcutBuf: [u8; CREATURE_SHORTCUT_BUF_LEN],
}

impl Default for CS_MSG_SHORTCUT_CONTEXT {
    fn default() -> Self {
        Self {
            szShortcutBuf: [0u8; CREATURE_SHORTCUT_BUF_LEN],
        }
    }
}

/// MSG_LAND_TYPE  (Common/DMsgFormat.h:776)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct MSG_LAND_TYPE {
    pub nCMD: i32,
}

impl Default for MSG_LAND_TYPE {
    fn default() -> Self {
        Self {
            nCMD: 0,
        }
    }
}

/// SC_MSG_LAND_INFO  (Common/DMsgFormat.h:791)  size=8, base=MSG_LAND_TYPE
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_LAND_INFO {
    pub base_: MSG_LAND_TYPE,
    pub nNum: i32,
}

impl Default for SC_MSG_LAND_INFO {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nNum: 0,
        }
    }
}

/// SLAND_INFO  (Common/DMsgFormat.h:803)  size=56
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLAND_INFO {
    pub nLandID: i32,
    pub ptLoc: POINTS,
    pub szName: [u8; GENERAL_NAME_LEN],
    pub nRightTL: i32,
    pub nBPType: i32,
    pub nWareHSize: i32,
    pub nResNum: i32,
}

impl Default for SLAND_INFO {
    fn default() -> Self {
        Self {
            nLandID: 0,
            ptLoc: Default::default(),
            szName: [0u8; GENERAL_NAME_LEN],
            nRightTL: 0,
            nBPType: 0,
            nWareHSize: 0,
            nResNum: 0,
        }
    }
}

/// SRES_INFO  (Common/DMsgFormat.h:820)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRES_INFO {
    pub nGoodsID: i32,
    pub nNum: i32,
}

impl Default for SRES_INFO {
    fn default() -> Self {
        Self {
            nGoodsID: 0,
            nNum: 0,
        }
    }
}

/// SC_SuitInfo  (Common/DMsgFormat.h:837)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_SuitInfo {
    pub bSuitNum: u8,
}

impl Default for SC_SuitInfo {
    fn default() -> Self {
        Self {
            bSuitNum: 0,
        }
    }
}

/// CS_THROWGOODS_CONTEXT  (Common/DMsgFormat.h:855)  size=20
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_THROWGOODS_CONTEXT {
    pub uidGoods: i64,
    pub ptTile: POINTS,
    pub nContainerID: i32,
    pub nPos: i32,
}

impl Default for CS_THROWGOODS_CONTEXT {
    fn default() -> Self {
        Self {
            uidGoods: 0,
            ptTile: Default::default(),
            nContainerID: 0,
            nPos: 0,
        }
    }
}

/// CS_GiveMoney_Context  (Common/DMsgFormat.h:874)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_GiveMoney_Context {
    pub uidActor: i64,
    pub nMoneyNum: i32,
}

impl Default for CS_GiveMoney_Context {
    fn default() -> Self {
        Self {
            uidActor: 0,
            nMoneyNum: 0,
        }
    }
}

/// CS_PlayerLogout  (Common/DMsgFormat.h:892)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_PlayerLogout {
    pub nFlag: i32,
}

impl Default for CS_PlayerLogout {
    fn default() -> Self {
        Self {
            nFlag: 0,
        }
    }
}

/// CS_PointCenter  (Common/DMsgFormat.h:908)  size=49
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_PointCenter {
    pub nFlag: i32,
    pub dwPoint: u32,
    pub PSWBuffer: [u8; 41],
}

impl Default for CS_PointCenter {
    fn default() -> Self {
        Self {
            nFlag: 0,
            dwPoint: 0,
            PSWBuffer: [0u8; 41],
        }
    }
}

/// SC_PointCenter  (Common/DMsgFormat.h:927)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_PointCenter {
    pub dwCenterPoint: u32,
}

impl Default for SC_PointCenter {
    fn default() -> Self {
        Self {
            dwCenterPoint: 0,
        }
    }
}

/// SC_CrtInfo  (Common/DMsgFormat.h:942)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_CrtInfo {
    pub chType: u8,
    pub nCtrID: i32,
}

impl Default for SC_CrtInfo {
    fn default() -> Self {
        Self {
            chType: 0,
            nCtrID: 0,
        }
    }
}

/// SC_CrtMove  (Common/DMsgFormat.h:959)  size=6, base=SC_CrtInfo
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_CrtMove {
    pub base_: SC_CrtInfo,
    pub chLen: u8,
}

impl Default for SC_CrtMove {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            chLen: 0,
        }
    }
}

/// SC_SyncProp  (Common/DMsgFormat.h:975)  size=11, base=SC_CrtInfo
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_SyncProp {
    pub base_: SC_CrtInfo,
    pub byNum: u8,
    pub byPropID: u8,
    pub nValue: i32,
}

impl Default for SC_SyncProp {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byNum: 0,
            byPropID: 0,
            nValue: 0,
        }
    }
}

/// SC_PropPair  (Common/DMsgFormat.h:991)  size=3
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_PropPair {
    pub byPropID: u8,
    pub wValue: u16,
}

impl Default for SC_PropPair {
    fn default() -> Self {
        Self {
            byPropID: 0,
            wValue: 0,
        }
    }
}

/// SC_SyncMultiProp  (Common/DMsgFormat.h:1009)  size=6, base=SC_CrtInfo
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_SyncMultiProp {
    pub base_: SC_CrtInfo,
    pub byNum: u8,
}

impl Default for SC_SyncMultiProp {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byNum: 0,
        }
    }
}

/// SC_ColdSync  (Common/DMsgFormat.h:1027)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ColdSync {
    pub chType: u8,
    pub lColdDownID: i32,
}

impl Default for SC_ColdSync {
    fn default() -> Self {
        Self {
            chType: 0,
            lColdDownID: 0,
        }
    }
}

/// CS_SyncLoc  (Common/DMsgFormat.h:1045)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_SyncLoc {
    pub uidActor: i64,
}

impl Default for CS_SyncLoc {
    fn default() -> Self {
        Self {
            uidActor: 0,
        }
    }
}

/// CS_Monitor  (Common/DMsgFormat.h:1061)  size=3
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_Monitor {
    pub chType: u8,
    pub wLen: u16,
}

impl Default for CS_Monitor {
    fn default() -> Self {
        Self {
            chType: 0,
            wLen: 0,
        }
    }
}

/// SC_ROOM_HEAD  (Common/DMsgFormat.h:1078)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_HEAD {
    pub wKeyRoot: u16,
}

impl Default for SC_ROOM_HEAD {
    fn default() -> Self {
        Self {
            wKeyRoot: 0,
        }
    }
}

/// ROOM_MainKey  (Common/DMsgFormat.h:1089)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ROOM_MainKey {
    pub byKeyMain: u8,
}

impl Default for ROOM_MainKey {
    fn default() -> Self {
        Self {
            byKeyMain: 0,
        }
    }
}

/// SC_ROOM_Info  (Common/DMsgFormat.h:1100)  size=7
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_Info {
    pub dwRoomID: u32,
    pub byActorLimit: u8,
    pub byEmperyNum: u8,
    pub byFederationNum: u8,
}

impl Default for SC_ROOM_Info {
    fn default() -> Self {
        Self {
            dwRoomID: 0,
            byActorLimit: 0,
            byEmperyNum: 0,
            byFederationNum: 0,
        }
    }
}

/// SC_ROOM_List  (Common/DMsgFormat.h:1116)  size=39, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_List {
    pub base_: ROOM_MainKey,
    pub byIsConfront: u8,
    pub byActorLimit: u8,
    pub byActorMin: u8,
    pub szEName: [u8; GENERAL_NAME_LEN],
    pub wRoomNum: u16,
    pub byTeamOnly: u8,
}

impl Default for SC_ROOM_List {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byIsConfront: 0,
            byActorLimit: 0,
            byActorMin: 0,
            szEName: [0u8; GENERAL_NAME_LEN],
            wRoomNum: 0,
            byTeamOnly: 0,
        }
    }
}

/// SC_ROOM_AddRoom  (Common/DMsgFormat.h:1143)  size=8, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_AddRoom {
    pub base_: ROOM_MainKey,
    pub ROOMInfo: SC_ROOM_Info,
}

impl Default for SC_ROOM_AddRoom {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            ROOMInfo: Default::default(),
        }
    }
}

/// SC_ROOM_DeleteRoom  (Common/DMsgFormat.h:1154)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_DeleteRoom {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
}

impl Default for SC_ROOM_DeleteRoom {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
        }
    }
}

/// SC_ROOM_SetRoom  (Common/DMsgFormat.h:1166)  size=6, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_SetRoom {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub byActorLimit: u8,
}

impl Default for SC_ROOM_SetRoom {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            byActorLimit: 0,
        }
    }
}

/// SC_ROOM_UpdateNum  (Common/DMsgFormat.h:1182)  size=7, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_UpdateNum {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub byEmperyNum: u8,
    pub byFederationNum: u8,
}

impl Default for SC_ROOM_UpdateNum {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            byEmperyNum: 0,
            byFederationNum: 0,
        }
    }
}

/// SRoomActor  (Common/DMsgFormat.h:1200)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRoomActor {
    pub dwActorID: u32,
    pub byNameLen: u8,
}

impl Default for SRoomActor {
    fn default() -> Self {
        Self {
            dwActorID: 0,
            byNameLen: 0,
        }
    }
}

/// SRoomActor_Center  (Common/DMsgFormat.h:1214)  size=6, base=SRoomActor
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRoomActor_Center {
    pub base_: SRoomActor,
    pub byCampID: u8,
}

impl Default for SRoomActor_Center {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byCampID: 0,
        }
    }
}

/// SC_ROOM_HeroJoin  (Common/DMsgFormat.h:1227)  size=7, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_HeroJoin {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub nMasterCamp: u8,
    pub byActorNum: u8,
}

impl Default for SC_ROOM_HeroJoin {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            nMasterCamp: 0,
            byActorNum: 0,
        }
    }
}

/// SC_ROOM_JoinActor  (Common/DMsgFormat.h:1247)  size=10, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_JoinActor {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub RoomActor: SRoomActor,
}

impl Default for SC_ROOM_JoinActor {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            RoomActor: Default::default(),
        }
    }
}

/// SC_ROOM_QuitActor  (Common/DMsgFormat.h:1260)  size=13, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_QuitActor {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub dwActorID: u32,
    pub bIsKit: i32,
}

impl Default for SC_ROOM_QuitActor {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            dwActorID: 0,
            bIsKit: 0,
        }
    }
}

/// SC_ROOM_Star  (Common/DMsgFormat.h:1277)  size=3, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_Star {
    pub base_: ROOM_MainKey,
    pub byTime: u8,
    pub bCanQuit: u8,
}

impl Default for SC_ROOM_Star {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byTime: 0,
            bCanQuit: 0,
        }
    }
}

/// SROOM_Chat  (Common/DMsgFormat.h:1292)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SROOM_Chat {
    pub dwActorID: u32,
    pub byStrLen: u8,
}

impl Default for SROOM_Chat {
    fn default() -> Self {
        Self {
            dwActorID: 0,
            byStrLen: 0,
        }
    }
}

/// SC_ROOM_Chat  (Common/DMsgFormat.h:1307)  size=6, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_Chat {
    pub base_: ROOM_MainKey,
    pub RooMChat: SROOM_Chat,
}

impl Default for SC_ROOM_Chat {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            RooMChat: Default::default(),
        }
    }
}

/// SC_ROOM_Clean  (Common/DMsgFormat.h:1318)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_Clean {
    pub base_: ROOM_MainKey,
}

impl Default for SC_ROOM_Clean {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// SC_ROOM_Error  (Common/DMsgFormat.h:1327)  size=2, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_Error {
    pub base_: ROOM_MainKey,
    pub byErrorCode: u8,
}

impl Default for SC_ROOM_Error {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byErrorCode: 0,
        }
    }
}

/// CS_ROOM_HEAD  (Common/DMsgFormat.h:1340)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_HEAD {
    pub wKeyRoot: u16,
}

impl Default for CS_ROOM_HEAD {
    fn default() -> Self {
        Self {
            wKeyRoot: 0,
        }
    }
}

/// CS_ROOM_CreateRoom  (Common/DMsgFormat.h:1351)  size=2, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_CreateRoom {
    pub base_: ROOM_MainKey,
    pub byActorLimit: u8,
}

impl Default for CS_ROOM_CreateRoom {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byActorLimit: 0,
        }
    }
}

/// CS_ROOM_HeroJoin  (Common/DMsgFormat.h:1363)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_HeroJoin {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
}

impl Default for CS_ROOM_HeroJoin {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
        }
    }
}

/// CS_ROOM_QuitRoom  (Common/DMsgFormat.h:1375)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_QuitRoom {
    pub base_: ROOM_MainKey,
}

impl Default for CS_ROOM_QuitRoom {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// CS_ROOM_Exit  (Common/DMsgFormat.h:1386)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_Exit {
    pub base_: ROOM_MainKey,
}

impl Default for CS_ROOM_Exit {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// CS_ROOM_SetRoom  (Common/DMsgFormat.h:1395)  size=2, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_SetRoom {
    pub base_: ROOM_MainKey,
    pub byActorLimit: u8,
}

impl Default for CS_ROOM_SetRoom {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byActorLimit: 0,
        }
    }
}

/// CS_ROOM_Kick  (Common/DMsgFormat.h:1407)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_Kick {
    pub base_: ROOM_MainKey,
    pub dwActorID: u32,
}

impl Default for CS_ROOM_Kick {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwActorID: 0,
        }
    }
}

/// CS_ROOM_Star  (Common/DMsgFormat.h:1419)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_Star {
    pub base_: ROOM_MainKey,
}

impl Default for CS_ROOM_Star {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// CS_ROOM_Chat  (Common/DMsgFormat.h:1428)  size=2, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_Chat {
    pub base_: ROOM_MainKey,
    pub byStrLen: u8,
}

impl Default for CS_ROOM_Chat {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byStrLen: 0,
        }
    }
}

/// stListRoomInfo  (Common/DMsgFormat.h:1446)  size=50
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct stListRoomInfo {
    pub dwRoomID: u32,
    pub szLeaderName: [u8; 18],
    pub lHighLevel: i32,
    pub lHighArenaLevel: i32,
    pub lMode: i32,
    pub lMaxNum: [i32; 2],
    pub lCash: i32,
    pub bIsFull: i32,
}

impl Default for stListRoomInfo {
    fn default() -> Self {
        Self {
            dwRoomID: 0,
            szLeaderName: [0u8; 18],
            lHighLevel: 0,
            lHighArenaLevel: 0,
            lMode: 0,
            lMaxNum: [0i32; 2],
            lCash: 0,
            bIsFull: 0,
        }
    }
}

/// stRoomActorInfo  (Common/DMsgFormat.h:1463)  size=54
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct stRoomActorInfo {
    pub dwActorID: u32,
    pub szName: [u8; 18],
    pub lLevel: i32,
    pub lArenaLevel: i32,
    pub bIsReady: i32,
    pub bClosed: i32,
    pub lWin: i32,
    pub lLose: i32,
    pub lKill: i32,
    pub lKilled: i32,
}

impl Default for stRoomActorInfo {
    fn default() -> Self {
        Self {
            dwActorID: 0,
            szName: [0u8; 18],
            lLevel: 0,
            lArenaLevel: 0,
            bIsReady: 0,
            bClosed: 0,
            lWin: 0,
            lLose: 0,
            lKill: 0,
            lKilled: 0,
        }
    }
}

/// stRoomActorInfo_ex  (Common/DMsgFormat.h:1481)  size=62, base=stRoomActorInfo
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct stRoomActorInfo_ex {
    pub base_: stRoomActorInfo,
    pub dwServerID: u32,
    pub bCost: i32,
}

impl Default for stRoomActorInfo_ex {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwServerID: 0,
            bCost: 0,
        }
    }
}

/// CS_ROOM_ARENA_REG  (Common/DMsgFormat.h:1494)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_REG {
    pub base_: ROOM_MainKey,
}

impl Default for CS_ROOM_ARENA_REG {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// CS_ROOM_ARENA_UNREG  (Common/DMsgFormat.h:1503)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_UNREG {
    pub base_: ROOM_MainKey,
}

impl Default for CS_ROOM_ARENA_UNREG {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// SC_ROOM_ARENA_ROOMLIST  (Common/DMsgFormat.h:1512)  size=9, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_ROOMLIST {
    pub base_: ROOM_MainKey,
    pub dwRoomNum: u32,
    pub bAddList: i32,
}

impl Default for SC_ROOM_ARENA_ROOMLIST {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomNum: 0,
            bAddList: 0,
        }
    }
}

/// SC_ROOM_ARENA_ADDROOM  (Common/DMsgFormat.h:1526)  size=51, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_ADDROOM {
    pub base_: ROOM_MainKey,
    pub info: stListRoomInfo,
}

impl Default for SC_ROOM_ARENA_ADDROOM {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            info: Default::default(),
        }
    }
}

/// SC_ROOM_ARENA_DELROOM  (Common/DMsgFormat.h:1536)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_DELROOM {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
}

impl Default for SC_ROOM_ARENA_DELROOM {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
        }
    }
}

/// CS_ROOM_ARENA_ENTERROOM  (Common/DMsgFormat.h:1547)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ENTERROOM {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
}

impl Default for CS_ROOM_ARENA_ENTERROOM {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
        }
    }
}

/// CS_ROOM_ARENA_CREATEROOM  (Common/DMsgFormat.h:1558)  size=1, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_CREATEROOM {
    pub base_: ROOM_MainKey,
}

impl Default for CS_ROOM_ARENA_CREATEROOM {
    fn default() -> Self {
        Self {
            base_: Default::default(),
        }
    }
}

/// SC_ROOM_ARENA_ENTERROOM  (Common/DMsgFormat.h:1567)  size=25, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_ENTERROOM {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub dwBlueNum: u32,
    pub dwRedNum: u32,
    pub dwMode: u32,
    pub dwCash: u32,
    pub dwLeaderID: u32,
}

impl Default for SC_ROOM_ARENA_ENTERROOM {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            dwBlueNum: 0,
            dwRedNum: 0,
            dwMode: 0,
            dwCash: 0,
            dwLeaderID: 0,
        }
    }
}

/// SC_ROOM_ARENA_ROOMRESET  (Common/DMsgFormat.h:1588)  size=10, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_ROOMRESET {
    pub base_: ROOM_MainKey,
    pub bResetReady: i32,
    pub byReason: u8,
    pub dwReasonDetail: u32,
}

impl Default for SC_ROOM_ARENA_ROOMRESET {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            bResetReady: 0,
            byReason: 0,
            dwReasonDetail: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_POS  (Common/DMsgFormat.h:1603)  size=17, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_POS {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub bOpen: i32,
    pub lList: i32,
    pub lIndex: i32,
}

impl Default for CS_ROOM_ARENA_ROOM_POS {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            bOpen: 0,
            lList: 0,
            lIndex: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_SIT  (Common/DMsgFormat.h:1620)  size=13, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_SIT {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub lList: i32,
    pub lIndex: i32,
}

impl Default for CS_ROOM_ARENA_ROOM_SIT {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            lList: 0,
            lIndex: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_KICK  (Common/DMsgFormat.h:1635)  size=9, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_KICK {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub dwActorID: u32,
}

impl Default for CS_ROOM_ARENA_ROOM_KICK {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            dwActorID: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_START  (Common/DMsgFormat.h:1648)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_START {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
}

impl Default for CS_ROOM_ARENA_ROOM_START {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_READY  (Common/DMsgFormat.h:1659)  size=9, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_READY {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub bReady: i32,
}

impl Default for CS_ROOM_ARENA_ROOM_READY {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            bReady: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_MODE  (Common/DMsgFormat.h:1672)  size=9, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_MODE {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub dwMode: u32,
}

impl Default for CS_ROOM_ARENA_ROOM_MODE {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            dwMode: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_CASH  (Common/DMsgFormat.h:1685)  size=9, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_CASH {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
    pub dwCash: u32,
}

impl Default for CS_ROOM_ARENA_ROOM_CASH {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
            dwCash: 0,
        }
    }
}

/// CS_ROOM_ARENA_ROOM_QUIT  (Common/DMsgFormat.h:1698)  size=5, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_ROOM_QUIT {
    pub base_: ROOM_MainKey,
    pub dwRoomID: u32,
}

impl Default for CS_ROOM_ARENA_ROOM_QUIT {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwRoomID: 0,
        }
    }
}

/// CS_ROOM_ARENA_Chat  (Common/DMsgFormat.h:1709)  size=2, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_ROOM_ARENA_Chat {
    pub base_: ROOM_MainKey,
    pub byStrLen: u8,
}

impl Default for CS_ROOM_ARENA_Chat {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byStrLen: 0,
        }
    }
}

/// SC_ROOM_ARENA_Chat  (Common/DMsgFormat.h:1723)  size=2, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_Chat {
    pub base_: ROOM_MainKey,
    pub byStrLen: u8,
}

impl Default for SC_ROOM_ARENA_Chat {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byStrLen: 0,
        }
    }
}

/// SC_ROOM_ARENA_Start  (Common/DMsgFormat.h:1733)  size=7, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_Start {
    pub base_: ROOM_MainKey,
    pub byTime: u8,
    pub bCanQuit: u8,
    pub bCostTip: i32,
}

impl Default for SC_ROOM_ARENA_Start {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byTime: 0,
            bCanQuit: 0,
            bCostTip: 0,
        }
    }
}

/// SC_ROOM_ARENA_Message  (Common/DMsgFormat.h:1752)  size=3, base=ROOM_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_ROOM_ARENA_Message {
    pub base_: ROOM_MainKey,
    pub byType: u8,
    pub byStrLen: u8,
}

impl Default for SC_ROOM_ARENA_Message {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            byType: 0,
            byStrLen: 0,
        }
    }
}

/// SS_GetUserData  (Common/DMsgFormat.h:1769)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SS_GetUserData {
    pub dwKey: u32,
    pub nUserDBID: i32,
    pub nActorDBID: i32,
}

impl Default for SS_GetUserData {
    fn default() -> Self {
        Self {
            dwKey: 0,
            nUserDBID: 0,
            nActorDBID: 0,
        }
    }
}

/// Monitor_MainKey  (Common/DMsgFormat.h:1786)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct Monitor_MainKey {
    pub byKeyMain: u8,
}

impl Default for Monitor_MainKey {
    fn default() -> Self {
        Self {
            byKeyMain: 0,
        }
    }
}

/// S_CS_Mon_Operate  (Common/DMsgFormat.h:1798)  size=13, base=Monitor_MainKey
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_CS_Mon_Operate {
    pub base_: Monitor_MainKey,
    pub nUserDBID: i32,
    pub nActorID: i32,
    pub wMapID: u16,
    pub wLen: u16,
}

impl Default for S_CS_Mon_Operate {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nUserDBID: 0,
            nActorID: 0,
            wMapID: 0,
            wLen: 0,
        }
    }
}

/// CS_LoginOut  (Common/DMsgFormat.h:1824)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_LoginOut {
    pub chType: u8,
    pub dwAppServer: u32,
}

impl Default for CS_LoginOut {
    fn default() -> Self {
        Self {
            chType: 0,
            dwAppServer: 0,
        }
    }
}

/// SC_FlowShow  (Common/DMsgFormat.h:1842)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_FlowShow {
    pub wMorale: u16,
}

impl Default for SC_FlowShow {
    fn default() -> Self {
        Self {
            wMorale: 0,
        }
    }
}

/// SBagsChg  (Common/DMsgFormat.h:1858)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBagsChg {
    pub nLocation: i32,
    pub dwContainer: u32,
    pub dwEventID: u32,
}

impl Default for SBagsChg {
    fn default() -> Self {
        Self {
            nLocation: 0,
            dwContainer: 0,
            dwEventID: 0,
        }
    }
}

/// SClientMsgEx  (Common/DMsgFormat.h:1876)  size=7
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SClientMsgEx {
    pub chType: u8,
    pub nTime: i32,
    pub shMsgLen: i16,
}

impl Default for SClientMsgEx {
    fn default() -> Self {
        Self {
            chType: 0,
            nTime: 0,
            shMsgLen: 0,
        }
    }
}

/// SGetTrace_SC  (Common/DMsgFormat.h:1896)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetTrace_SC {
    pub chFlag: u8,
}

impl Default for SGetTrace_SC {
    fn default() -> Self {
        Self {
            chFlag: 0,
        }
    }
}

/// STracePack_CS  (Common/DMsgFormat.h:1912)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STracePack_CS {
    pub chFlag: u8,
    pub chPos: u8,
    pub shtraceLen: i16,
}

impl Default for STracePack_CS {
    fn default() -> Self {
        Self {
            chFlag: 0,
            chPos: 0,
            shtraceLen: 0,
        }
    }
}

/// SC_MSG_SET_NAME_EFFECT_CONTEXT  (Common/DMsgFormat.h:1933)  size=10
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_SET_NAME_EFFECT_CONTEXT {
    pub enEffctType: u8,
    pub clrRed: u8,
    pub clrGreen: u8,
    pub clrBlue: u8,
    pub lTime: i32,
    pub cNameLen: i16,
}

impl Default for SC_MSG_SET_NAME_EFFECT_CONTEXT {
    fn default() -> Self {
        Self {
            enEffctType: 0,
            clrRed: 0,
            clrGreen: 0,
            clrBlue: 0,
            lTime: 0,
            cNameLen: 0,
        }
    }
}

/// SC_MSG_ADD_MAGIC_TOMAP_CONTEXT  (Common/DMsgFormat.h:1950)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_ADD_MAGIC_TOMAP_CONTEXT {
    pub ptTarget: POINTS,
    pub nMagicID: i32,
}

impl Default for SC_MSG_ADD_MAGIC_TOMAP_CONTEXT {
    fn default() -> Self {
        Self {
            ptTarget: Default::default(),
            nMagicID: 0,
        }
    }
}

/// CSC_MSG_WATCH_CREATURE  (Common/DMsgFormat.h:1966)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CSC_MSG_WATCH_CREATURE {
    pub dwTragetID: u32,
    pub bSwitch: u8,
}

impl Default for CSC_MSG_WATCH_CREATURE {
    fn default() -> Self {
        Self {
            dwTragetID: 0,
            bSwitch: 0,
        }
    }
}

/// S_SyncDataBase  (Common/DMsgFormat.h:1984)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_SyncDataBase {
    pub chTypeRoot: u8,
}

impl Default for S_SyncDataBase {
    fn default() -> Self {
        Self {
            chTypeRoot: 0,
        }
    }
}

/// S_SyncData_Wnd  (Common/DMsgFormat.h:1996)  size=2, base=S_SyncDataBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_SyncData_Wnd {
    pub base_: S_SyncDataBase,
    pub chUseNewWnd: u8,
}

impl Default for S_SyncData_Wnd {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            chUseNewWnd: 0,
        }
    }
}

/// S_SyncData_WebTrade  (Common/DMsgFormat.h:2008)  size=5, base=S_SyncDataBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_SyncData_WebTrade {
    pub base_: S_SyncDataBase,
    pub nLen: i32,
}

impl Default for S_SyncData_WebTrade {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nLen: 0,
        }
    }
}

/// SPKArea_Sync  (Common/DMsgFormat.h:2023)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPKArea_Sync {
    pub lAreaID: i32,
}

impl Default for SPKArea_Sync {
    fn default() -> Self {
        Self {
            lAreaID: 0,
        }
    }
}

/// S_SyncData_PKArea  (Common/DMsgFormat.h:2034)  size=9, base=S_SyncDataBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_SyncData_PKArea {
    pub base_: S_SyncDataBase,
    pub nConfigMapID: i32,
    pub chPKMapType: u8,
    pub chPKAreaNum: u8,
    pub chSafeAreaNum: u8,
    pub chNormalAreaNum: u8,
}

impl Default for S_SyncData_PKArea {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nConfigMapID: 0,
            chPKMapType: 0,
            chPKAreaNum: 0,
            chSafeAreaNum: 0,
            chNormalAreaNum: 0,
        }
    }
}

/// S_SyncData_PopUp  (Common/DMsgFormat.h:2058)  size=258, base=S_SyncDataBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_SyncData_PopUp {
    pub base_: S_SyncDataBase,
    pub chIsPopUp: u8,
    pub szUrl: [u8; 256],
}

impl Default for S_SyncData_PopUp {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            chIsPopUp: 0,
            szUrl: [0u8; 256],
        }
    }
}

/// S_SyncData_Speed  (Common/DMsgFormat.h:2073)  size=5, base=S_SyncDataBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_SyncData_Speed {
    pub base_: S_SyncDataBase,
    pub dwSpeed: u32,
}

impl Default for S_SyncData_Speed {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            dwSpeed: 0,
        }
    }
}

/// SC_MSG_CHANGE_WEATHER_CONTEXT  (Common/DMsgFormat.h:2087)  size=18
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_CHANGE_WEATHER_CONTEXT {
    pub lTime: i32,
    pub cWeatherType: u8,
    pub bRandom: i32,
    pub nParticleNum: i32,
    pub nWindPower: i32,
    pub cSpeed: u8,
}

impl Default for SC_MSG_CHANGE_WEATHER_CONTEXT {
    fn default() -> Self {
        Self {
            lTime: 0,
            cWeatherType: 0,
            bRandom: 0,
            nParticleNum: 0,
            nWindPower: 0,
            cSpeed: 0,
        }
    }
}

/// SC_MSG_MAP_CAMP_INFO_CONTEXT  (Common/DMsgFormat.h:2104)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_MAP_CAMP_INFO_CONTEXT {
    pub nMapID: i32,
    pub nStatus: i32,
}

impl Default for SC_MSG_MAP_CAMP_INFO_CONTEXT {
    fn default() -> Self {
        Self {
            nMapID: 0,
            nStatus: 0,
        }
    }
}

/// CS_QQPayTransfer  (Common/DMsgFormat.h:2118)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_QQPayTransfer {
    pub nDeduct: i32,
    pub nUnitType: i32,
}

impl Default for CS_QQPayTransfer {
    fn default() -> Self {
        Self {
            nDeduct: 0,
            nUnitType: 0,
        }
    }
}

/// SC_QQPayTransfer  (Common/DMsgFormat.h:2130)  size=20
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_QQPayTransfer {
    pub nResult: i32,
    pub nPointNum: i32,
    pub nDeduct: i32,
    pub nBalance: i32,
    pub nUnitType: i32,
}

impl Default for SC_QQPayTransfer {
    fn default() -> Self {
        Self {
            nResult: 0,
            nPointNum: 0,
            nDeduct: 0,
            nBalance: 0,
            nUnitType: 0,
        }
    }
}

/// CS_QQPayQuery  (Common/DMsgFormat.h:2145)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_QQPayQuery {
    pub nUnitType: i32,
}

impl Default for CS_QQPayQuery {
    fn default() -> Self {
        Self {
            nUnitType: 0,
        }
    }
}

/// SC_QQPayQuery  (Common/DMsgFormat.h:2156)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_QQPayQuery {
    pub nResult: i32,
    pub nBalance: i32,
}

impl Default for SC_QQPayQuery {
    fn default() -> Self {
        Self {
            nResult: 0,
            nBalance: 0,
        }
    }
}

/// CS_StandCmd  (Common/DMsgFormat.h:2168)  size=6
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_StandCmd {
    pub chDir: u8,
    pub ptCur: POINTS,
    pub chClient: u8,
}

impl Default for CS_StandCmd {
    fn default() -> Self {
        Self {
            chDir: 0,
            ptCur: Default::default(),
            chClient: 0,
        }
    }
}

/// Bcm_Stand  (Common/DMsgFormat.h:2182)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct Bcm_Stand {
    pub uidMaster: i64,
    pub chClient: u8,
}

impl Default for Bcm_Stand {
    fn default() -> Self {
        Self {
            uidMaster: 0,
            chClient: 0,
        }
    }
}

/// Bcm_GoodsDrop  (Common/DMsgFormat.h:2195)  size=18
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct Bcm_GoodsDrop {
    pub chType: u8,
    pub uidBox: i64,
    pub ptLoc: POINTS,
    pub dwPurview: u8,
    pub dwPValue: u32,
}

impl Default for Bcm_GoodsDrop {
    fn default() -> Self {
        Self {
            chType: 0,
            uidBox: 0,
            ptLoc: Default::default(),
            dwPurview: 0,
            dwPValue: 0,
        }
    }
}

/// SC_PetNumChange  (Common/DMsgFormat.h:2212)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_PetNumChange {
    pub byPetNum: u8,
    pub byPetType: u8,
}

impl Default for SC_PetNumChange {
    fn default() -> Self {
        Self {
            byPetNum: 0,
            byPetType: 0,
        }
    }
}

/// ResControl_MainKey  (Common/DMsgFormat.h:2223)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ResControl_MainKey {
    pub byKeyMain: u8,
}

impl Default for ResControl_MainKey {
    fn default() -> Self {
        Self {
            byKeyMain: 0,
        }
    }
}

/// SResControlCSColMsg  (Common/DMsgFormat.h:2234)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlCSColMsg {
    pub header: ResControl_MainKey,
    pub lResId: i32,
}

impl Default for SResControlCSColMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            lResId: 0,
        }
    }
}

/// SResControlCSColAllMsg  (Common/DMsgFormat.h:2244)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlCSColAllMsg {
    pub header: ResControl_MainKey,
    pub lNumRes: i32,
}

impl Default for SResControlCSColAllMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            lNumRes: 0,
        }
    }
}

/// SResControlSCColMsg  (Common/DMsgFormat.h:2255)  size=13
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlSCColMsg {
    pub header: ResControl_MainKey,
    pub dwServerId: u32,
    pub lResId: i32,
    pub lNum: i32,
}

impl Default for SResControlSCColMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            dwServerId: 0,
            lResId: 0,
            lNum: 0,
        }
    }
}

/// SResControlSCColAllMsg  (Common/DMsgFormat.h:2267)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlSCColAllMsg {
    pub header: ResControl_MainKey,
    pub dwServerId: u32,
    pub lNumResNum: i32,
}

impl Default for SResControlSCColAllMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            dwServerId: 0,
            lNumResNum: 0,
        }
    }
}

/// SResControlCSReallocMsg  (Common/DMsgFormat.h:2279)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlCSReallocMsg {
    pub header: ResControl_MainKey,
    pub lResId: i32,
    pub lNum: i32,
}

impl Default for SResControlCSReallocMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            lResId: 0,
            lNum: 0,
        }
    }
}

/// SResControlCSReallocAllMsg  (Common/DMsgFormat.h:2290)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlCSReallocAllMsg {
    pub header: ResControl_MainKey,
    pub bReAlloc: i32,
    pub lResNum: i32,
}

impl Default for SResControlCSReallocAllMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            bReAlloc: 0,
            lResNum: 0,
        }
    }
}

/// SResControlSCReallocMsg  (Common/DMsgFormat.h:2302)  size=13
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlSCReallocMsg {
    pub header: ResControl_MainKey,
    pub dwServerId: u32,
    pub lResId: i32,
    pub bZeroRequest: i32,
}

impl Default for SResControlSCReallocMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            dwServerId: 0,
            lResId: 0,
            bZeroRequest: 0,
        }
    }
}

/// SRecControlSCReallocAllMsg  (Common/DMsgFormat.h:2314)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRecControlSCReallocAllMsg {
    pub header: ResControl_MainKey,
    pub dwServerId: u32,
}

impl Default for SRecControlSCReallocAllMsg {
    fn default() -> Self {
        Self {
            header: Default::default(),
            dwServerId: 0,
        }
    }
}

/// CSC_MSG_PET_AUTO_COLLECT  (Common/DMsgFormat.h:2328)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CSC_MSG_PET_AUTO_COLLECT {
    pub uidPet: i64,
    pub bSwitch: u8,
}

impl Default for CSC_MSG_PET_AUTO_COLLECT {
    fn default() -> Self {
        Self {
            uidPet: 0,
            bSwitch: 0,
        }
    }
}

/// SS_MSG_OPENBOX  (Common/DMsgFormat.h:2345)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SS_MSG_OPENBOX {
    pub uidBox: i64,
    pub cType: u8,
}

impl Default for SS_MSG_OPENBOX {
    fn default() -> Self {
        Self {
            uidBox: 0,
            cType: 0,
        }
    }
}

/// CS_PetStatusChange  (Common/DMsgFormat.h:2361)  size=10
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_PetStatusChange {
    pub byPetType: u8,
    pub byPetStatus: u8,
    pub uidAttackTarget: i64,
}

impl Default for CS_PetStatusChange {
    fn default() -> Self {
        Self {
            byPetType: 0,
            byPetStatus: 0,
            uidAttackTarget: 0,
        }
    }
}

/// CS_PetPickupSwitch  (Common/DMsgFormat.h:2379)  size=6
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_PetPickupSwitch {
    pub byPetType: u8,
    pub bIsOpen: i32,
    pub byGoodsNum: u8,
}

impl Default for CS_PetPickupSwitch {
    fn default() -> Self {
        Self {
            byPetType: 0,
            bIsOpen: 0,
            byGoodsNum: 0,
        }
    }
}

/// stCollectionInfo  (Common/DMsgFormat.h:2392)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct stCollectionInfo {
    pub uidCollection: i64,
    pub ptLoc: POINTS,
}

impl Default for stCollectionInfo {
    fn default() -> Self {
        Self {
            uidCollection: 0,
            ptLoc: Default::default(),
        }
    }
}

/// stBenefitTran  (Common/DMsgFormat.h:2414)  size=39
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct stBenefitTran {
    pub byType: u8,
    pub dwSrcActorID: u32,
    pub dwDstActorID: u32,
    pub dwDstUserID: u32,
    pub dwDstName: [u8; 18],
    pub uMoney: u32,
    pub uGoodsNum: u32,
}

impl Default for stBenefitTran {
    fn default() -> Self {
        Self {
            byType: 0,
            dwSrcActorID: 0,
            dwDstActorID: 0,
            dwDstUserID: 0,
            dwDstName: [0u8; 18],
            uMoney: 0,
            uGoodsNum: 0,
        }
    }
}

/// ST_TranMsgBase  (Common/DMsgFormat.h:2434)  size=19
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ST_TranMsgBase {
    pub bySrc: u8,
    pub byTarget: u8,
    pub byMsg: u8,
    pub lUserID: i32,
    pub lActorID: i32,
    pub lIP: i32,
    pub dwEnterCode: u32,
}

impl Default for ST_TranMsgBase {
    fn default() -> Self {
        Self {
            bySrc: 0,
            byTarget: 0,
            byMsg: 0,
            lUserID: 0,
            lActorID: 0,
            lIP: 0,
            dwEnterCode: 0,
        }
    }
}

/// ST_TranMsg_Log  (Common/DMsgFormat.h:2479)  size=27, base=ST_TranMsgBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ST_TranMsg_Log {
    pub base_: ST_TranMsgBase,
    pub lUserID_old: i32,
    pub lActorID_old: i32,
}

impl Default for ST_TranMsg_Log {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            lUserID_old: 0,
            lActorID_old: 0,
        }
    }
}

/// ST_TranMsg_Sys  (Common/DMsgFormat.h:2494)  size=63, base=ST_TranMsgBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ST_TranMsg_Sys {
    pub base_: ST_TranMsgBase,
    pub szSys: [u8; 44],
}

impl Default for ST_TranMsg_Sys {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            szSys: [0u8; 44],
        }
    }
}

/// ST_TranMsg_Game  (Common/DMsgFormat.h:2507)  size=67, base=ST_TranMsgBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ST_TranMsg_Game {
    pub base_: ST_TranMsgBase,
    pub nUidNum: i32,
    pub uid: [i64; 5],
    pub nFindNum: i32,
}

impl Default for ST_TranMsg_Game {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nUidNum: 0,
            uid: [0i64; 5],
            nFindNum: 0,
        }
    }
}

/// ST_TranMsg_Pross  (Common/DMsgFormat.h:2524)  size=27, base=ST_TranMsgBase
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct ST_TranMsg_Pross {
    pub base_: ST_TranMsgBase,
    pub nFindType: i32,
    pub nFindNum: i32,
}

impl Default for ST_TranMsg_Pross {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nFindType: 0,
            nFindNum: 0,
        }
    }
}

/// SC_MSG_SET_SLEEP_INFO  (Common/DMsgFormat.h:2545)  size=21
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_SET_SLEEP_INFO {
    pub ptTile: POINT,
    pub nDir: i32,
    pub ptOffset: POINT,
    pub nSwitch: u8,
}

impl Default for SC_MSG_SET_SLEEP_INFO {
    fn default() -> Self {
        Self {
            ptTile: Default::default(),
            nDir: 0,
            ptOffset: Default::default(),
            nSwitch: 0,
        }
    }
}

/// CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT  (Common/DMsgFormat.h:2569)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT {
    pub uidLooked: i64,
}

impl Default for CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT {
    fn default() -> Self {
        Self {
            uidLooked: 0,
        }
    }
}

/// SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT  (Common/DMsgFormat.h:2579)  size=52
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT {
    pub uidMaster: i64,
    pub nBattleAchValue: i32,
    pub nBattleAchPropID: [i32; enBattleAch_MAX],
}

impl Default for SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT {
    fn default() -> Self {
        Self {
            uidMaster: 0,
            nBattleAchValue: 0,
            nBattleAchPropID: [0i32; enBattleAch_MAX],
        }
    }
}

// ===== 编译期布局断言：错一个字节即编译失败 =====
const _: () = assert!(core::mem::size_of::<SC_LOGIN_HEAD>() == 4, "SC_LOGIN_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_LOGIN_HEAD, m_wKeyRoot) == 0, "SC_LOGIN_HEAD.m_wKeyRoot offset");
const _: () = assert!(core::mem::offset_of!(SC_LOGIN_HEAD, m_wKeyMain) == 2, "SC_LOGIN_HEAD.m_wKeyMain offset");
const _: () = assert!(core::mem::size_of::<CS_LOGIN_HEAD>() == 4, "CS_LOGIN_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_LOGIN_HEAD, m_wKeyRoot) == 0, "CS_LOGIN_HEAD.m_wKeyRoot offset");
const _: () = assert!(core::mem::offset_of!(CS_LOGIN_HEAD, m_wKeyMain) == 2, "CS_LOGIN_HEAD.m_wKeyMain offset");
const _: () = assert!(core::mem::size_of::<SC_SELECTACTOR_HEAD>() == 4, "SC_SELECTACTOR_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_SELECTACTOR_HEAD, m_wKeyRoot) == 0, "SC_SELECTACTOR_HEAD.m_wKeyRoot offset");
const _: () = assert!(core::mem::offset_of!(SC_SELECTACTOR_HEAD, m_wKeyMain) == 2, "SC_SELECTACTOR_HEAD.m_wKeyMain offset");
const _: () = assert!(core::mem::size_of::<SC_SELECTACTOR_ENTERCODE>() == 8, "SC_SELECTACTOR_ENTERCODE size");
const _: () = assert!(core::mem::offset_of!(SC_SELECTACTOR_ENTERCODE, m_dwEnterCode) == 4, "SC_SELECTACTOR_ENTERCODE.m_dwEnterCode offset");
const _: () = assert!(core::mem::offset_of!(SC_SELECTACTOR_ENTERCODE, base_) == 0, "SC_SELECTACTOR_ENTERCODE base");
const _: () = assert!(core::mem::size_of::<CS_SELECTACTOR_HEAD>() == 4, "CS_SELECTACTOR_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_HEAD, m_wKeyRoot) == 0, "CS_SELECTACTOR_HEAD.m_wKeyRoot offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_HEAD, m_wKeyMain) == 2, "CS_SELECTACTOR_HEAD.m_wKeyMain offset");
const _: () = assert!(core::mem::size_of::<CS_SELECTACTOR_SELECT_HEAD>() == 94, "CS_SELECTACTOR_SELECT_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_SELECT_HEAD, m_szUserName) == 4, "CS_SELECTACTOR_SELECT_HEAD.m_szUserName offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_SELECT_HEAD, m_szPassword) == 37, "CS_SELECTACTOR_SELECT_HEAD.m_szPassword offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_SELECT_HEAD, m_dwSelActorID) == 70, "CS_SELECTACTOR_SELECT_HEAD.m_dwSelActorID offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_SELECT_HEAD, szSerialNO) == 74, "CS_SELECTACTOR_SELECT_HEAD.szSerialNO offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_SELECT_HEAD, base_) == 0, "CS_SELECTACTOR_SELECT_HEAD base");
const _: () = assert!(core::mem::size_of::<CS_SELECTACTOR_MAC_HEAD>() == 337, "CS_SELECTACTOR_MAC_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, m_MACBuf) == 4, "CS_SELECTACTOR_MAC_HEAD.m_MACBuf offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, BuffHD) == 132, "CS_SELECTACTOR_MAC_HEAD.BuffHD offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, RandChar16_V) == 196, "CS_SELECTACTOR_MAC_HEAD.RandChar16_V offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, szSerialNO) == 212, "CS_SELECTACTOR_MAC_HEAD.szSerialNO offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, m_dwUserID) == 232, "CS_SELECTACTOR_MAC_HEAD.m_dwUserID offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, BuffBios) == 236, "CS_SELECTACTOR_MAC_HEAD.BuffBios offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, m_dwActorID) == 300, "CS_SELECTACTOR_MAC_HEAD.m_dwActorID offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, BuffCpu) == 304, "CS_SELECTACTOR_MAC_HEAD.BuffCpu offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, lQQFlag) == 336, "CS_SELECTACTOR_MAC_HEAD.lQQFlag offset");
const _: () = assert!(core::mem::offset_of!(CS_SELECTACTOR_MAC_HEAD, base_) == 0, "CS_SELECTACTOR_MAC_HEAD base");
const _: () = assert!(core::mem::size_of::<SC_THING_HEAD>() == 4, "SC_THING_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_THING_HEAD, m_wKeyRoot) == 0, "SC_THING_HEAD.m_wKeyRoot offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_HEAD, m_wKeyMain) == 2, "SC_THING_HEAD.m_wKeyMain offset");
const _: () = assert!(core::mem::size_of::<SC_THING_PRIVATE_HEAD>() == 16, "SC_THING_PRIVATE_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_HEAD, m_uidThing) == 4, "SC_THING_PRIVATE_HEAD.m_uidThing offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_HEAD, m_wThingClassID) == 12, "SC_THING_PRIVATE_HEAD.m_wThingClassID offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_HEAD, m_wReserved) == 14, "SC_THING_PRIVATE_HEAD.m_wReserved offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_HEAD, base_) == 0, "SC_THING_PRIVATE_HEAD base");
const _: () = assert!(core::mem::size_of::<SC_THING_PRIVATE_MULTI_HEAD>() == 8, "SC_THING_PRIVATE_MULTI_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_MULTI_HEAD, m_wThingClassID) == 4, "SC_THING_PRIVATE_MULTI_HEAD.m_wThingClassID offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_MULTI_HEAD, m_wNum) == 6, "SC_THING_PRIVATE_MULTI_HEAD.m_wNum offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PRIVATE_MULTI_HEAD, base_) == 0, "SC_THING_PRIVATE_MULTI_HEAD base");
const _: () = assert!(core::mem::size_of::<SC_THING_PUBLIC_HEAD>() == 16, "SC_THING_PUBLIC_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_THING_PUBLIC_HEAD, m_uidThing) == 4, "SC_THING_PUBLIC_HEAD.m_uidThing offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PUBLIC_HEAD, m_wThingClassID) == 12, "SC_THING_PUBLIC_HEAD.m_wThingClassID offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PUBLIC_HEAD, m_wReserved) == 14, "SC_THING_PUBLIC_HEAD.m_wReserved offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_PUBLIC_HEAD, base_) == 0, "SC_THING_PUBLIC_HEAD base");
const _: () = assert!(core::mem::size_of::<SC_THING_ACTION_HEAD>() == 14, "SC_THING_ACTION_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_THING_ACTION_HEAD, m_uidThing) == 4, "SC_THING_ACTION_HEAD.m_uidThing offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_ACTION_HEAD, m_wKeySub) == 12, "SC_THING_ACTION_HEAD.m_wKeySub offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_ACTION_HEAD, base_) == 0, "SC_THING_ACTION_HEAD base");
const _: () = assert!(core::mem::size_of::<SC_Endure_Change>() == 3, "SC_Endure_Change size");
const _: () = assert!(core::mem::offset_of!(SC_Endure_Change, chPos) == 0, "SC_Endure_Change.chPos offset");
const _: () = assert!(core::mem::offset_of!(SC_Endure_Change, wEndureRank) == 1, "SC_Endure_Change.wEndureRank offset");
const _: () = assert!(core::mem::size_of::<SC_THING_CHANAGEMAP_HEAD>() == 29, "SC_THING_CHANAGEMAP_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, m_dwChangeMode) == 4, "SC_THING_CHANAGEMAP_HEAD.m_dwChangeMode offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, m_nMapID) == 8, "SC_THING_CHANAGEMAP_HEAD.m_nMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, m_ptWorld) == 12, "SC_THING_CHANAGEMAP_HEAD.m_ptWorld offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, m_nDynamMapID) == 20, "SC_THING_CHANAGEMAP_HEAD.m_nDynamMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, m_bServerID) == 24, "SC_THING_CHANAGEMAP_HEAD.m_bServerID offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, m_dwVersion) == 25, "SC_THING_CHANAGEMAP_HEAD.m_dwVersion offset");
const _: () = assert!(core::mem::offset_of!(SC_THING_CHANAGEMAP_HEAD, base_) == 0, "SC_THING_CHANAGEMAP_HEAD base");
const _: () = assert!(core::mem::size_of::<SC_ChangeMap_Zone>() == 79, "SC_ChangeMap_Zone size");
const _: () = assert!(core::mem::offset_of!(SC_ChangeMap_Zone, szIP) == 29, "SC_ChangeMap_Zone.szIP offset");
const _: () = assert!(core::mem::offset_of!(SC_ChangeMap_Zone, wPort) == 61, "SC_ChangeMap_Zone.wPort offset");
const _: () = assert!(core::mem::offset_of!(SC_ChangeMap_Zone, ValidationCode) == 63, "SC_ChangeMap_Zone.ValidationCode offset");
const _: () = assert!(core::mem::offset_of!(SC_ChangeMap_Zone, base_) == 0, "SC_ChangeMap_Zone base");
const _: () = assert!(core::mem::size_of::<SC_Select>() == 20, "SC_Select size");
const _: () = assert!(core::mem::offset_of!(SC_Select, ValidationCode) == 4, "SC_Select.ValidationCode offset");
const _: () = assert!(core::mem::offset_of!(SC_Select, base_) == 0, "SC_Select base");
const _: () = assert!(core::mem::size_of::<SC_Loading>() == 1, "SC_Loading size");
const _: () = assert!(core::mem::offset_of!(SC_Loading, byType) == 0, "SC_Loading.byType offset");
const _: () = assert!(core::mem::size_of::<SC_Monitor>() == 1, "SC_Monitor size");
const _: () = assert!(core::mem::offset_of!(SC_Monitor, chType) == 0, "SC_Monitor.chType offset");
const _: () = assert!(core::mem::size_of::<CS_THING_HEAD>() == 4, "CS_THING_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_THING_HEAD, m_wKeyRoot) == 0, "CS_THING_HEAD.m_wKeyRoot offset");
const _: () = assert!(core::mem::offset_of!(CS_THING_HEAD, m_wKeyMain) == 2, "CS_THING_HEAD.m_wKeyMain offset");
const _: () = assert!(core::mem::size_of::<CS_ACTION_HEAD>() == 6, "CS_ACTION_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_ACTION_HEAD, m_wKeySub) == 4, "CS_ACTION_HEAD.m_wKeySub offset");
const _: () = assert!(core::mem::offset_of!(CS_ACTION_HEAD, base_) == 0, "CS_ACTION_HEAD base");
const _: () = assert!(core::mem::size_of::<CS_ACTION_HEAD_EX>() == 10, "CS_ACTION_HEAD_EX size");
const _: () = assert!(core::mem::offset_of!(CS_ACTION_HEAD_EX, m_dwTimeTick) == 6, "CS_ACTION_HEAD_EX.m_dwTimeTick offset");
const _: () = assert!(core::mem::offset_of!(CS_ACTION_HEAD_EX, base_) == 0, "CS_ACTION_HEAD_EX base");
const _: () = assert!(core::mem::size_of::<SC_MSG_PLAYERLOGOUT_CONTEXT>() == 8, "SC_MSG_PLAYERLOGOUT_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_PLAYERLOGOUT_CONTEXT, dwStateFlag) == 0, "SC_MSG_PLAYERLOGOUT_CONTEXT.dwStateFlag offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_PLAYERLOGOUT_CONTEXT, dwTimeLeft) == 4, "SC_MSG_PLAYERLOGOUT_CONTEXT.dwTimeLeft offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_CLEAN_SHOW_CONTEXT>() == 91, "SC_MSG_CLEAN_SHOW_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CLEAN_SHOW_CONTEXT, stShowRes) == 0, "SC_MSG_CLEAN_SHOW_CONTEXT.stShowRes offset");
const _: () = assert!(core::mem::size_of::<SHOWRES>() == 7, "SHOWRES size");
const _: () = assert!(core::mem::offset_of!(SHOWRES, dwGoodsID) == 0, "SHOWRES.dwGoodsID offset");
const _: () = assert!(core::mem::offset_of!(SHOWRES, aEquipedColor) == 4, "SHOWRES.aEquipedColor offset");
const _: () = assert!(core::mem::size_of::<SC_MAGICRELIVE_CONTEXT>() == 8, "SC_MAGICRELIVE_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MAGICRELIVE_CONTEXT, uidMagicer) == 0, "SC_MAGICRELIVE_CONTEXT.uidMagicer offset");
const _: () = assert!(core::mem::size_of::<CS_MAGICRELIVE_CONTEXT>() == 12, "CS_MAGICRELIVE_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_MAGICRELIVE_CONTEXT, uidMagicer) == 0, "CS_MAGICRELIVE_CONTEXT.uidMagicer offset");
const _: () = assert!(core::mem::offset_of!(CS_MAGICRELIVE_CONTEXT, bAgree) == 8, "CS_MAGICRELIVE_CONTEXT.bAgree offset");
const _: () = assert!(core::mem::size_of::<SC_RELIVE_TIME_CONTEXT>() == 16, "SC_RELIVE_TIME_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_RELIVE_TIME_CONTEXT, nReliveTimeLeft) == 0, "SC_RELIVE_TIME_CONTEXT.nReliveTimeLeft offset");
const _: () = assert!(core::mem::offset_of!(SC_RELIVE_TIME_CONTEXT, nStaticMapID) == 4, "SC_RELIVE_TIME_CONTEXT.nStaticMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_RELIVE_TIME_CONTEXT, ptReliveLoc) == 8, "SC_RELIVE_TIME_CONTEXT.ptReliveLoc offset");
const _: () = assert!(core::mem::size_of::<CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT>() == 8, "CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT, uidMaster) == 0, "CS_MSG_LOOK_ACTOR_EQUIP_CONTEXT.uidMaster offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT>() == 216, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, uidMaster) == 0, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.uidMaster offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, uidEquip) == 8, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.uidEquip offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wClose_A) == 168, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wClose_A offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wPowder_A) == 170, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wPowder_A offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wMagic_A) == 172, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wMagic_A offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wBuilder_A) == 174, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wBuilder_A offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wCommA_Time) == 176, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wCommA_Time offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nClose_D) == 178, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nClose_D offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nPowder_D) == 180, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nPowder_D offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nMagic_D) == 182, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nMagic_D offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nBuilder_D) == 184, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nBuilder_D offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nAll_D) == 186, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nAll_D offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nClose_Dead) == 188, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nClose_Dead offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nPowder_Dead) == 190, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nPowder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nMagic_Dead) == 192, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nMagic_Dead offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nBuilder_Dead) == 194, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nBuilder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nClose_Dead_L) == 196, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nClose_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nPowder_Dead_L) == 198, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nPowder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nMagic_Dead_L) == 200, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nMagic_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nBuilder_Dead_L) == 202, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nBuilder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nDead_Def) == 204, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nDead_Def offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, nDead_Hurt) == 206, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.nDead_Hurt offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wHit) == 208, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wHit offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, wMiss) == 210, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.wMiss offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT, dwContainerID_Equip) == 212, "SC_MSG_LOOK_ACTOR_EQUIP_CONTEXT.dwContainerID_Equip offset");
const _: () = assert!(core::mem::size_of::<CS_USEMEDICAMENT_CONTEXT>() == 24, "CS_USEMEDICAMENT_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_USEMEDICAMENT_CONTEXT, uidMedicament) == 0, "CS_USEMEDICAMENT_CONTEXT.uidMedicament offset");
const _: () = assert!(core::mem::offset_of!(CS_USEMEDICAMENT_CONTEXT, uidTarget) == 8, "CS_USEMEDICAMENT_CONTEXT.uidTarget offset");
const _: () = assert!(core::mem::offset_of!(CS_USEMEDICAMENT_CONTEXT, ptTarget) == 16, "CS_USEMEDICAMENT_CONTEXT.ptTarget offset");
const _: () = assert!(core::mem::offset_of!(CS_USEMEDICAMENT_CONTEXT, nPos) == 20, "CS_USEMEDICAMENT_CONTEXT.nPos offset");
const _: () = assert!(core::mem::size_of::<CS_GoodsUse_LUA>() == 25, "CS_GoodsUse_LUA size");
const _: () = assert!(core::mem::offset_of!(CS_GoodsUse_LUA, uidGoods) == 0, "CS_GoodsUse_LUA.uidGoods offset");
const _: () = assert!(core::mem::offset_of!(CS_GoodsUse_LUA, uidTarget) == 8, "CS_GoodsUse_LUA.uidTarget offset");
const _: () = assert!(core::mem::offset_of!(CS_GoodsUse_LUA, nTarget_MapID) == 16, "CS_GoodsUse_LUA.nTarget_MapID offset");
const _: () = assert!(core::mem::offset_of!(CS_GoodsUse_LUA, ptTarget) == 20, "CS_GoodsUse_LUA.ptTarget offset");
const _: () = assert!(core::mem::offset_of!(CS_GoodsUse_LUA, nPos) == 24, "CS_GoodsUse_LUA.nPos offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_CONJURE_CONTEXT>() == 20, "SC_MSG_CONJURE_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONJURE_CONTEXT, uidMaster) == 0, "SC_MSG_CONJURE_CONTEXT.uidMaster offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONJURE_CONTEXT, uidChief) == 8, "SC_MSG_CONJURE_CONTEXT.uidChief offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONJURE_CONTEXT, dwPawnCount) == 16, "SC_MSG_CONJURE_CONTEXT.dwPawnCount offset");
const _: () = assert!(core::mem::size_of::<CS_MSG_CONJURE_CONTEXT>() == 8, "CS_MSG_CONJURE_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_MSG_CONJURE_CONTEXT, uidMaster) == 0, "CS_MSG_CONJURE_CONTEXT.uidMaster offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_LOOK_ACTOR_DATA_CONTEXT>() == 55, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, uidActor) == 0, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.uidActor offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, dwStaticMapID) == 8, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.dwStaticMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, dwDynamicMapID) == 10, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.dwDynamicMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, ptLoc) == 12, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nCurActState) == 16, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nCurActState offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nHPCur) == 17, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nHPCur offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nHPMaxCur) == 19, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nMPCur) == 21, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nMPCur offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nMPMaxCur) == 23, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nMPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nSex) == 25, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nSex offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nCampID) == 26, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nCampID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nExploitLevel) == 27, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nClanID) == 28, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nClanID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nIsFighting) == 32, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nIsFighting offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, nActorDBID) == 33, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.nActorDBID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LOOK_ACTOR_DATA_CONTEXT, szName) == 37, "SC_MSG_LOOK_ACTOR_DATA_CONTEXT.szName offset");
const _: () = assert!(core::mem::size_of::<CS_MSG_LOOK_ACTOR_DATA_CONTEXT>() == 20, "CS_MSG_LOOK_ACTOR_DATA_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_MSG_LOOK_ACTOR_DATA_CONTEXT, dwActorDBID) == 0, "CS_MSG_LOOK_ACTOR_DATA_CONTEXT.dwActorDBID offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_PEERAGE>() == 8, "SC_MSG_PEERAGE size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_PEERAGE, wExploitLevel) == 0, "SC_MSG_PEERAGE.wExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_PEERAGE, wPeerageLevel) == 2, "SC_MSG_PEERAGE.wPeerageLevel offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_PEERAGE, nNextExploit) == 4, "SC_MSG_PEERAGE.nNextExploit offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_CONTAINER>() == 16, "SC_MSG_CONTAINER size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONTAINER, nCMD) == 0, "SC_MSG_CONTAINER.nCMD offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONTAINER, nContainerID) == 4, "SC_MSG_CONTAINER.nContainerID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONTAINER, nCSize) == 8, "SC_MSG_CONTAINER.nCSize offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CONTAINER, nLocation) == 12, "SC_MSG_CONTAINER.nLocation offset");
const _: () = assert!(core::mem::size_of::<SC_Observer_Loc>() == 13, "SC_Observer_Loc size");
const _: () = assert!(core::mem::offset_of!(SC_Observer_Loc, dwKey) == 0, "SC_Observer_Loc.dwKey offset");
const _: () = assert!(core::mem::offset_of!(SC_Observer_Loc, nClass) == 4, "SC_Observer_Loc.nClass offset");
const _: () = assert!(core::mem::offset_of!(SC_Observer_Loc, nSubClass) == 5, "SC_Observer_Loc.nSubClass offset");
const _: () = assert!(core::mem::offset_of!(SC_Observer_Loc, wMapID) == 6, "SC_Observer_Loc.wMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_Observer_Loc, ptsNew) == 8, "SC_Observer_Loc.ptsNew offset");
const _: () = assert!(core::mem::offset_of!(SC_Observer_Loc, nNameLen) == 12, "SC_Observer_Loc.nNameLen offset");
const _: () = assert!(core::mem::size_of::<CS_MSG_SHORTCUT_CONTEXT>() == 138, "CS_MSG_SHORTCUT_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_MSG_SHORTCUT_CONTEXT, szShortcutBuf) == 0, "CS_MSG_SHORTCUT_CONTEXT.szShortcutBuf offset");
const _: () = assert!(core::mem::size_of::<MSG_LAND_TYPE>() == 4, "MSG_LAND_TYPE size");
const _: () = assert!(core::mem::offset_of!(MSG_LAND_TYPE, nCMD) == 0, "MSG_LAND_TYPE.nCMD offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_LAND_INFO>() == 8, "SC_MSG_LAND_INFO size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LAND_INFO, nNum) == 4, "SC_MSG_LAND_INFO.nNum offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_LAND_INFO, base_) == 0, "SC_MSG_LAND_INFO base");
const _: () = assert!(core::mem::size_of::<SLAND_INFO>() == 56, "SLAND_INFO size");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, nLandID) == 0, "SLAND_INFO.nLandID offset");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, ptLoc) == 4, "SLAND_INFO.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, szName) == 8, "SLAND_INFO.szName offset");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, nRightTL) == 40, "SLAND_INFO.nRightTL offset");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, nBPType) == 44, "SLAND_INFO.nBPType offset");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, nWareHSize) == 48, "SLAND_INFO.nWareHSize offset");
const _: () = assert!(core::mem::offset_of!(SLAND_INFO, nResNum) == 52, "SLAND_INFO.nResNum offset");
const _: () = assert!(core::mem::size_of::<SRES_INFO>() == 8, "SRES_INFO size");
const _: () = assert!(core::mem::offset_of!(SRES_INFO, nGoodsID) == 0, "SRES_INFO.nGoodsID offset");
const _: () = assert!(core::mem::offset_of!(SRES_INFO, nNum) == 4, "SRES_INFO.nNum offset");
const _: () = assert!(core::mem::size_of::<SC_SuitInfo>() == 1, "SC_SuitInfo size");
const _: () = assert!(core::mem::offset_of!(SC_SuitInfo, bSuitNum) == 0, "SC_SuitInfo.bSuitNum offset");
const _: () = assert!(core::mem::size_of::<CS_THROWGOODS_CONTEXT>() == 20, "CS_THROWGOODS_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_THROWGOODS_CONTEXT, uidGoods) == 0, "CS_THROWGOODS_CONTEXT.uidGoods offset");
const _: () = assert!(core::mem::offset_of!(CS_THROWGOODS_CONTEXT, ptTile) == 8, "CS_THROWGOODS_CONTEXT.ptTile offset");
const _: () = assert!(core::mem::offset_of!(CS_THROWGOODS_CONTEXT, nContainerID) == 12, "CS_THROWGOODS_CONTEXT.nContainerID offset");
const _: () = assert!(core::mem::offset_of!(CS_THROWGOODS_CONTEXT, nPos) == 16, "CS_THROWGOODS_CONTEXT.nPos offset");
const _: () = assert!(core::mem::size_of::<CS_GiveMoney_Context>() == 12, "CS_GiveMoney_Context size");
const _: () = assert!(core::mem::offset_of!(CS_GiveMoney_Context, uidActor) == 0, "CS_GiveMoney_Context.uidActor offset");
const _: () = assert!(core::mem::offset_of!(CS_GiveMoney_Context, nMoneyNum) == 8, "CS_GiveMoney_Context.nMoneyNum offset");
const _: () = assert!(core::mem::size_of::<CS_PlayerLogout>() == 4, "CS_PlayerLogout size");
const _: () = assert!(core::mem::offset_of!(CS_PlayerLogout, nFlag) == 0, "CS_PlayerLogout.nFlag offset");
const _: () = assert!(core::mem::size_of::<CS_PointCenter>() == 49, "CS_PointCenter size");
const _: () = assert!(core::mem::offset_of!(CS_PointCenter, nFlag) == 0, "CS_PointCenter.nFlag offset");
const _: () = assert!(core::mem::offset_of!(CS_PointCenter, dwPoint) == 4, "CS_PointCenter.dwPoint offset");
const _: () = assert!(core::mem::offset_of!(CS_PointCenter, PSWBuffer) == 8, "CS_PointCenter.PSWBuffer offset");
const _: () = assert!(core::mem::size_of::<SC_PointCenter>() == 4, "SC_PointCenter size");
const _: () = assert!(core::mem::offset_of!(SC_PointCenter, dwCenterPoint) == 0, "SC_PointCenter.dwCenterPoint offset");
const _: () = assert!(core::mem::size_of::<SC_CrtInfo>() == 5, "SC_CrtInfo size");
const _: () = assert!(core::mem::offset_of!(SC_CrtInfo, chType) == 0, "SC_CrtInfo.chType offset");
const _: () = assert!(core::mem::offset_of!(SC_CrtInfo, nCtrID) == 1, "SC_CrtInfo.nCtrID offset");
const _: () = assert!(core::mem::size_of::<SC_CrtMove>() == 6, "SC_CrtMove size");
const _: () = assert!(core::mem::offset_of!(SC_CrtMove, chLen) == 5, "SC_CrtMove.chLen offset");
const _: () = assert!(core::mem::offset_of!(SC_CrtMove, base_) == 0, "SC_CrtMove base");
const _: () = assert!(core::mem::size_of::<SC_SyncProp>() == 11, "SC_SyncProp size");
const _: () = assert!(core::mem::offset_of!(SC_SyncProp, byNum) == 5, "SC_SyncProp.byNum offset");
const _: () = assert!(core::mem::offset_of!(SC_SyncProp, byPropID) == 6, "SC_SyncProp.byPropID offset");
const _: () = assert!(core::mem::offset_of!(SC_SyncProp, nValue) == 7, "SC_SyncProp.nValue offset");
const _: () = assert!(core::mem::offset_of!(SC_SyncProp, base_) == 0, "SC_SyncProp base");
const _: () = assert!(core::mem::size_of::<SC_PropPair>() == 3, "SC_PropPair size");
const _: () = assert!(core::mem::offset_of!(SC_PropPair, byPropID) == 0, "SC_PropPair.byPropID offset");
const _: () = assert!(core::mem::offset_of!(SC_PropPair, wValue) == 1, "SC_PropPair.wValue offset");
const _: () = assert!(core::mem::size_of::<SC_SyncMultiProp>() == 6, "SC_SyncMultiProp size");
const _: () = assert!(core::mem::offset_of!(SC_SyncMultiProp, byNum) == 5, "SC_SyncMultiProp.byNum offset");
const _: () = assert!(core::mem::offset_of!(SC_SyncMultiProp, base_) == 0, "SC_SyncMultiProp base");
const _: () = assert!(core::mem::size_of::<SC_ColdSync>() == 5, "SC_ColdSync size");
const _: () = assert!(core::mem::offset_of!(SC_ColdSync, chType) == 0, "SC_ColdSync.chType offset");
const _: () = assert!(core::mem::offset_of!(SC_ColdSync, lColdDownID) == 1, "SC_ColdSync.lColdDownID offset");
const _: () = assert!(core::mem::size_of::<CS_SyncLoc>() == 8, "CS_SyncLoc size");
const _: () = assert!(core::mem::offset_of!(CS_SyncLoc, uidActor) == 0, "CS_SyncLoc.uidActor offset");
const _: () = assert!(core::mem::size_of::<CS_Monitor>() == 3, "CS_Monitor size");
const _: () = assert!(core::mem::offset_of!(CS_Monitor, chType) == 0, "CS_Monitor.chType offset");
const _: () = assert!(core::mem::offset_of!(CS_Monitor, wLen) == 1, "CS_Monitor.wLen offset");
const _: () = assert!(core::mem::size_of::<SC_ROOM_HEAD>() == 2, "SC_ROOM_HEAD size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_HEAD, wKeyRoot) == 0, "SC_ROOM_HEAD.wKeyRoot offset");
const _: () = assert!(core::mem::size_of::<ROOM_MainKey>() == 1, "ROOM_MainKey size");
const _: () = assert!(core::mem::offset_of!(ROOM_MainKey, byKeyMain) == 0, "ROOM_MainKey.byKeyMain offset");
const _: () = assert!(core::mem::size_of::<SC_ROOM_Info>() == 7, "SC_ROOM_Info size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Info, dwRoomID) == 0, "SC_ROOM_Info.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Info, byActorLimit) == 4, "SC_ROOM_Info.byActorLimit offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Info, byEmperyNum) == 5, "SC_ROOM_Info.byEmperyNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Info, byFederationNum) == 6, "SC_ROOM_Info.byFederationNum offset");
const _: () = assert!(core::mem::size_of::<SC_ROOM_List>() == 39, "SC_ROOM_List size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, byIsConfront) == 1, "SC_ROOM_List.byIsConfront offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, byActorLimit) == 2, "SC_ROOM_List.byActorLimit offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, byActorMin) == 3, "SC_ROOM_List.byActorMin offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, szEName) == 4, "SC_ROOM_List.szEName offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, wRoomNum) == 36, "SC_ROOM_List.wRoomNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, byTeamOnly) == 38, "SC_ROOM_List.byTeamOnly offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_List, base_) == 0, "SC_ROOM_List base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_AddRoom>() == 8, "SC_ROOM_AddRoom size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_AddRoom, ROOMInfo) == 1, "SC_ROOM_AddRoom.ROOMInfo offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_AddRoom, base_) == 0, "SC_ROOM_AddRoom base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_DeleteRoom>() == 5, "SC_ROOM_DeleteRoom size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_DeleteRoom, dwRoomID) == 1, "SC_ROOM_DeleteRoom.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_DeleteRoom, base_) == 0, "SC_ROOM_DeleteRoom base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_SetRoom>() == 6, "SC_ROOM_SetRoom size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_SetRoom, dwRoomID) == 1, "SC_ROOM_SetRoom.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_SetRoom, byActorLimit) == 5, "SC_ROOM_SetRoom.byActorLimit offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_SetRoom, base_) == 0, "SC_ROOM_SetRoom base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_UpdateNum>() == 7, "SC_ROOM_UpdateNum size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_UpdateNum, dwRoomID) == 1, "SC_ROOM_UpdateNum.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_UpdateNum, byEmperyNum) == 5, "SC_ROOM_UpdateNum.byEmperyNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_UpdateNum, byFederationNum) == 6, "SC_ROOM_UpdateNum.byFederationNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_UpdateNum, base_) == 0, "SC_ROOM_UpdateNum base");
const _: () = assert!(core::mem::size_of::<SRoomActor>() == 5, "SRoomActor size");
const _: () = assert!(core::mem::offset_of!(SRoomActor, dwActorID) == 0, "SRoomActor.dwActorID offset");
const _: () = assert!(core::mem::offset_of!(SRoomActor, byNameLen) == 4, "SRoomActor.byNameLen offset");
const _: () = assert!(core::mem::size_of::<SRoomActor_Center>() == 6, "SRoomActor_Center size");
const _: () = assert!(core::mem::offset_of!(SRoomActor_Center, byCampID) == 5, "SRoomActor_Center.byCampID offset");
const _: () = assert!(core::mem::offset_of!(SRoomActor_Center, base_) == 0, "SRoomActor_Center base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_HeroJoin>() == 7, "SC_ROOM_HeroJoin size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_HeroJoin, dwRoomID) == 1, "SC_ROOM_HeroJoin.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_HeroJoin, nMasterCamp) == 5, "SC_ROOM_HeroJoin.nMasterCamp offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_HeroJoin, byActorNum) == 6, "SC_ROOM_HeroJoin.byActorNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_HeroJoin, base_) == 0, "SC_ROOM_HeroJoin base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_JoinActor>() == 10, "SC_ROOM_JoinActor size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_JoinActor, dwRoomID) == 1, "SC_ROOM_JoinActor.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_JoinActor, RoomActor) == 5, "SC_ROOM_JoinActor.RoomActor offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_JoinActor, base_) == 0, "SC_ROOM_JoinActor base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_QuitActor>() == 13, "SC_ROOM_QuitActor size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_QuitActor, dwRoomID) == 1, "SC_ROOM_QuitActor.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_QuitActor, dwActorID) == 5, "SC_ROOM_QuitActor.dwActorID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_QuitActor, bIsKit) == 9, "SC_ROOM_QuitActor.bIsKit offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_QuitActor, base_) == 0, "SC_ROOM_QuitActor base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_Star>() == 3, "SC_ROOM_Star size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Star, byTime) == 1, "SC_ROOM_Star.byTime offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Star, bCanQuit) == 2, "SC_ROOM_Star.bCanQuit offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Star, base_) == 0, "SC_ROOM_Star base");
const _: () = assert!(core::mem::size_of::<SROOM_Chat>() == 5, "SROOM_Chat size");
const _: () = assert!(core::mem::offset_of!(SROOM_Chat, dwActorID) == 0, "SROOM_Chat.dwActorID offset");
const _: () = assert!(core::mem::offset_of!(SROOM_Chat, byStrLen) == 4, "SROOM_Chat.byStrLen offset");
const _: () = assert!(core::mem::size_of::<SC_ROOM_Chat>() == 6, "SC_ROOM_Chat size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Chat, RooMChat) == 1, "SC_ROOM_Chat.RooMChat offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Chat, base_) == 0, "SC_ROOM_Chat base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_Clean>() == 1, "SC_ROOM_Clean size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Clean, base_) == 0, "SC_ROOM_Clean base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_Error>() == 2, "SC_ROOM_Error size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Error, byErrorCode) == 1, "SC_ROOM_Error.byErrorCode offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_Error, base_) == 0, "SC_ROOM_Error base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_HEAD>() == 2, "CS_ROOM_HEAD size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_HEAD, wKeyRoot) == 0, "CS_ROOM_HEAD.wKeyRoot offset");
const _: () = assert!(core::mem::size_of::<CS_ROOM_CreateRoom>() == 2, "CS_ROOM_CreateRoom size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_CreateRoom, byActorLimit) == 1, "CS_ROOM_CreateRoom.byActorLimit offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_CreateRoom, base_) == 0, "CS_ROOM_CreateRoom base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_HeroJoin>() == 5, "CS_ROOM_HeroJoin size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_HeroJoin, dwRoomID) == 1, "CS_ROOM_HeroJoin.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_HeroJoin, base_) == 0, "CS_ROOM_HeroJoin base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_QuitRoom>() == 1, "CS_ROOM_QuitRoom size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_QuitRoom, base_) == 0, "CS_ROOM_QuitRoom base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_Exit>() == 1, "CS_ROOM_Exit size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_Exit, base_) == 0, "CS_ROOM_Exit base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_SetRoom>() == 2, "CS_ROOM_SetRoom size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_SetRoom, byActorLimit) == 1, "CS_ROOM_SetRoom.byActorLimit offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_SetRoom, base_) == 0, "CS_ROOM_SetRoom base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_Kick>() == 5, "CS_ROOM_Kick size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_Kick, dwActorID) == 1, "CS_ROOM_Kick.dwActorID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_Kick, base_) == 0, "CS_ROOM_Kick base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_Star>() == 1, "CS_ROOM_Star size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_Star, base_) == 0, "CS_ROOM_Star base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_Chat>() == 2, "CS_ROOM_Chat size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_Chat, byStrLen) == 1, "CS_ROOM_Chat.byStrLen offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_Chat, base_) == 0, "CS_ROOM_Chat base");
const _: () = assert!(core::mem::size_of::<stListRoomInfo>() == 50, "stListRoomInfo size");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, dwRoomID) == 0, "stListRoomInfo.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, szLeaderName) == 4, "stListRoomInfo.szLeaderName offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, lHighLevel) == 22, "stListRoomInfo.lHighLevel offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, lHighArenaLevel) == 26, "stListRoomInfo.lHighArenaLevel offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, lMode) == 30, "stListRoomInfo.lMode offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, lMaxNum) == 34, "stListRoomInfo.lMaxNum offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, lCash) == 42, "stListRoomInfo.lCash offset");
const _: () = assert!(core::mem::offset_of!(stListRoomInfo, bIsFull) == 46, "stListRoomInfo.bIsFull offset");
const _: () = assert!(core::mem::size_of::<stRoomActorInfo>() == 54, "stRoomActorInfo size");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, dwActorID) == 0, "stRoomActorInfo.dwActorID offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, szName) == 4, "stRoomActorInfo.szName offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, lLevel) == 22, "stRoomActorInfo.lLevel offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, lArenaLevel) == 26, "stRoomActorInfo.lArenaLevel offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, bIsReady) == 30, "stRoomActorInfo.bIsReady offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, bClosed) == 34, "stRoomActorInfo.bClosed offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, lWin) == 38, "stRoomActorInfo.lWin offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, lLose) == 42, "stRoomActorInfo.lLose offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, lKill) == 46, "stRoomActorInfo.lKill offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo, lKilled) == 50, "stRoomActorInfo.lKilled offset");
const _: () = assert!(core::mem::size_of::<stRoomActorInfo_ex>() == 62, "stRoomActorInfo_ex size");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo_ex, dwServerID) == 54, "stRoomActorInfo_ex.dwServerID offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo_ex, bCost) == 58, "stRoomActorInfo_ex.bCost offset");
const _: () = assert!(core::mem::offset_of!(stRoomActorInfo_ex, base_) == 0, "stRoomActorInfo_ex base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_REG>() == 1, "CS_ROOM_ARENA_REG size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_REG, base_) == 0, "CS_ROOM_ARENA_REG base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_UNREG>() == 1, "CS_ROOM_ARENA_UNREG size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_UNREG, base_) == 0, "CS_ROOM_ARENA_UNREG base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_ROOMLIST>() == 9, "SC_ROOM_ARENA_ROOMLIST size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMLIST, dwRoomNum) == 1, "SC_ROOM_ARENA_ROOMLIST.dwRoomNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMLIST, bAddList) == 5, "SC_ROOM_ARENA_ROOMLIST.bAddList offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMLIST, base_) == 0, "SC_ROOM_ARENA_ROOMLIST base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_ADDROOM>() == 51, "SC_ROOM_ARENA_ADDROOM size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ADDROOM, info) == 1, "SC_ROOM_ARENA_ADDROOM.info offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ADDROOM, base_) == 0, "SC_ROOM_ARENA_ADDROOM base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_DELROOM>() == 5, "SC_ROOM_ARENA_DELROOM size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_DELROOM, dwRoomID) == 1, "SC_ROOM_ARENA_DELROOM.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_DELROOM, base_) == 0, "SC_ROOM_ARENA_DELROOM base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ENTERROOM>() == 5, "CS_ROOM_ARENA_ENTERROOM size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ENTERROOM, dwRoomID) == 1, "CS_ROOM_ARENA_ENTERROOM.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ENTERROOM, base_) == 0, "CS_ROOM_ARENA_ENTERROOM base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_CREATEROOM>() == 1, "CS_ROOM_ARENA_CREATEROOM size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_CREATEROOM, base_) == 0, "CS_ROOM_ARENA_CREATEROOM base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_ENTERROOM>() == 25, "SC_ROOM_ARENA_ENTERROOM size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, dwRoomID) == 1, "SC_ROOM_ARENA_ENTERROOM.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, dwBlueNum) == 5, "SC_ROOM_ARENA_ENTERROOM.dwBlueNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, dwRedNum) == 9, "SC_ROOM_ARENA_ENTERROOM.dwRedNum offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, dwMode) == 13, "SC_ROOM_ARENA_ENTERROOM.dwMode offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, dwCash) == 17, "SC_ROOM_ARENA_ENTERROOM.dwCash offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, dwLeaderID) == 21, "SC_ROOM_ARENA_ENTERROOM.dwLeaderID offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ENTERROOM, base_) == 0, "SC_ROOM_ARENA_ENTERROOM base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_ROOMRESET>() == 10, "SC_ROOM_ARENA_ROOMRESET size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMRESET, bResetReady) == 1, "SC_ROOM_ARENA_ROOMRESET.bResetReady offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMRESET, byReason) == 5, "SC_ROOM_ARENA_ROOMRESET.byReason offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMRESET, dwReasonDetail) == 6, "SC_ROOM_ARENA_ROOMRESET.dwReasonDetail offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_ROOMRESET, base_) == 0, "SC_ROOM_ARENA_ROOMRESET base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_POS>() == 17, "CS_ROOM_ARENA_ROOM_POS size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_POS, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_POS.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_POS, bOpen) == 5, "CS_ROOM_ARENA_ROOM_POS.bOpen offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_POS, lList) == 9, "CS_ROOM_ARENA_ROOM_POS.lList offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_POS, lIndex) == 13, "CS_ROOM_ARENA_ROOM_POS.lIndex offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_POS, base_) == 0, "CS_ROOM_ARENA_ROOM_POS base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_SIT>() == 13, "CS_ROOM_ARENA_ROOM_SIT size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_SIT, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_SIT.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_SIT, lList) == 5, "CS_ROOM_ARENA_ROOM_SIT.lList offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_SIT, lIndex) == 9, "CS_ROOM_ARENA_ROOM_SIT.lIndex offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_SIT, base_) == 0, "CS_ROOM_ARENA_ROOM_SIT base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_KICK>() == 9, "CS_ROOM_ARENA_ROOM_KICK size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_KICK, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_KICK.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_KICK, dwActorID) == 5, "CS_ROOM_ARENA_ROOM_KICK.dwActorID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_KICK, base_) == 0, "CS_ROOM_ARENA_ROOM_KICK base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_START>() == 5, "CS_ROOM_ARENA_ROOM_START size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_START, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_START.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_START, base_) == 0, "CS_ROOM_ARENA_ROOM_START base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_READY>() == 9, "CS_ROOM_ARENA_ROOM_READY size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_READY, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_READY.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_READY, bReady) == 5, "CS_ROOM_ARENA_ROOM_READY.bReady offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_READY, base_) == 0, "CS_ROOM_ARENA_ROOM_READY base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_MODE>() == 9, "CS_ROOM_ARENA_ROOM_MODE size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_MODE, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_MODE.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_MODE, dwMode) == 5, "CS_ROOM_ARENA_ROOM_MODE.dwMode offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_MODE, base_) == 0, "CS_ROOM_ARENA_ROOM_MODE base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_CASH>() == 9, "CS_ROOM_ARENA_ROOM_CASH size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_CASH, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_CASH.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_CASH, dwCash) == 5, "CS_ROOM_ARENA_ROOM_CASH.dwCash offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_CASH, base_) == 0, "CS_ROOM_ARENA_ROOM_CASH base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_ROOM_QUIT>() == 5, "CS_ROOM_ARENA_ROOM_QUIT size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_QUIT, dwRoomID) == 1, "CS_ROOM_ARENA_ROOM_QUIT.dwRoomID offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_ROOM_QUIT, base_) == 0, "CS_ROOM_ARENA_ROOM_QUIT base");
const _: () = assert!(core::mem::size_of::<CS_ROOM_ARENA_Chat>() == 2, "CS_ROOM_ARENA_Chat size");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_Chat, byStrLen) == 1, "CS_ROOM_ARENA_Chat.byStrLen offset");
const _: () = assert!(core::mem::offset_of!(CS_ROOM_ARENA_Chat, base_) == 0, "CS_ROOM_ARENA_Chat base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_Chat>() == 2, "SC_ROOM_ARENA_Chat size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Chat, byStrLen) == 1, "SC_ROOM_ARENA_Chat.byStrLen offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Chat, base_) == 0, "SC_ROOM_ARENA_Chat base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_Start>() == 7, "SC_ROOM_ARENA_Start size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Start, byTime) == 1, "SC_ROOM_ARENA_Start.byTime offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Start, bCanQuit) == 2, "SC_ROOM_ARENA_Start.bCanQuit offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Start, bCostTip) == 3, "SC_ROOM_ARENA_Start.bCostTip offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Start, base_) == 0, "SC_ROOM_ARENA_Start base");
const _: () = assert!(core::mem::size_of::<SC_ROOM_ARENA_Message>() == 3, "SC_ROOM_ARENA_Message size");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Message, byType) == 1, "SC_ROOM_ARENA_Message.byType offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Message, byStrLen) == 2, "SC_ROOM_ARENA_Message.byStrLen offset");
const _: () = assert!(core::mem::offset_of!(SC_ROOM_ARENA_Message, base_) == 0, "SC_ROOM_ARENA_Message base");
const _: () = assert!(core::mem::size_of::<SS_GetUserData>() == 12, "SS_GetUserData size");
const _: () = assert!(core::mem::offset_of!(SS_GetUserData, dwKey) == 0, "SS_GetUserData.dwKey offset");
const _: () = assert!(core::mem::offset_of!(SS_GetUserData, nUserDBID) == 4, "SS_GetUserData.nUserDBID offset");
const _: () = assert!(core::mem::offset_of!(SS_GetUserData, nActorDBID) == 8, "SS_GetUserData.nActorDBID offset");
const _: () = assert!(core::mem::size_of::<Monitor_MainKey>() == 1, "Monitor_MainKey size");
const _: () = assert!(core::mem::offset_of!(Monitor_MainKey, byKeyMain) == 0, "Monitor_MainKey.byKeyMain offset");
const _: () = assert!(core::mem::size_of::<S_CS_Mon_Operate>() == 13, "S_CS_Mon_Operate size");
const _: () = assert!(core::mem::offset_of!(S_CS_Mon_Operate, nUserDBID) == 1, "S_CS_Mon_Operate.nUserDBID offset");
const _: () = assert!(core::mem::offset_of!(S_CS_Mon_Operate, nActorID) == 5, "S_CS_Mon_Operate.nActorID offset");
const _: () = assert!(core::mem::offset_of!(S_CS_Mon_Operate, wMapID) == 9, "S_CS_Mon_Operate.wMapID offset");
const _: () = assert!(core::mem::offset_of!(S_CS_Mon_Operate, wLen) == 11, "S_CS_Mon_Operate.wLen offset");
const _: () = assert!(core::mem::offset_of!(S_CS_Mon_Operate, base_) == 0, "S_CS_Mon_Operate base");
const _: () = assert!(core::mem::size_of::<CS_LoginOut>() == 5, "CS_LoginOut size");
const _: () = assert!(core::mem::offset_of!(CS_LoginOut, chType) == 0, "CS_LoginOut.chType offset");
const _: () = assert!(core::mem::offset_of!(CS_LoginOut, dwAppServer) == 1, "CS_LoginOut.dwAppServer offset");
const _: () = assert!(core::mem::size_of::<SC_FlowShow>() == 2, "SC_FlowShow size");
const _: () = assert!(core::mem::offset_of!(SC_FlowShow, wMorale) == 0, "SC_FlowShow.wMorale offset");
const _: () = assert!(core::mem::size_of::<SBagsChg>() == 12, "SBagsChg size");
const _: () = assert!(core::mem::offset_of!(SBagsChg, nLocation) == 0, "SBagsChg.nLocation offset");
const _: () = assert!(core::mem::offset_of!(SBagsChg, dwContainer) == 4, "SBagsChg.dwContainer offset");
const _: () = assert!(core::mem::offset_of!(SBagsChg, dwEventID) == 8, "SBagsChg.dwEventID offset");
const _: () = assert!(core::mem::size_of::<SClientMsgEx>() == 7, "SClientMsgEx size");
const _: () = assert!(core::mem::offset_of!(SClientMsgEx, chType) == 0, "SClientMsgEx.chType offset");
const _: () = assert!(core::mem::offset_of!(SClientMsgEx, nTime) == 1, "SClientMsgEx.nTime offset");
const _: () = assert!(core::mem::offset_of!(SClientMsgEx, shMsgLen) == 5, "SClientMsgEx.shMsgLen offset");
const _: () = assert!(core::mem::size_of::<SGetTrace_SC>() == 1, "SGetTrace_SC size");
const _: () = assert!(core::mem::offset_of!(SGetTrace_SC, chFlag) == 0, "SGetTrace_SC.chFlag offset");
const _: () = assert!(core::mem::size_of::<STracePack_CS>() == 4, "STracePack_CS size");
const _: () = assert!(core::mem::offset_of!(STracePack_CS, chFlag) == 0, "STracePack_CS.chFlag offset");
const _: () = assert!(core::mem::offset_of!(STracePack_CS, chPos) == 1, "STracePack_CS.chPos offset");
const _: () = assert!(core::mem::offset_of!(STracePack_CS, shtraceLen) == 2, "STracePack_CS.shtraceLen offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_SET_NAME_EFFECT_CONTEXT>() == 10, "SC_MSG_SET_NAME_EFFECT_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_NAME_EFFECT_CONTEXT, enEffctType) == 0, "SC_MSG_SET_NAME_EFFECT_CONTEXT.enEffctType offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_NAME_EFFECT_CONTEXT, clrRed) == 1, "SC_MSG_SET_NAME_EFFECT_CONTEXT.clrRed offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_NAME_EFFECT_CONTEXT, clrGreen) == 2, "SC_MSG_SET_NAME_EFFECT_CONTEXT.clrGreen offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_NAME_EFFECT_CONTEXT, clrBlue) == 3, "SC_MSG_SET_NAME_EFFECT_CONTEXT.clrBlue offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_NAME_EFFECT_CONTEXT, lTime) == 4, "SC_MSG_SET_NAME_EFFECT_CONTEXT.lTime offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_NAME_EFFECT_CONTEXT, cNameLen) == 8, "SC_MSG_SET_NAME_EFFECT_CONTEXT.cNameLen offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_ADD_MAGIC_TOMAP_CONTEXT>() == 8, "SC_MSG_ADD_MAGIC_TOMAP_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_ADD_MAGIC_TOMAP_CONTEXT, ptTarget) == 0, "SC_MSG_ADD_MAGIC_TOMAP_CONTEXT.ptTarget offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_ADD_MAGIC_TOMAP_CONTEXT, nMagicID) == 4, "SC_MSG_ADD_MAGIC_TOMAP_CONTEXT.nMagicID offset");
const _: () = assert!(core::mem::size_of::<CSC_MSG_WATCH_CREATURE>() == 5, "CSC_MSG_WATCH_CREATURE size");
const _: () = assert!(core::mem::offset_of!(CSC_MSG_WATCH_CREATURE, dwTragetID) == 0, "CSC_MSG_WATCH_CREATURE.dwTragetID offset");
const _: () = assert!(core::mem::offset_of!(CSC_MSG_WATCH_CREATURE, bSwitch) == 4, "CSC_MSG_WATCH_CREATURE.bSwitch offset");
const _: () = assert!(core::mem::size_of::<S_SyncDataBase>() == 1, "S_SyncDataBase size");
const _: () = assert!(core::mem::offset_of!(S_SyncDataBase, chTypeRoot) == 0, "S_SyncDataBase.chTypeRoot offset");
const _: () = assert!(core::mem::size_of::<S_SyncData_Wnd>() == 2, "S_SyncData_Wnd size");
const _: () = assert!(core::mem::offset_of!(S_SyncData_Wnd, chUseNewWnd) == 1, "S_SyncData_Wnd.chUseNewWnd offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_Wnd, base_) == 0, "S_SyncData_Wnd base");
const _: () = assert!(core::mem::size_of::<S_SyncData_WebTrade>() == 5, "S_SyncData_WebTrade size");
const _: () = assert!(core::mem::offset_of!(S_SyncData_WebTrade, nLen) == 1, "S_SyncData_WebTrade.nLen offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_WebTrade, base_) == 0, "S_SyncData_WebTrade base");
const _: () = assert!(core::mem::size_of::<SPKArea_Sync>() == 4, "SPKArea_Sync size");
const _: () = assert!(core::mem::offset_of!(SPKArea_Sync, lAreaID) == 0, "SPKArea_Sync.lAreaID offset");
const _: () = assert!(core::mem::size_of::<S_SyncData_PKArea>() == 9, "S_SyncData_PKArea size");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PKArea, nConfigMapID) == 1, "S_SyncData_PKArea.nConfigMapID offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PKArea, chPKMapType) == 5, "S_SyncData_PKArea.chPKMapType offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PKArea, chPKAreaNum) == 6, "S_SyncData_PKArea.chPKAreaNum offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PKArea, chSafeAreaNum) == 7, "S_SyncData_PKArea.chSafeAreaNum offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PKArea, chNormalAreaNum) == 8, "S_SyncData_PKArea.chNormalAreaNum offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PKArea, base_) == 0, "S_SyncData_PKArea base");
const _: () = assert!(core::mem::size_of::<S_SyncData_PopUp>() == 258, "S_SyncData_PopUp size");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PopUp, chIsPopUp) == 1, "S_SyncData_PopUp.chIsPopUp offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PopUp, szUrl) == 2, "S_SyncData_PopUp.szUrl offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_PopUp, base_) == 0, "S_SyncData_PopUp base");
const _: () = assert!(core::mem::size_of::<S_SyncData_Speed>() == 5, "S_SyncData_Speed size");
const _: () = assert!(core::mem::offset_of!(S_SyncData_Speed, dwSpeed) == 1, "S_SyncData_Speed.dwSpeed offset");
const _: () = assert!(core::mem::offset_of!(S_SyncData_Speed, base_) == 0, "S_SyncData_Speed base");
const _: () = assert!(core::mem::size_of::<SC_MSG_CHANGE_WEATHER_CONTEXT>() == 18, "SC_MSG_CHANGE_WEATHER_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CHANGE_WEATHER_CONTEXT, lTime) == 0, "SC_MSG_CHANGE_WEATHER_CONTEXT.lTime offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CHANGE_WEATHER_CONTEXT, cWeatherType) == 4, "SC_MSG_CHANGE_WEATHER_CONTEXT.cWeatherType offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CHANGE_WEATHER_CONTEXT, bRandom) == 5, "SC_MSG_CHANGE_WEATHER_CONTEXT.bRandom offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CHANGE_WEATHER_CONTEXT, nParticleNum) == 9, "SC_MSG_CHANGE_WEATHER_CONTEXT.nParticleNum offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CHANGE_WEATHER_CONTEXT, nWindPower) == 13, "SC_MSG_CHANGE_WEATHER_CONTEXT.nWindPower offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_CHANGE_WEATHER_CONTEXT, cSpeed) == 17, "SC_MSG_CHANGE_WEATHER_CONTEXT.cSpeed offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_MAP_CAMP_INFO_CONTEXT>() == 8, "SC_MSG_MAP_CAMP_INFO_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_MAP_CAMP_INFO_CONTEXT, nMapID) == 0, "SC_MSG_MAP_CAMP_INFO_CONTEXT.nMapID offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_MAP_CAMP_INFO_CONTEXT, nStatus) == 4, "SC_MSG_MAP_CAMP_INFO_CONTEXT.nStatus offset");
const _: () = assert!(core::mem::size_of::<CS_QQPayTransfer>() == 8, "CS_QQPayTransfer size");
const _: () = assert!(core::mem::offset_of!(CS_QQPayTransfer, nDeduct) == 0, "CS_QQPayTransfer.nDeduct offset");
const _: () = assert!(core::mem::offset_of!(CS_QQPayTransfer, nUnitType) == 4, "CS_QQPayTransfer.nUnitType offset");
const _: () = assert!(core::mem::size_of::<SC_QQPayTransfer>() == 20, "SC_QQPayTransfer size");
const _: () = assert!(core::mem::offset_of!(SC_QQPayTransfer, nResult) == 0, "SC_QQPayTransfer.nResult offset");
const _: () = assert!(core::mem::offset_of!(SC_QQPayTransfer, nPointNum) == 4, "SC_QQPayTransfer.nPointNum offset");
const _: () = assert!(core::mem::offset_of!(SC_QQPayTransfer, nDeduct) == 8, "SC_QQPayTransfer.nDeduct offset");
const _: () = assert!(core::mem::offset_of!(SC_QQPayTransfer, nBalance) == 12, "SC_QQPayTransfer.nBalance offset");
const _: () = assert!(core::mem::offset_of!(SC_QQPayTransfer, nUnitType) == 16, "SC_QQPayTransfer.nUnitType offset");
const _: () = assert!(core::mem::size_of::<CS_QQPayQuery>() == 4, "CS_QQPayQuery size");
const _: () = assert!(core::mem::offset_of!(CS_QQPayQuery, nUnitType) == 0, "CS_QQPayQuery.nUnitType offset");
const _: () = assert!(core::mem::size_of::<SC_QQPayQuery>() == 8, "SC_QQPayQuery size");
const _: () = assert!(core::mem::offset_of!(SC_QQPayQuery, nResult) == 0, "SC_QQPayQuery.nResult offset");
const _: () = assert!(core::mem::offset_of!(SC_QQPayQuery, nBalance) == 4, "SC_QQPayQuery.nBalance offset");
const _: () = assert!(core::mem::size_of::<CS_StandCmd>() == 6, "CS_StandCmd size");
const _: () = assert!(core::mem::offset_of!(CS_StandCmd, chDir) == 0, "CS_StandCmd.chDir offset");
const _: () = assert!(core::mem::offset_of!(CS_StandCmd, ptCur) == 1, "CS_StandCmd.ptCur offset");
const _: () = assert!(core::mem::offset_of!(CS_StandCmd, chClient) == 5, "CS_StandCmd.chClient offset");
const _: () = assert!(core::mem::size_of::<Bcm_Stand>() == 9, "Bcm_Stand size");
const _: () = assert!(core::mem::offset_of!(Bcm_Stand, uidMaster) == 0, "Bcm_Stand.uidMaster offset");
const _: () = assert!(core::mem::offset_of!(Bcm_Stand, chClient) == 8, "Bcm_Stand.chClient offset");
const _: () = assert!(core::mem::size_of::<Bcm_GoodsDrop>() == 18, "Bcm_GoodsDrop size");
const _: () = assert!(core::mem::offset_of!(Bcm_GoodsDrop, chType) == 0, "Bcm_GoodsDrop.chType offset");
const _: () = assert!(core::mem::offset_of!(Bcm_GoodsDrop, uidBox) == 1, "Bcm_GoodsDrop.uidBox offset");
const _: () = assert!(core::mem::offset_of!(Bcm_GoodsDrop, ptLoc) == 9, "Bcm_GoodsDrop.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(Bcm_GoodsDrop, dwPurview) == 13, "Bcm_GoodsDrop.dwPurview offset");
const _: () = assert!(core::mem::offset_of!(Bcm_GoodsDrop, dwPValue) == 14, "Bcm_GoodsDrop.dwPValue offset");
const _: () = assert!(core::mem::size_of::<SC_PetNumChange>() == 2, "SC_PetNumChange size");
const _: () = assert!(core::mem::offset_of!(SC_PetNumChange, byPetNum) == 0, "SC_PetNumChange.byPetNum offset");
const _: () = assert!(core::mem::offset_of!(SC_PetNumChange, byPetType) == 1, "SC_PetNumChange.byPetType offset");
const _: () = assert!(core::mem::size_of::<ResControl_MainKey>() == 1, "ResControl_MainKey size");
const _: () = assert!(core::mem::offset_of!(ResControl_MainKey, byKeyMain) == 0, "ResControl_MainKey.byKeyMain offset");
const _: () = assert!(core::mem::size_of::<SResControlCSColMsg>() == 5, "SResControlCSColMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlCSColMsg, header) == 0, "SResControlCSColMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlCSColMsg, lResId) == 1, "SResControlCSColMsg.lResId offset");
const _: () = assert!(core::mem::size_of::<SResControlCSColAllMsg>() == 5, "SResControlCSColAllMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlCSColAllMsg, header) == 0, "SResControlCSColAllMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlCSColAllMsg, lNumRes) == 1, "SResControlCSColAllMsg.lNumRes offset");
const _: () = assert!(core::mem::size_of::<SResControlSCColMsg>() == 13, "SResControlSCColMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlSCColMsg, header) == 0, "SResControlSCColMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCColMsg, dwServerId) == 1, "SResControlSCColMsg.dwServerId offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCColMsg, lResId) == 5, "SResControlSCColMsg.lResId offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCColMsg, lNum) == 9, "SResControlSCColMsg.lNum offset");
const _: () = assert!(core::mem::size_of::<SResControlSCColAllMsg>() == 9, "SResControlSCColAllMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlSCColAllMsg, header) == 0, "SResControlSCColAllMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCColAllMsg, dwServerId) == 1, "SResControlSCColAllMsg.dwServerId offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCColAllMsg, lNumResNum) == 5, "SResControlSCColAllMsg.lNumResNum offset");
const _: () = assert!(core::mem::size_of::<SResControlCSReallocMsg>() == 9, "SResControlCSReallocMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlCSReallocMsg, header) == 0, "SResControlCSReallocMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlCSReallocMsg, lResId) == 1, "SResControlCSReallocMsg.lResId offset");
const _: () = assert!(core::mem::offset_of!(SResControlCSReallocMsg, lNum) == 5, "SResControlCSReallocMsg.lNum offset");
const _: () = assert!(core::mem::size_of::<SResControlCSReallocAllMsg>() == 9, "SResControlCSReallocAllMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlCSReallocAllMsg, header) == 0, "SResControlCSReallocAllMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlCSReallocAllMsg, bReAlloc) == 1, "SResControlCSReallocAllMsg.bReAlloc offset");
const _: () = assert!(core::mem::offset_of!(SResControlCSReallocAllMsg, lResNum) == 5, "SResControlCSReallocAllMsg.lResNum offset");
const _: () = assert!(core::mem::size_of::<SResControlSCReallocMsg>() == 13, "SResControlSCReallocMsg size");
const _: () = assert!(core::mem::offset_of!(SResControlSCReallocMsg, header) == 0, "SResControlSCReallocMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCReallocMsg, dwServerId) == 1, "SResControlSCReallocMsg.dwServerId offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCReallocMsg, lResId) == 5, "SResControlSCReallocMsg.lResId offset");
const _: () = assert!(core::mem::offset_of!(SResControlSCReallocMsg, bZeroRequest) == 9, "SResControlSCReallocMsg.bZeroRequest offset");
const _: () = assert!(core::mem::size_of::<SRecControlSCReallocAllMsg>() == 5, "SRecControlSCReallocAllMsg size");
const _: () = assert!(core::mem::offset_of!(SRecControlSCReallocAllMsg, header) == 0, "SRecControlSCReallocAllMsg.header offset");
const _: () = assert!(core::mem::offset_of!(SRecControlSCReallocAllMsg, dwServerId) == 1, "SRecControlSCReallocAllMsg.dwServerId offset");
const _: () = assert!(core::mem::size_of::<CSC_MSG_PET_AUTO_COLLECT>() == 9, "CSC_MSG_PET_AUTO_COLLECT size");
const _: () = assert!(core::mem::offset_of!(CSC_MSG_PET_AUTO_COLLECT, uidPet) == 0, "CSC_MSG_PET_AUTO_COLLECT.uidPet offset");
const _: () = assert!(core::mem::offset_of!(CSC_MSG_PET_AUTO_COLLECT, bSwitch) == 8, "CSC_MSG_PET_AUTO_COLLECT.bSwitch offset");
const _: () = assert!(core::mem::size_of::<SS_MSG_OPENBOX>() == 9, "SS_MSG_OPENBOX size");
const _: () = assert!(core::mem::offset_of!(SS_MSG_OPENBOX, uidBox) == 0, "SS_MSG_OPENBOX.uidBox offset");
const _: () = assert!(core::mem::offset_of!(SS_MSG_OPENBOX, cType) == 8, "SS_MSG_OPENBOX.cType offset");
const _: () = assert!(core::mem::size_of::<CS_PetStatusChange>() == 10, "CS_PetStatusChange size");
const _: () = assert!(core::mem::offset_of!(CS_PetStatusChange, byPetType) == 0, "CS_PetStatusChange.byPetType offset");
const _: () = assert!(core::mem::offset_of!(CS_PetStatusChange, byPetStatus) == 1, "CS_PetStatusChange.byPetStatus offset");
const _: () = assert!(core::mem::offset_of!(CS_PetStatusChange, uidAttackTarget) == 2, "CS_PetStatusChange.uidAttackTarget offset");
const _: () = assert!(core::mem::size_of::<CS_PetPickupSwitch>() == 6, "CS_PetPickupSwitch size");
const _: () = assert!(core::mem::offset_of!(CS_PetPickupSwitch, byPetType) == 0, "CS_PetPickupSwitch.byPetType offset");
const _: () = assert!(core::mem::offset_of!(CS_PetPickupSwitch, bIsOpen) == 1, "CS_PetPickupSwitch.bIsOpen offset");
const _: () = assert!(core::mem::offset_of!(CS_PetPickupSwitch, byGoodsNum) == 5, "CS_PetPickupSwitch.byGoodsNum offset");
const _: () = assert!(core::mem::size_of::<stCollectionInfo>() == 12, "stCollectionInfo size");
const _: () = assert!(core::mem::offset_of!(stCollectionInfo, uidCollection) == 0, "stCollectionInfo.uidCollection offset");
const _: () = assert!(core::mem::offset_of!(stCollectionInfo, ptLoc) == 8, "stCollectionInfo.ptLoc offset");
const _: () = assert!(core::mem::size_of::<stBenefitTran>() == 39, "stBenefitTran size");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, byType) == 0, "stBenefitTran.byType offset");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, dwSrcActorID) == 1, "stBenefitTran.dwSrcActorID offset");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, dwDstActorID) == 5, "stBenefitTran.dwDstActorID offset");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, dwDstUserID) == 9, "stBenefitTran.dwDstUserID offset");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, dwDstName) == 13, "stBenefitTran.dwDstName offset");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, uMoney) == 31, "stBenefitTran.uMoney offset");
const _: () = assert!(core::mem::offset_of!(stBenefitTran, uGoodsNum) == 35, "stBenefitTran.uGoodsNum offset");
const _: () = assert!(core::mem::size_of::<ST_TranMsgBase>() == 19, "ST_TranMsgBase size");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, bySrc) == 0, "ST_TranMsgBase.bySrc offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, byTarget) == 1, "ST_TranMsgBase.byTarget offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, byMsg) == 2, "ST_TranMsgBase.byMsg offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, lUserID) == 3, "ST_TranMsgBase.lUserID offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, lActorID) == 7, "ST_TranMsgBase.lActorID offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, lIP) == 11, "ST_TranMsgBase.lIP offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsgBase, dwEnterCode) == 15, "ST_TranMsgBase.dwEnterCode offset");
const _: () = assert!(core::mem::size_of::<ST_TranMsg_Log>() == 27, "ST_TranMsg_Log size");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Log, lUserID_old) == 19, "ST_TranMsg_Log.lUserID_old offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Log, lActorID_old) == 23, "ST_TranMsg_Log.lActorID_old offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Log, base_) == 0, "ST_TranMsg_Log base");
const _: () = assert!(core::mem::size_of::<ST_TranMsg_Sys>() == 63, "ST_TranMsg_Sys size");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Sys, szSys) == 19, "ST_TranMsg_Sys.szSys offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Sys, base_) == 0, "ST_TranMsg_Sys base");
const _: () = assert!(core::mem::size_of::<ST_TranMsg_Game>() == 67, "ST_TranMsg_Game size");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Game, nUidNum) == 19, "ST_TranMsg_Game.nUidNum offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Game, uid) == 23, "ST_TranMsg_Game.uid offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Game, nFindNum) == 63, "ST_TranMsg_Game.nFindNum offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Game, base_) == 0, "ST_TranMsg_Game base");
const _: () = assert!(core::mem::size_of::<ST_TranMsg_Pross>() == 27, "ST_TranMsg_Pross size");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Pross, nFindType) == 19, "ST_TranMsg_Pross.nFindType offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Pross, nFindNum) == 23, "ST_TranMsg_Pross.nFindNum offset");
const _: () = assert!(core::mem::offset_of!(ST_TranMsg_Pross, base_) == 0, "ST_TranMsg_Pross base");
const _: () = assert!(core::mem::size_of::<SC_MSG_SET_SLEEP_INFO>() == 21, "SC_MSG_SET_SLEEP_INFO size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_SLEEP_INFO, ptTile) == 0, "SC_MSG_SET_SLEEP_INFO.ptTile offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_SLEEP_INFO, nDir) == 8, "SC_MSG_SET_SLEEP_INFO.nDir offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_SLEEP_INFO, ptOffset) == 12, "SC_MSG_SET_SLEEP_INFO.ptOffset offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_SET_SLEEP_INFO, nSwitch) == 20, "SC_MSG_SET_SLEEP_INFO.nSwitch offset");
const _: () = assert!(core::mem::size_of::<CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT>() == 8, "CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT, uidLooked) == 0, "CS_MSG_LOOK_ACTOR_BATTLEACH_CONTEXT.uidLooked offset");
const _: () = assert!(core::mem::size_of::<SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT>() == 52, "SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT size");
const _: () = assert!(core::mem::offset_of!(SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT, uidMaster) == 0, "SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT.uidMaster offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT, nBattleAchValue) == 8, "SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT.nBattleAchValue offset");
const _: () = assert!(core::mem::offset_of!(SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT, nBattleAchPropID) == 12, "SC_MSG_UPDATE_ACTOR_BATTLEACH_CONTEXT.nBattleAchPropID offset");
