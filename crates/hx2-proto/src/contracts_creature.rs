//! 由 tools/rustgen/gen_contracts.py 从 Common/DCreatureProp.h 生成，请勿手改。
//! 12 个结构体 / 375 个字段，全部 #[repr(C, packed)] 复刻 VC6 的 #pragma pack(1)。
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

// ===== 源码里的数组长度常量（值见 docs/HX2/P3-Rust架构映射.md 第 5 节）=====
pub const ACTOR_NAME_LEN: usize = 18;
pub const CREATURE_SHORTCUT_BUF_LEN: usize = 138;
pub const EN_SET_NAME_EFFECT_MAX: usize = 6;
pub const NAME_PREFIX_LEN: usize = 32;
pub const NPC_NAME_LEN: usize = 32;

use crate::types::{POINT, POINTS};

/// SACTOR_PROP_PUBLIC  (Common/DCreatureProp.h:870)  size=179
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTOR_PROP_PUBLIC {
    pub szName: [u8; ACTOR_NAME_LEN],
    pub szClanName: [u8; 40],
    pub ptLoc: POINTS,
    pub nDir: i32,
    pub nCurActState: i32,
    pub nHPCur: i32,
    pub nHPMaxCur: i32,
    pub nMPCur: i32,
    pub nMPMaxCur: i32,
    pub nWalkStyle: i32,
    pub nMoveSpeed: i32,
    pub nMoveSpeedNew: i32,
    pub nSex: i32,
    pub nCampID: i32,
    pub nPeerageLevel: i32,
    pub nExploitLevel: i32,
    pub nHeadResID: i32,
    pub nHairStyle: i32,
    pub nClanID: i32,
    pub nIsFighting: i32,
    pub nActorDBID: i32,
    pub HairBuff: [u8; 3],
    pub nVehicalViewID: i32,
    pub nBrotherHoodID: i32,
    pub nBrotherHoodRights: i32,
    pub szBrotherHoodName: [u8; ACTOR_NAME_LEN],
    pub nBattleTeamID: i32,
    pub nShowCap: i32,
    pub nMinMapResID: i32,
}

impl Default for SACTOR_PROP_PUBLIC {
    fn default() -> Self {
        Self {
            szName: [0u8; ACTOR_NAME_LEN],
            szClanName: [0u8; 40],
            ptLoc: Default::default(),
            nDir: 0,
            nCurActState: 0,
            nHPCur: 0,
            nHPMaxCur: 0,
            nMPCur: 0,
            nMPMaxCur: 0,
            nWalkStyle: 0,
            nMoveSpeed: 0,
            nMoveSpeedNew: 0,
            nSex: 0,
            nCampID: 0,
            nPeerageLevel: 0,
            nExploitLevel: 0,
            nHeadResID: 0,
            nHairStyle: 0,
            nClanID: 0,
            nIsFighting: 0,
            nActorDBID: 0,
            HairBuff: [0u8; 3],
            nVehicalViewID: 0,
            nBrotherHoodID: 0,
            nBrotherHoodRights: 0,
            szBrotherHoodName: [0u8; ACTOR_NAME_LEN],
            nBattleTeamID: 0,
            nShowCap: 0,
            nMinMapResID: 0,
        }
    }
}

/// SACTOR_PROP_PRIVATE  (Common/DCreatureProp.h:924)  size=725, base=SACTOR_PROP_PUBLIC
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTOR_PROP_PRIVATE {
    pub base_: SACTOR_PROP_PUBLIC,
    pub nUserDBID: i32,
    pub nHide: i32,
    pub nCR_Hide: i32,
    pub nCommA_B: i32,
    pub nNeutral: i32,
    pub nBase_Level: i32,
    pub szShortcutBuf: [u8; CREATURE_SHORTCUT_BUF_LEN],
    pub nGame_M_Hold: i32,
    pub nGame_M_WareHouse: i32,
    pub nGame_M_Home: i32,
    pub nShoppingMoney: i32,
    pub nEquip_C_ID: i32,
    pub nPacket_C_ID: i32,
    pub nEquip_C_Temp_ID: i32,
    pub nPacket_C_Bags_ID: i32,
    pub nWeapon_Type: i32,
    pub nArmor_Type: i32,
    pub nWareLevel: i32,
    pub nHunger: i32,
    pub nHungerMax: i32,
    pub nHunger_Add: i32,
    pub nHunger_Per_Add: i32,
    pub nCanTrade: i32,
    pub nCanAccept: i32,
    pub nIsGM: i32,
    pub nMorale: i32,
    pub nMorale_Max: i32,
    pub nGrowP: i32,
    pub nExploitCur: i32,
    pub nNextLExploit: i32,
    pub nTotalE_High: i32,
    pub nNewMail: i32,
    pub nRMB_Center: i32,
    pub nRMB_World: i32,
    pub nIsLeader: i32,
    pub nLandNum: i32,
    pub nLevelTime: i32,
    pub nBattlePower: i32,
    pub nMediaID: i32,
    pub nEnCryptFlag: i32,
    pub nNovice_In1: i32,
    pub nNovice_Out1: i32,
    pub nNovice_In2: i32,
    pub nNovice_Out2: i32,
    pub nNovice_In3: i32,
    pub nNovice_Out3: i32,
    pub nForbid_Config: i32,
    pub nConfig: i32,
    pub nHave_Battle: i32,
    pub nKillMNum: i32,
    pub nAutoCollect: i32,
    pub nAutoC_Param: i32,
    pub nBigClanID: i32,
    pub nBattleCampID: i32,
    pub nPKState: i32,
    pub PKCrimeValue: i32,
    pub nEarnings: i32,
    pub nIsChild: i32,
    pub nActor_VIP: i32,
    pub nIsPropForbidden: i32,
    pub nHouseParam_1: i32,
    pub nHouseParam_2: i32,
    pub nWatchingTargetID: i32,
    pub nReputeInLaJu: i32,
    pub nArenaLevel: i32,
    pub nArenaPoints: i32,
    pub nExpMultip: i32,
    pub nBindQQID: i32,
    pub lOverflowExp: i32,
    pub lConsumeExp: i32,
    pub lConsumeSliver: i32,
    pub nPKMode: i32,
    pub nWarePassWord: i32,
    pub nClose_A: i32,
    pub nPowder_A: i32,
    pub nMagic_A: i32,
    pub nBuilder_A: i32,
    pub nCommA_Time: i32,
    pub nClose_D: i32,
    pub nPowder_D: i32,
    pub nMagic_D: i32,
    pub nBuilder_D: i32,
    pub nAll_D: i32,
    pub nClose_Dead: i32,
    pub nPowder_Dead: i32,
    pub nMagic_Dead: i32,
    pub nBuilder_Dead: i32,
    pub nClose_Dead_L: i32,
    pub nPowder_Dead_L: i32,
    pub nMagic_Dead_L: i32,
    pub nBuilder_Dead_L: i32,
    pub nDead_Def: i32,
    pub nDead_Hurt: i32,
    pub nHit: i32,
    pub nMiss: i32,
    pub nHurt_Add: i32,
    pub nHurt_Reduce: i32,
    pub nAG_Add: i32,
    pub nAG_Hurt_Add: i32,
    pub nBlock_Add: i32,
    pub nBlock_P_Add: i32,
    pub nInPKMap: i32,
    pub nPK_Team: i32,
}

impl Default for SACTOR_PROP_PRIVATE {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nUserDBID: 0,
            nHide: 0,
            nCR_Hide: 0,
            nCommA_B: 0,
            nNeutral: 0,
            nBase_Level: 0,
            szShortcutBuf: [0u8; CREATURE_SHORTCUT_BUF_LEN],
            nGame_M_Hold: 0,
            nGame_M_WareHouse: 0,
            nGame_M_Home: 0,
            nShoppingMoney: 0,
            nEquip_C_ID: 0,
            nPacket_C_ID: 0,
            nEquip_C_Temp_ID: 0,
            nPacket_C_Bags_ID: 0,
            nWeapon_Type: 0,
            nArmor_Type: 0,
            nWareLevel: 0,
            nHunger: 0,
            nHungerMax: 0,
            nHunger_Add: 0,
            nHunger_Per_Add: 0,
            nCanTrade: 0,
            nCanAccept: 0,
            nIsGM: 0,
            nMorale: 0,
            nMorale_Max: 0,
            nGrowP: 0,
            nExploitCur: 0,
            nNextLExploit: 0,
            nTotalE_High: 0,
            nNewMail: 0,
            nRMB_Center: 0,
            nRMB_World: 0,
            nIsLeader: 0,
            nLandNum: 0,
            nLevelTime: 0,
            nBattlePower: 0,
            nMediaID: 0,
            nEnCryptFlag: 0,
            nNovice_In1: 0,
            nNovice_Out1: 0,
            nNovice_In2: 0,
            nNovice_Out2: 0,
            nNovice_In3: 0,
            nNovice_Out3: 0,
            nForbid_Config: 0,
            nConfig: 0,
            nHave_Battle: 0,
            nKillMNum: 0,
            nAutoCollect: 0,
            nAutoC_Param: 0,
            nBigClanID: 0,
            nBattleCampID: 0,
            nPKState: 0,
            PKCrimeValue: 0,
            nEarnings: 0,
            nIsChild: 0,
            nActor_VIP: 0,
            nIsPropForbidden: 0,
            nHouseParam_1: 0,
            nHouseParam_2: 0,
            nWatchingTargetID: 0,
            nReputeInLaJu: 0,
            nArenaLevel: 0,
            nArenaPoints: 0,
            nExpMultip: 0,
            nBindQQID: 0,
            lOverflowExp: 0,
            lConsumeExp: 0,
            lConsumeSliver: 0,
            nPKMode: 0,
            nWarePassWord: 0,
            nClose_A: 0,
            nPowder_A: 0,
            nMagic_A: 0,
            nBuilder_A: 0,
            nCommA_Time: 0,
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
            nHit: 0,
            nMiss: 0,
            nHurt_Add: 0,
            nHurt_Reduce: 0,
            nAG_Add: 0,
            nAG_Hurt_Add: 0,
            nBlock_Add: 0,
            nBlock_P_Add: 0,
            nInPKMap: 0,
            nPK_Team: 0,
        }
    }
}

/// SACTOR_PROP_ALL  (Common/DCreatureProp.h:1073)  size=1247, base=SACTOR_PROP_PRIVATE
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTOR_PROP_ALL {
    pub base_: SACTOR_PROP_PRIVATE,
    pub nHP_Add: i32,
    pub nMP_Add: i32,
    pub nClose_A_Add: i32,
    pub nPowder_A_Add: i32,
    pub nMagic_A_Add: i32,
    pub nBuilder_A_Add: i32,
    pub nCommA_Add: i32,
    pub nClose_D_Add: i32,
    pub nPowder_D_Add: i32,
    pub nMagic_D_Add: i32,
    pub nBuilder_D_Add: i32,
    pub nAll_D_Add: i32,
    pub nClose_Dead_Add: i32,
    pub nPowder_Dead_Add: i32,
    pub nMagic_Dead_Add: i32,
    pub nBuilder_Dead_Add: i32,
    pub nClose_Dead_L_Add: i32,
    pub nPowder_Dead_L_Add: i32,
    pub nMagic_Dead_L_Add: i32,
    pub nBuilder_Dead_L_Add: i32,
    pub nDead_Def_Add: i32,
    pub nDead_Hurt_Add: i32,
    pub nHit_Add: i32,
    pub nMiss_Add: i32,
    pub nMoveSpeed_Add: i32,
    pub nHP_Per_Add: i32,
    pub nMP_Per_Add: i32,
    pub nClose_A_Per_Add: i32,
    pub nPowder_A_Per_Add: i32,
    pub nMagic_A_Per_Add: i32,
    pub nBuilder_A_Per_Add: i32,
    pub nCommA_Per_Add: i32,
    pub nClose_D_Per_Add: i32,
    pub nPowder_D_Per_Add: i32,
    pub nMagic_D_Per_Add: i32,
    pub nBuilder_D_Per_Add: i32,
    pub nAll_D_Per_Add: i32,
    pub nHit_Per_Add: i32,
    pub nMiss_Per_Add: i32,
    pub nMoveSpeed_Per_Add: i32,
    pub BagsBuffer: [u8; 14],
    pub ConSkillBuffer: [u8; 120],
    pub OtherBuff: [u8; 16],
    pub ReserveBuff: [u8; 128],
    pub nBackMap_Old: i32,
    pub ptBack_Old: POINT,
    pub nLastTime: i32,
    pub nHide_Force: i32,
    pub nUseNewWnd: i32,
    pub RankBuff: [u8; 60],
}

impl Default for SACTOR_PROP_ALL {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nHP_Add: 0,
            nMP_Add: 0,
            nClose_A_Add: 0,
            nPowder_A_Add: 0,
            nMagic_A_Add: 0,
            nBuilder_A_Add: 0,
            nCommA_Add: 0,
            nClose_D_Add: 0,
            nPowder_D_Add: 0,
            nMagic_D_Add: 0,
            nBuilder_D_Add: 0,
            nAll_D_Add: 0,
            nClose_Dead_Add: 0,
            nPowder_Dead_Add: 0,
            nMagic_Dead_Add: 0,
            nBuilder_Dead_Add: 0,
            nClose_Dead_L_Add: 0,
            nPowder_Dead_L_Add: 0,
            nMagic_Dead_L_Add: 0,
            nBuilder_Dead_L_Add: 0,
            nDead_Def_Add: 0,
            nDead_Hurt_Add: 0,
            nHit_Add: 0,
            nMiss_Add: 0,
            nMoveSpeed_Add: 0,
            nHP_Per_Add: 0,
            nMP_Per_Add: 0,
            nClose_A_Per_Add: 0,
            nPowder_A_Per_Add: 0,
            nMagic_A_Per_Add: 0,
            nBuilder_A_Per_Add: 0,
            nCommA_Per_Add: 0,
            nClose_D_Per_Add: 0,
            nPowder_D_Per_Add: 0,
            nMagic_D_Per_Add: 0,
            nBuilder_D_Per_Add: 0,
            nAll_D_Per_Add: 0,
            nHit_Per_Add: 0,
            nMiss_Per_Add: 0,
            nMoveSpeed_Per_Add: 0,
            BagsBuffer: [0u8; 14],
            ConSkillBuffer: [0u8; 120],
            OtherBuff: [0u8; 16],
            ReserveBuff: [0u8; 128],
            nBackMap_Old: 0,
            ptBack_Old: Default::default(),
            nLastTime: 0,
            nHide_Force: 0,
            nUseNewWnd: 0,
            RankBuff: [0u8; 60],
        }
    }
}

/// SNPC_PROP_PUBLIC  (Common/DCreatureProp.h:1152)  size=156
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNPC_PROP_PUBLIC {
    pub ptLoc: POINTS,
    pub nDir: i32,
    pub nCurActState: i32,
    pub nHPCur: i32,
    pub nMPCur: i32,
    pub nWalkStyle: i32,
    pub nMoveSpeed: i32,
    pub nCampID: i32,
    pub nMonsterID: i32,
    pub nFastID: i32,
    pub szName: [u8; NPC_NAME_LEN],
    pub szPrefix: [u8; NAME_PREFIX_LEN],
    pub szPostfix: [u8; NAME_PREFIX_LEN],
    pub nCanGather: i32,
    pub nPrizeActorID: i32,
    pub bCantalk: i32,
    pub nNeutral: i32,
    pub nCurDieProfitID: i32,
}

impl Default for SNPC_PROP_PUBLIC {
    fn default() -> Self {
        Self {
            ptLoc: Default::default(),
            nDir: 0,
            nCurActState: 0,
            nHPCur: 0,
            nMPCur: 0,
            nWalkStyle: 0,
            nMoveSpeed: 0,
            nCampID: 0,
            nMonsterID: 0,
            nFastID: 0,
            szName: [0u8; NPC_NAME_LEN],
            szPrefix: [0u8; NAME_PREFIX_LEN],
            szPostfix: [0u8; NAME_PREFIX_LEN],
            nCanGather: 0,
            nPrizeActorID: 0,
            bCantalk: 0,
            nNeutral: 0,
            nCurDieProfitID: 0,
        }
    }
}

/// SNPC_PROP_PRIVATE  (Common/DCreatureProp.h:1188)  size=292, base=SNPC_PROP_PUBLIC
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNPC_PROP_PRIVATE {
    pub base_: SNPC_PROP_PUBLIC,
    pub nHide: i32,
    pub nCR_Hide: i32,
    pub nCommA_B: i32,
    pub nBase_Level: i32,
    pub nHPMaxCur: i32,
    pub nMPMaxCur: i32,
    pub nSex: i32,
    pub ltype: i32,
    pub nAIInfoID: i32,
    pub nBeAttackRadius: i32,
    pub nInPKMap: i32,
    pub nPK_Team: i32,
    pub nClose_A: i32,
    pub nPowder_A: i32,
    pub nMagic_A: i32,
    pub nBuilder_A: i32,
    pub nCommA_Time: i32,
    pub nClose_D: i32,
    pub nPowder_D: i32,
    pub nMagic_D: i32,
    pub nBuilder_D: i32,
    pub nAll_D: i32,
    pub nClose_Dead: i32,
    pub nPowder_Dead: i32,
    pub nMagic_Dead: i32,
    pub nBuilder_Dead: i32,
    pub nClose_Dead_L: i32,
    pub nPowder_Dead_L: i32,
    pub nMagic_Dead_L: i32,
    pub nBuilder_Dead_L: i32,
    pub nDead_Def: i32,
    pub nDead_Hurt: i32,
    pub nHit: i32,
    pub nMiss: i32,
}

impl Default for SNPC_PROP_PRIVATE {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nHide: 0,
            nCR_Hide: 0,
            nCommA_B: 0,
            nBase_Level: 0,
            nHPMaxCur: 0,
            nMPMaxCur: 0,
            nSex: 0,
            ltype: 0,
            nAIInfoID: 0,
            nBeAttackRadius: 0,
            nInPKMap: 0,
            nPK_Team: 0,
            nClose_A: 0,
            nPowder_A: 0,
            nMagic_A: 0,
            nBuilder_A: 0,
            nCommA_Time: 0,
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
            nHit: 0,
            nMiss: 0,
        }
    }
}

/// SNPC_PROP_ALL  (Common/DCreatureProp.h:1247)  size=480, base=SNPC_PROP_PRIVATE
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNPC_PROP_ALL {
    pub base_: SNPC_PROP_PRIVATE,
    pub nHP_Add: i32,
    pub nMP_Add: i32,
    pub nClose_A_Add: i32,
    pub nPowder_A_Add: i32,
    pub nMagic_A_Add: i32,
    pub nBuilder_A_Add: i32,
    pub nCommA_Add: i32,
    pub nClose_D_Add: i32,
    pub nPowder_D_Add: i32,
    pub nMagic_D_Add: i32,
    pub nBuilder_D_Add: i32,
    pub nAll_D_Add: i32,
    pub nClose_Dead_Add: i32,
    pub nPowder_Dead_Add: i32,
    pub nMagic_Dead_Add: i32,
    pub nBuilder_Dead_Add: i32,
    pub nClose_Dead_L_Add: i32,
    pub nPowder_Dead_L_Add: i32,
    pub nMagic_Dead_L_Add: i32,
    pub nBuilder_Dead_L_Add: i32,
    pub nDead_Def_Add: i32,
    pub nDead_Hurt_Add: i32,
    pub nHit_Add: i32,
    pub nMiss_Add: i32,
    pub nMoveSpeed_Add: i32,
    pub nHurt_Add: i32,
    pub nHurt_Reduce: i32,
    pub nAG_Add: i32,
    pub nAG_Hurt_Add: i32,
    pub nBlock_Add: i32,
    pub nBlock_P_Add: i32,
    pub nHP_Per_Add: i32,
    pub nMP_Per_Add: i32,
    pub nClose_A_Per_Add: i32,
    pub nPowder_A_Per_Add: i32,
    pub nMagic_A_Per_Add: i32,
    pub nBuilder_A_Per_Add: i32,
    pub nCommA_Per_Add: i32,
    pub nClose_D_Per_Add: i32,
    pub nPowder_D_Per_Add: i32,
    pub nMagic_D_Per_Add: i32,
    pub nBuilder_D_Per_Add: i32,
    pub nAll_D_Per_Add: i32,
    pub nHit_Per_Add: i32,
    pub nMiss_Per_Add: i32,
    pub nMoveSpeed_Per_Add: i32,
    pub nHide_Force: i32,
}

impl Default for SNPC_PROP_ALL {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nHP_Add: 0,
            nMP_Add: 0,
            nClose_A_Add: 0,
            nPowder_A_Add: 0,
            nMagic_A_Add: 0,
            nBuilder_A_Add: 0,
            nCommA_Add: 0,
            nClose_D_Add: 0,
            nPowder_D_Add: 0,
            nMagic_D_Add: 0,
            nBuilder_D_Add: 0,
            nAll_D_Add: 0,
            nClose_Dead_Add: 0,
            nPowder_Dead_Add: 0,
            nMagic_Dead_Add: 0,
            nBuilder_Dead_Add: 0,
            nClose_Dead_L_Add: 0,
            nPowder_Dead_L_Add: 0,
            nMagic_Dead_L_Add: 0,
            nBuilder_Dead_L_Add: 0,
            nDead_Def_Add: 0,
            nDead_Hurt_Add: 0,
            nHit_Add: 0,
            nMiss_Add: 0,
            nMoveSpeed_Add: 0,
            nHurt_Add: 0,
            nHurt_Reduce: 0,
            nAG_Add: 0,
            nAG_Hurt_Add: 0,
            nBlock_Add: 0,
            nBlock_P_Add: 0,
            nHP_Per_Add: 0,
            nMP_Per_Add: 0,
            nClose_A_Per_Add: 0,
            nPowder_A_Per_Add: 0,
            nMagic_A_Per_Add: 0,
            nBuilder_A_Per_Add: 0,
            nCommA_Per_Add: 0,
            nClose_D_Per_Add: 0,
            nPowder_D_Per_Add: 0,
            nMagic_D_Per_Add: 0,
            nBuilder_D_Per_Add: 0,
            nAll_D_Per_Add: 0,
            nHit_Per_Add: 0,
            nMiss_Per_Add: 0,
            nMoveSpeed_Per_Add: 0,
            nHide_Force: 0,
        }
    }
}

/// SACTOR_PROP_NAME_EFFECT  (Common/DCreatureProp.h:1326)  size=57
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTOR_PROP_NAME_EFFECT {
    pub aTimeLast: [u16; EN_SET_NAME_EFFECT_MAX],
    pub szPrefixName: [u8; ACTOR_NAME_LEN],
    pub aclrPrefixName: [u8; 3],
    pub aclrName: [u8; 3],
    pub szPostfixName: [u8; ACTOR_NAME_LEN],
    pub aclrPostfixName: [u8; 3],
}

impl Default for SACTOR_PROP_NAME_EFFECT {
    fn default() -> Self {
        Self {
            aTimeLast: [0u16; EN_SET_NAME_EFFECT_MAX],
            szPrefixName: [0u8; ACTOR_NAME_LEN],
            aclrPrefixName: [0u8; 3],
            aclrName: [0u8; 3],
            szPostfixName: [0u8; ACTOR_NAME_LEN],
            aclrPostfixName: [0u8; 3],
        }
    }
}

/// SNPC_PROP_PUBLIC_Client  (Common/DCreatureProp.h:1343)  size=41
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNPC_PROP_PUBLIC_Client {
    pub ptLoc: POINTS,
    pub nDir: u8,
    pub nCurActState: u8,
    pub nHPCur: i32,
    pub nHPMaxCur: i32,
    pub nPKTeamID: i32,
    pub nPrizeActorID: i32,
    pub nMPCur: i16,
    pub nMoveSpeed: i16,
    pub nCampID: u8,
    pub nMonsterID: i32,
    pub nFastID: i32,
    pub nNPCLevel: u8,
    pub chFlag: u8,
    pub nCurDieProfitID: i32,
}

impl Default for SNPC_PROP_PUBLIC_Client {
    fn default() -> Self {
        Self {
            ptLoc: Default::default(),
            nDir: 0,
            nCurActState: 0,
            nHPCur: 0,
            nHPMaxCur: 0,
            nPKTeamID: 0,
            nPrizeActorID: 0,
            nMPCur: 0,
            nMoveSpeed: 0,
            nCampID: 0,
            nMonsterID: 0,
            nFastID: 0,
            nNPCLevel: 0,
            chFlag: 0,
            nCurDieProfitID: 0,
        }
    }
}

/// SACTOR_PROP_PUBLIC_Client  (Common/DCreatureProp.h:1382)  size=73
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTOR_PROP_PUBLIC_Client {
    pub ptLoc: POINTS,
    pub nDir: u8,
    pub nCurActState: u8,
    pub nHPCur: u16,
    pub nHPMaxCur: u16,
    pub nMPCur: u16,
    pub nMPMaxCur: u16,
    pub nPKTeamID: i32,
    pub nWalkStyle: u8,
    pub nMoveSpeed: i16,
    pub nSex: u8,
    pub nCampID: u8,
    pub nExploitLevel: u8,
    pub nHeadResID: u8,
    pub nHairStyle: u8,
    pub nClanID: i32,
    pub nBigClanID: i32,
    pub nBattleCampID: u8,
    pub nPKState: u8,
    pub PKCrimeValue: i32,
    pub chFlag: u8,
    pub nActorDBID: i32,
    pub byEHeroID: [u8; 2],
    pub HairBuff: [u8; 3],
    pub nVehicalViewID: i32,
    pub nBrotherHoodID: i32,
    pub nBrotherHoodRights: i32,
    pub nPKMode: u8,
    pub nBattleTeamID: i32,
    pub nShowCap: u8,
    pub nNameLen: u8,
    pub nClanNameLen: u8,
    pub nNameEffcetLen: u8,
    pub nBrotherHoodNameLen: u8,
    pub nSleepInfoLen: u8,
}

impl Default for SACTOR_PROP_PUBLIC_Client {
    fn default() -> Self {
        Self {
            ptLoc: Default::default(),
            nDir: 0,
            nCurActState: 0,
            nHPCur: 0,
            nHPMaxCur: 0,
            nMPCur: 0,
            nMPMaxCur: 0,
            nPKTeamID: 0,
            nWalkStyle: 0,
            nMoveSpeed: 0,
            nSex: 0,
            nCampID: 0,
            nExploitLevel: 0,
            nHeadResID: 0,
            nHairStyle: 0,
            nClanID: 0,
            nBigClanID: 0,
            nBattleCampID: 0,
            nPKState: 0,
            PKCrimeValue: 0,
            chFlag: 0,
            nActorDBID: 0,
            byEHeroID: [0u8; 2],
            HairBuff: [0u8; 3],
            nVehicalViewID: 0,
            nBrotherHoodID: 0,
            nBrotherHoodRights: 0,
            nPKMode: 0,
            nBattleTeamID: 0,
            nShowCap: 0,
            nNameLen: 0,
            nClanNameLen: 0,
            nNameEffcetLen: 0,
            nBrotherHoodNameLen: 0,
            nSleepInfoLen: 0,
        }
    }
}

/// SACTORPROP_SNYC_PUB  (Common/DCreatureProp.h:1448)  size=14
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTORPROP_SNYC_PUB {
    pub nHPMaxCur: i32,
    pub nMPMaxCur: i32,
    pub nWalkStyle: u16,
    pub nMoveSpeed: u16,
    pub nMoveSpeedNew: u16,
}

impl Default for SACTORPROP_SNYC_PUB {
    fn default() -> Self {
        Self {
            nHPMaxCur: 0,
            nMPMaxCur: 0,
            nWalkStyle: 0,
            nMoveSpeed: 0,
            nMoveSpeedNew: 0,
        }
    }
}

/// SACTORPROP_SNYC  (Common/DCreatureProp.h:1464)  size=72, base=SACTORPROP_SNYC_PUB
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SACTORPROP_SNYC {
    pub base_: SACTORPROP_SNYC_PUB,
    pub nClose_A: u16,
    pub nPowder_A: u16,
    pub nMagic_A: u16,
    pub nBuilder_A: u16,
    pub nCommA_Time: u16,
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
    pub nHit: u16,
    pub nMiss: u16,
    pub nHungerMax: u16,
    pub nHurt_Add: u16,
    pub nHurt_Reduce: u16,
    pub nAG_Add: u16,
    pub nAG_Hurt_Add: u16,
    pub nBlock_Add: u16,
    pub nBlock_P_Add: u16,
}

impl Default for SACTORPROP_SNYC {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            nClose_A: 0,
            nPowder_A: 0,
            nMagic_A: 0,
            nBuilder_A: 0,
            nCommA_Time: 0,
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
            nHit: 0,
            nMiss: 0,
            nHungerMax: 0,
            nHurt_Add: 0,
            nHurt_Reduce: 0,
            nAG_Add: 0,
            nAG_Hurt_Add: 0,
            nBlock_Add: 0,
            nBlock_P_Add: 0,
        }
    }
}

/// SNPCPROP_SNYC_PUB  (Common/DCreatureProp.h:1511)  size=16
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNPCPROP_SNYC_PUB {
    pub nHPMaxCur: i32,
    pub nMPMaxCur: i32,
    pub nWalkStyle: i32,
    pub nMoveSpeed: i32,
}

impl Default for SNPCPROP_SNYC_PUB {
    fn default() -> Self {
        Self {
            nHPMaxCur: 0,
            nMPMaxCur: 0,
            nWalkStyle: 0,
            nMoveSpeed: 0,
        }
    }
}

// ===== 编译期布局断言：错一个字节即编译失败 =====
const _: () = assert!(core::mem::size_of::<SACTOR_PROP_PUBLIC>() == 179, "SACTOR_PROP_PUBLIC size");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, szName) == 0, "SACTOR_PROP_PUBLIC.szName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, szClanName) == 18, "SACTOR_PROP_PUBLIC.szClanName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, ptLoc) == 58, "SACTOR_PROP_PUBLIC.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nDir) == 62, "SACTOR_PROP_PUBLIC.nDir offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nCurActState) == 66, "SACTOR_PROP_PUBLIC.nCurActState offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nHPCur) == 70, "SACTOR_PROP_PUBLIC.nHPCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nHPMaxCur) == 74, "SACTOR_PROP_PUBLIC.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nMPCur) == 78, "SACTOR_PROP_PUBLIC.nMPCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nMPMaxCur) == 82, "SACTOR_PROP_PUBLIC.nMPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nWalkStyle) == 86, "SACTOR_PROP_PUBLIC.nWalkStyle offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nMoveSpeed) == 90, "SACTOR_PROP_PUBLIC.nMoveSpeed offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nMoveSpeedNew) == 94, "SACTOR_PROP_PUBLIC.nMoveSpeedNew offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nSex) == 98, "SACTOR_PROP_PUBLIC.nSex offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nCampID) == 102, "SACTOR_PROP_PUBLIC.nCampID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nPeerageLevel) == 106, "SACTOR_PROP_PUBLIC.nPeerageLevel offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nExploitLevel) == 110, "SACTOR_PROP_PUBLIC.nExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nHeadResID) == 114, "SACTOR_PROP_PUBLIC.nHeadResID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nHairStyle) == 118, "SACTOR_PROP_PUBLIC.nHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nClanID) == 122, "SACTOR_PROP_PUBLIC.nClanID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nIsFighting) == 126, "SACTOR_PROP_PUBLIC.nIsFighting offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nActorDBID) == 130, "SACTOR_PROP_PUBLIC.nActorDBID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, HairBuff) == 134, "SACTOR_PROP_PUBLIC.HairBuff offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nVehicalViewID) == 137, "SACTOR_PROP_PUBLIC.nVehicalViewID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nBrotherHoodID) == 141, "SACTOR_PROP_PUBLIC.nBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nBrotherHoodRights) == 145, "SACTOR_PROP_PUBLIC.nBrotherHoodRights offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, szBrotherHoodName) == 149, "SACTOR_PROP_PUBLIC.szBrotherHoodName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nBattleTeamID) == 167, "SACTOR_PROP_PUBLIC.nBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nShowCap) == 171, "SACTOR_PROP_PUBLIC.nShowCap offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC, nMinMapResID) == 175, "SACTOR_PROP_PUBLIC.nMinMapResID offset");
const _: () = assert!(core::mem::size_of::<SACTOR_PROP_PRIVATE>() == 725, "SACTOR_PROP_PRIVATE size");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nUserDBID) == 179, "SACTOR_PROP_PRIVATE.nUserDBID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHide) == 183, "SACTOR_PROP_PRIVATE.nHide offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nCR_Hide) == 187, "SACTOR_PROP_PRIVATE.nCR_Hide offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nCommA_B) == 191, "SACTOR_PROP_PRIVATE.nCommA_B offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNeutral) == 195, "SACTOR_PROP_PRIVATE.nNeutral offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBase_Level) == 199, "SACTOR_PROP_PRIVATE.nBase_Level offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, szShortcutBuf) == 203, "SACTOR_PROP_PRIVATE.szShortcutBuf offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nGame_M_Hold) == 341, "SACTOR_PROP_PRIVATE.nGame_M_Hold offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nGame_M_WareHouse) == 345, "SACTOR_PROP_PRIVATE.nGame_M_WareHouse offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nGame_M_Home) == 349, "SACTOR_PROP_PRIVATE.nGame_M_Home offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nShoppingMoney) == 353, "SACTOR_PROP_PRIVATE.nShoppingMoney offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nEquip_C_ID) == 357, "SACTOR_PROP_PRIVATE.nEquip_C_ID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPacket_C_ID) == 361, "SACTOR_PROP_PRIVATE.nPacket_C_ID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nEquip_C_Temp_ID) == 365, "SACTOR_PROP_PRIVATE.nEquip_C_Temp_ID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPacket_C_Bags_ID) == 369, "SACTOR_PROP_PRIVATE.nPacket_C_Bags_ID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nWeapon_Type) == 373, "SACTOR_PROP_PRIVATE.nWeapon_Type offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nArmor_Type) == 377, "SACTOR_PROP_PRIVATE.nArmor_Type offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nWareLevel) == 381, "SACTOR_PROP_PRIVATE.nWareLevel offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHunger) == 385, "SACTOR_PROP_PRIVATE.nHunger offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHungerMax) == 389, "SACTOR_PROP_PRIVATE.nHungerMax offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHunger_Add) == 393, "SACTOR_PROP_PRIVATE.nHunger_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHunger_Per_Add) == 397, "SACTOR_PROP_PRIVATE.nHunger_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nCanTrade) == 401, "SACTOR_PROP_PRIVATE.nCanTrade offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nCanAccept) == 405, "SACTOR_PROP_PRIVATE.nCanAccept offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nIsGM) == 409, "SACTOR_PROP_PRIVATE.nIsGM offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMorale) == 413, "SACTOR_PROP_PRIVATE.nMorale offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMorale_Max) == 417, "SACTOR_PROP_PRIVATE.nMorale_Max offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nGrowP) == 421, "SACTOR_PROP_PRIVATE.nGrowP offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nExploitCur) == 425, "SACTOR_PROP_PRIVATE.nExploitCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNextLExploit) == 429, "SACTOR_PROP_PRIVATE.nNextLExploit offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nTotalE_High) == 433, "SACTOR_PROP_PRIVATE.nTotalE_High offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNewMail) == 437, "SACTOR_PROP_PRIVATE.nNewMail offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nRMB_Center) == 441, "SACTOR_PROP_PRIVATE.nRMB_Center offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nRMB_World) == 445, "SACTOR_PROP_PRIVATE.nRMB_World offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nIsLeader) == 449, "SACTOR_PROP_PRIVATE.nIsLeader offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nLandNum) == 453, "SACTOR_PROP_PRIVATE.nLandNum offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nLevelTime) == 457, "SACTOR_PROP_PRIVATE.nLevelTime offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBattlePower) == 461, "SACTOR_PROP_PRIVATE.nBattlePower offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMediaID) == 465, "SACTOR_PROP_PRIVATE.nMediaID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nEnCryptFlag) == 469, "SACTOR_PROP_PRIVATE.nEnCryptFlag offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNovice_In1) == 473, "SACTOR_PROP_PRIVATE.nNovice_In1 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNovice_Out1) == 477, "SACTOR_PROP_PRIVATE.nNovice_Out1 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNovice_In2) == 481, "SACTOR_PROP_PRIVATE.nNovice_In2 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNovice_Out2) == 485, "SACTOR_PROP_PRIVATE.nNovice_Out2 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNovice_In3) == 489, "SACTOR_PROP_PRIVATE.nNovice_In3 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nNovice_Out3) == 493, "SACTOR_PROP_PRIVATE.nNovice_Out3 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nForbid_Config) == 497, "SACTOR_PROP_PRIVATE.nForbid_Config offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nConfig) == 501, "SACTOR_PROP_PRIVATE.nConfig offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHave_Battle) == 505, "SACTOR_PROP_PRIVATE.nHave_Battle offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nKillMNum) == 509, "SACTOR_PROP_PRIVATE.nKillMNum offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nAutoCollect) == 513, "SACTOR_PROP_PRIVATE.nAutoCollect offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nAutoC_Param) == 517, "SACTOR_PROP_PRIVATE.nAutoC_Param offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBigClanID) == 521, "SACTOR_PROP_PRIVATE.nBigClanID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBattleCampID) == 525, "SACTOR_PROP_PRIVATE.nBattleCampID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPKState) == 529, "SACTOR_PROP_PRIVATE.nPKState offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, PKCrimeValue) == 533, "SACTOR_PROP_PRIVATE.PKCrimeValue offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nEarnings) == 537, "SACTOR_PROP_PRIVATE.nEarnings offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nIsChild) == 541, "SACTOR_PROP_PRIVATE.nIsChild offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nActor_VIP) == 545, "SACTOR_PROP_PRIVATE.nActor_VIP offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nIsPropForbidden) == 549, "SACTOR_PROP_PRIVATE.nIsPropForbidden offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHouseParam_1) == 553, "SACTOR_PROP_PRIVATE.nHouseParam_1 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHouseParam_2) == 557, "SACTOR_PROP_PRIVATE.nHouseParam_2 offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nWatchingTargetID) == 561, "SACTOR_PROP_PRIVATE.nWatchingTargetID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nReputeInLaJu) == 565, "SACTOR_PROP_PRIVATE.nReputeInLaJu offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nArenaLevel) == 569, "SACTOR_PROP_PRIVATE.nArenaLevel offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nArenaPoints) == 573, "SACTOR_PROP_PRIVATE.nArenaPoints offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nExpMultip) == 577, "SACTOR_PROP_PRIVATE.nExpMultip offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBindQQID) == 581, "SACTOR_PROP_PRIVATE.nBindQQID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, lOverflowExp) == 585, "SACTOR_PROP_PRIVATE.lOverflowExp offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, lConsumeExp) == 589, "SACTOR_PROP_PRIVATE.lConsumeExp offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, lConsumeSliver) == 593, "SACTOR_PROP_PRIVATE.lConsumeSliver offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPKMode) == 597, "SACTOR_PROP_PRIVATE.nPKMode offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nWarePassWord) == 601, "SACTOR_PROP_PRIVATE.nWarePassWord offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nClose_A) == 605, "SACTOR_PROP_PRIVATE.nClose_A offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPowder_A) == 609, "SACTOR_PROP_PRIVATE.nPowder_A offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMagic_A) == 613, "SACTOR_PROP_PRIVATE.nMagic_A offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBuilder_A) == 617, "SACTOR_PROP_PRIVATE.nBuilder_A offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nCommA_Time) == 621, "SACTOR_PROP_PRIVATE.nCommA_Time offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nClose_D) == 625, "SACTOR_PROP_PRIVATE.nClose_D offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPowder_D) == 629, "SACTOR_PROP_PRIVATE.nPowder_D offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMagic_D) == 633, "SACTOR_PROP_PRIVATE.nMagic_D offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBuilder_D) == 637, "SACTOR_PROP_PRIVATE.nBuilder_D offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nAll_D) == 641, "SACTOR_PROP_PRIVATE.nAll_D offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nClose_Dead) == 645, "SACTOR_PROP_PRIVATE.nClose_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPowder_Dead) == 649, "SACTOR_PROP_PRIVATE.nPowder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMagic_Dead) == 653, "SACTOR_PROP_PRIVATE.nMagic_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBuilder_Dead) == 657, "SACTOR_PROP_PRIVATE.nBuilder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nClose_Dead_L) == 661, "SACTOR_PROP_PRIVATE.nClose_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPowder_Dead_L) == 665, "SACTOR_PROP_PRIVATE.nPowder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMagic_Dead_L) == 669, "SACTOR_PROP_PRIVATE.nMagic_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBuilder_Dead_L) == 673, "SACTOR_PROP_PRIVATE.nBuilder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nDead_Def) == 677, "SACTOR_PROP_PRIVATE.nDead_Def offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nDead_Hurt) == 681, "SACTOR_PROP_PRIVATE.nDead_Hurt offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHit) == 685, "SACTOR_PROP_PRIVATE.nHit offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nMiss) == 689, "SACTOR_PROP_PRIVATE.nMiss offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHurt_Add) == 693, "SACTOR_PROP_PRIVATE.nHurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nHurt_Reduce) == 697, "SACTOR_PROP_PRIVATE.nHurt_Reduce offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nAG_Add) == 701, "SACTOR_PROP_PRIVATE.nAG_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nAG_Hurt_Add) == 705, "SACTOR_PROP_PRIVATE.nAG_Hurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBlock_Add) == 709, "SACTOR_PROP_PRIVATE.nBlock_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nBlock_P_Add) == 713, "SACTOR_PROP_PRIVATE.nBlock_P_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nInPKMap) == 717, "SACTOR_PROP_PRIVATE.nInPKMap offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, nPK_Team) == 721, "SACTOR_PROP_PRIVATE.nPK_Team offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PRIVATE, base_) == 0, "SACTOR_PROP_PRIVATE base");
const _: () = assert!(core::mem::size_of::<SACTOR_PROP_ALL>() == 1247, "SACTOR_PROP_ALL size");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nHP_Add) == 725, "SACTOR_PROP_ALL.nHP_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMP_Add) == 729, "SACTOR_PROP_ALL.nMP_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nClose_A_Add) == 733, "SACTOR_PROP_ALL.nClose_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nPowder_A_Add) == 737, "SACTOR_PROP_ALL.nPowder_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMagic_A_Add) == 741, "SACTOR_PROP_ALL.nMagic_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBuilder_A_Add) == 745, "SACTOR_PROP_ALL.nBuilder_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nCommA_Add) == 749, "SACTOR_PROP_ALL.nCommA_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nClose_D_Add) == 753, "SACTOR_PROP_ALL.nClose_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nPowder_D_Add) == 757, "SACTOR_PROP_ALL.nPowder_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMagic_D_Add) == 761, "SACTOR_PROP_ALL.nMagic_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBuilder_D_Add) == 765, "SACTOR_PROP_ALL.nBuilder_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nAll_D_Add) == 769, "SACTOR_PROP_ALL.nAll_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nClose_Dead_Add) == 773, "SACTOR_PROP_ALL.nClose_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nPowder_Dead_Add) == 777, "SACTOR_PROP_ALL.nPowder_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMagic_Dead_Add) == 781, "SACTOR_PROP_ALL.nMagic_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBuilder_Dead_Add) == 785, "SACTOR_PROP_ALL.nBuilder_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nClose_Dead_L_Add) == 789, "SACTOR_PROP_ALL.nClose_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nPowder_Dead_L_Add) == 793, "SACTOR_PROP_ALL.nPowder_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMagic_Dead_L_Add) == 797, "SACTOR_PROP_ALL.nMagic_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBuilder_Dead_L_Add) == 801, "SACTOR_PROP_ALL.nBuilder_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nDead_Def_Add) == 805, "SACTOR_PROP_ALL.nDead_Def_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nDead_Hurt_Add) == 809, "SACTOR_PROP_ALL.nDead_Hurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nHit_Add) == 813, "SACTOR_PROP_ALL.nHit_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMiss_Add) == 817, "SACTOR_PROP_ALL.nMiss_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMoveSpeed_Add) == 821, "SACTOR_PROP_ALL.nMoveSpeed_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nHP_Per_Add) == 825, "SACTOR_PROP_ALL.nHP_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMP_Per_Add) == 829, "SACTOR_PROP_ALL.nMP_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nClose_A_Per_Add) == 833, "SACTOR_PROP_ALL.nClose_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nPowder_A_Per_Add) == 837, "SACTOR_PROP_ALL.nPowder_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMagic_A_Per_Add) == 841, "SACTOR_PROP_ALL.nMagic_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBuilder_A_Per_Add) == 845, "SACTOR_PROP_ALL.nBuilder_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nCommA_Per_Add) == 849, "SACTOR_PROP_ALL.nCommA_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nClose_D_Per_Add) == 853, "SACTOR_PROP_ALL.nClose_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nPowder_D_Per_Add) == 857, "SACTOR_PROP_ALL.nPowder_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMagic_D_Per_Add) == 861, "SACTOR_PROP_ALL.nMagic_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBuilder_D_Per_Add) == 865, "SACTOR_PROP_ALL.nBuilder_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nAll_D_Per_Add) == 869, "SACTOR_PROP_ALL.nAll_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nHit_Per_Add) == 873, "SACTOR_PROP_ALL.nHit_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMiss_Per_Add) == 877, "SACTOR_PROP_ALL.nMiss_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nMoveSpeed_Per_Add) == 881, "SACTOR_PROP_ALL.nMoveSpeed_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, BagsBuffer) == 885, "SACTOR_PROP_ALL.BagsBuffer offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, ConSkillBuffer) == 899, "SACTOR_PROP_ALL.ConSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, OtherBuff) == 1019, "SACTOR_PROP_ALL.OtherBuff offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, ReserveBuff) == 1035, "SACTOR_PROP_ALL.ReserveBuff offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nBackMap_Old) == 1163, "SACTOR_PROP_ALL.nBackMap_Old offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, ptBack_Old) == 1167, "SACTOR_PROP_ALL.ptBack_Old offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nLastTime) == 1175, "SACTOR_PROP_ALL.nLastTime offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nHide_Force) == 1179, "SACTOR_PROP_ALL.nHide_Force offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, nUseNewWnd) == 1183, "SACTOR_PROP_ALL.nUseNewWnd offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, RankBuff) == 1187, "SACTOR_PROP_ALL.RankBuff offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_ALL, base_) == 0, "SACTOR_PROP_ALL base");
const _: () = assert!(core::mem::size_of::<SNPC_PROP_PUBLIC>() == 156, "SNPC_PROP_PUBLIC size");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, ptLoc) == 0, "SNPC_PROP_PUBLIC.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nDir) == 4, "SNPC_PROP_PUBLIC.nDir offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nCurActState) == 8, "SNPC_PROP_PUBLIC.nCurActState offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nHPCur) == 12, "SNPC_PROP_PUBLIC.nHPCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nMPCur) == 16, "SNPC_PROP_PUBLIC.nMPCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nWalkStyle) == 20, "SNPC_PROP_PUBLIC.nWalkStyle offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nMoveSpeed) == 24, "SNPC_PROP_PUBLIC.nMoveSpeed offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nCampID) == 28, "SNPC_PROP_PUBLIC.nCampID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nMonsterID) == 32, "SNPC_PROP_PUBLIC.nMonsterID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nFastID) == 36, "SNPC_PROP_PUBLIC.nFastID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, szName) == 40, "SNPC_PROP_PUBLIC.szName offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, szPrefix) == 72, "SNPC_PROP_PUBLIC.szPrefix offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, szPostfix) == 104, "SNPC_PROP_PUBLIC.szPostfix offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nCanGather) == 136, "SNPC_PROP_PUBLIC.nCanGather offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nPrizeActorID) == 140, "SNPC_PROP_PUBLIC.nPrizeActorID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, bCantalk) == 144, "SNPC_PROP_PUBLIC.bCantalk offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nNeutral) == 148, "SNPC_PROP_PUBLIC.nNeutral offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC, nCurDieProfitID) == 152, "SNPC_PROP_PUBLIC.nCurDieProfitID offset");
const _: () = assert!(core::mem::size_of::<SNPC_PROP_PRIVATE>() == 292, "SNPC_PROP_PRIVATE size");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nHide) == 156, "SNPC_PROP_PRIVATE.nHide offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nCR_Hide) == 160, "SNPC_PROP_PRIVATE.nCR_Hide offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nCommA_B) == 164, "SNPC_PROP_PRIVATE.nCommA_B offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nBase_Level) == 168, "SNPC_PROP_PRIVATE.nBase_Level offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nHPMaxCur) == 172, "SNPC_PROP_PRIVATE.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nMPMaxCur) == 176, "SNPC_PROP_PRIVATE.nMPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nSex) == 180, "SNPC_PROP_PRIVATE.nSex offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, ltype) == 184, "SNPC_PROP_PRIVATE.ltype offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nAIInfoID) == 188, "SNPC_PROP_PRIVATE.nAIInfoID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nBeAttackRadius) == 192, "SNPC_PROP_PRIVATE.nBeAttackRadius offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nInPKMap) == 196, "SNPC_PROP_PRIVATE.nInPKMap offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nPK_Team) == 200, "SNPC_PROP_PRIVATE.nPK_Team offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nClose_A) == 204, "SNPC_PROP_PRIVATE.nClose_A offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nPowder_A) == 208, "SNPC_PROP_PRIVATE.nPowder_A offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nMagic_A) == 212, "SNPC_PROP_PRIVATE.nMagic_A offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nBuilder_A) == 216, "SNPC_PROP_PRIVATE.nBuilder_A offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nCommA_Time) == 220, "SNPC_PROP_PRIVATE.nCommA_Time offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nClose_D) == 224, "SNPC_PROP_PRIVATE.nClose_D offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nPowder_D) == 228, "SNPC_PROP_PRIVATE.nPowder_D offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nMagic_D) == 232, "SNPC_PROP_PRIVATE.nMagic_D offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nBuilder_D) == 236, "SNPC_PROP_PRIVATE.nBuilder_D offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nAll_D) == 240, "SNPC_PROP_PRIVATE.nAll_D offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nClose_Dead) == 244, "SNPC_PROP_PRIVATE.nClose_Dead offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nPowder_Dead) == 248, "SNPC_PROP_PRIVATE.nPowder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nMagic_Dead) == 252, "SNPC_PROP_PRIVATE.nMagic_Dead offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nBuilder_Dead) == 256, "SNPC_PROP_PRIVATE.nBuilder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nClose_Dead_L) == 260, "SNPC_PROP_PRIVATE.nClose_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nPowder_Dead_L) == 264, "SNPC_PROP_PRIVATE.nPowder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nMagic_Dead_L) == 268, "SNPC_PROP_PRIVATE.nMagic_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nBuilder_Dead_L) == 272, "SNPC_PROP_PRIVATE.nBuilder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nDead_Def) == 276, "SNPC_PROP_PRIVATE.nDead_Def offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nDead_Hurt) == 280, "SNPC_PROP_PRIVATE.nDead_Hurt offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nHit) == 284, "SNPC_PROP_PRIVATE.nHit offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, nMiss) == 288, "SNPC_PROP_PRIVATE.nMiss offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PRIVATE, base_) == 0, "SNPC_PROP_PRIVATE base");
const _: () = assert!(core::mem::size_of::<SNPC_PROP_ALL>() == 480, "SNPC_PROP_ALL size");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHP_Add) == 292, "SNPC_PROP_ALL.nHP_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMP_Add) == 296, "SNPC_PROP_ALL.nMP_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nClose_A_Add) == 300, "SNPC_PROP_ALL.nClose_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nPowder_A_Add) == 304, "SNPC_PROP_ALL.nPowder_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMagic_A_Add) == 308, "SNPC_PROP_ALL.nMagic_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBuilder_A_Add) == 312, "SNPC_PROP_ALL.nBuilder_A_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nCommA_Add) == 316, "SNPC_PROP_ALL.nCommA_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nClose_D_Add) == 320, "SNPC_PROP_ALL.nClose_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nPowder_D_Add) == 324, "SNPC_PROP_ALL.nPowder_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMagic_D_Add) == 328, "SNPC_PROP_ALL.nMagic_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBuilder_D_Add) == 332, "SNPC_PROP_ALL.nBuilder_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nAll_D_Add) == 336, "SNPC_PROP_ALL.nAll_D_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nClose_Dead_Add) == 340, "SNPC_PROP_ALL.nClose_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nPowder_Dead_Add) == 344, "SNPC_PROP_ALL.nPowder_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMagic_Dead_Add) == 348, "SNPC_PROP_ALL.nMagic_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBuilder_Dead_Add) == 352, "SNPC_PROP_ALL.nBuilder_Dead_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nClose_Dead_L_Add) == 356, "SNPC_PROP_ALL.nClose_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nPowder_Dead_L_Add) == 360, "SNPC_PROP_ALL.nPowder_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMagic_Dead_L_Add) == 364, "SNPC_PROP_ALL.nMagic_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBuilder_Dead_L_Add) == 368, "SNPC_PROP_ALL.nBuilder_Dead_L_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nDead_Def_Add) == 372, "SNPC_PROP_ALL.nDead_Def_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nDead_Hurt_Add) == 376, "SNPC_PROP_ALL.nDead_Hurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHit_Add) == 380, "SNPC_PROP_ALL.nHit_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMiss_Add) == 384, "SNPC_PROP_ALL.nMiss_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMoveSpeed_Add) == 388, "SNPC_PROP_ALL.nMoveSpeed_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHurt_Add) == 392, "SNPC_PROP_ALL.nHurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHurt_Reduce) == 396, "SNPC_PROP_ALL.nHurt_Reduce offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nAG_Add) == 400, "SNPC_PROP_ALL.nAG_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nAG_Hurt_Add) == 404, "SNPC_PROP_ALL.nAG_Hurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBlock_Add) == 408, "SNPC_PROP_ALL.nBlock_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBlock_P_Add) == 412, "SNPC_PROP_ALL.nBlock_P_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHP_Per_Add) == 416, "SNPC_PROP_ALL.nHP_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMP_Per_Add) == 420, "SNPC_PROP_ALL.nMP_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nClose_A_Per_Add) == 424, "SNPC_PROP_ALL.nClose_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nPowder_A_Per_Add) == 428, "SNPC_PROP_ALL.nPowder_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMagic_A_Per_Add) == 432, "SNPC_PROP_ALL.nMagic_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBuilder_A_Per_Add) == 436, "SNPC_PROP_ALL.nBuilder_A_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nCommA_Per_Add) == 440, "SNPC_PROP_ALL.nCommA_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nClose_D_Per_Add) == 444, "SNPC_PROP_ALL.nClose_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nPowder_D_Per_Add) == 448, "SNPC_PROP_ALL.nPowder_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMagic_D_Per_Add) == 452, "SNPC_PROP_ALL.nMagic_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nBuilder_D_Per_Add) == 456, "SNPC_PROP_ALL.nBuilder_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nAll_D_Per_Add) == 460, "SNPC_PROP_ALL.nAll_D_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHit_Per_Add) == 464, "SNPC_PROP_ALL.nHit_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMiss_Per_Add) == 468, "SNPC_PROP_ALL.nMiss_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nMoveSpeed_Per_Add) == 472, "SNPC_PROP_ALL.nMoveSpeed_Per_Add offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, nHide_Force) == 476, "SNPC_PROP_ALL.nHide_Force offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_ALL, base_) == 0, "SNPC_PROP_ALL base");
const _: () = assert!(core::mem::size_of::<SACTOR_PROP_NAME_EFFECT>() == 57, "SACTOR_PROP_NAME_EFFECT size");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_NAME_EFFECT, aTimeLast) == 0, "SACTOR_PROP_NAME_EFFECT.aTimeLast offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_NAME_EFFECT, szPrefixName) == 12, "SACTOR_PROP_NAME_EFFECT.szPrefixName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_NAME_EFFECT, aclrPrefixName) == 30, "SACTOR_PROP_NAME_EFFECT.aclrPrefixName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_NAME_EFFECT, aclrName) == 33, "SACTOR_PROP_NAME_EFFECT.aclrName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_NAME_EFFECT, szPostfixName) == 36, "SACTOR_PROP_NAME_EFFECT.szPostfixName offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_NAME_EFFECT, aclrPostfixName) == 54, "SACTOR_PROP_NAME_EFFECT.aclrPostfixName offset");
const _: () = assert!(core::mem::size_of::<SNPC_PROP_PUBLIC_Client>() == 41, "SNPC_PROP_PUBLIC_Client size");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, ptLoc) == 0, "SNPC_PROP_PUBLIC_Client.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nDir) == 4, "SNPC_PROP_PUBLIC_Client.nDir offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nCurActState) == 5, "SNPC_PROP_PUBLIC_Client.nCurActState offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nHPCur) == 6, "SNPC_PROP_PUBLIC_Client.nHPCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nHPMaxCur) == 10, "SNPC_PROP_PUBLIC_Client.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nPKTeamID) == 14, "SNPC_PROP_PUBLIC_Client.nPKTeamID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nPrizeActorID) == 18, "SNPC_PROP_PUBLIC_Client.nPrizeActorID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nMPCur) == 22, "SNPC_PROP_PUBLIC_Client.nMPCur offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nMoveSpeed) == 24, "SNPC_PROP_PUBLIC_Client.nMoveSpeed offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nCampID) == 26, "SNPC_PROP_PUBLIC_Client.nCampID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nMonsterID) == 27, "SNPC_PROP_PUBLIC_Client.nMonsterID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nFastID) == 31, "SNPC_PROP_PUBLIC_Client.nFastID offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nNPCLevel) == 35, "SNPC_PROP_PUBLIC_Client.nNPCLevel offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, chFlag) == 36, "SNPC_PROP_PUBLIC_Client.chFlag offset");
const _: () = assert!(core::mem::offset_of!(SNPC_PROP_PUBLIC_Client, nCurDieProfitID) == 37, "SNPC_PROP_PUBLIC_Client.nCurDieProfitID offset");
const _: () = assert!(core::mem::size_of::<SACTOR_PROP_PUBLIC_Client>() == 73, "SACTOR_PROP_PUBLIC_Client size");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, ptLoc) == 0, "SACTOR_PROP_PUBLIC_Client.ptLoc offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nDir) == 4, "SACTOR_PROP_PUBLIC_Client.nDir offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nCurActState) == 5, "SACTOR_PROP_PUBLIC_Client.nCurActState offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nHPCur) == 6, "SACTOR_PROP_PUBLIC_Client.nHPCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nHPMaxCur) == 8, "SACTOR_PROP_PUBLIC_Client.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nMPCur) == 10, "SACTOR_PROP_PUBLIC_Client.nMPCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nMPMaxCur) == 12, "SACTOR_PROP_PUBLIC_Client.nMPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nPKTeamID) == 14, "SACTOR_PROP_PUBLIC_Client.nPKTeamID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nWalkStyle) == 18, "SACTOR_PROP_PUBLIC_Client.nWalkStyle offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nMoveSpeed) == 19, "SACTOR_PROP_PUBLIC_Client.nMoveSpeed offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nSex) == 21, "SACTOR_PROP_PUBLIC_Client.nSex offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nCampID) == 22, "SACTOR_PROP_PUBLIC_Client.nCampID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nExploitLevel) == 23, "SACTOR_PROP_PUBLIC_Client.nExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nHeadResID) == 24, "SACTOR_PROP_PUBLIC_Client.nHeadResID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nHairStyle) == 25, "SACTOR_PROP_PUBLIC_Client.nHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nClanID) == 26, "SACTOR_PROP_PUBLIC_Client.nClanID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nBigClanID) == 30, "SACTOR_PROP_PUBLIC_Client.nBigClanID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nBattleCampID) == 34, "SACTOR_PROP_PUBLIC_Client.nBattleCampID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nPKState) == 35, "SACTOR_PROP_PUBLIC_Client.nPKState offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, PKCrimeValue) == 36, "SACTOR_PROP_PUBLIC_Client.PKCrimeValue offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, chFlag) == 40, "SACTOR_PROP_PUBLIC_Client.chFlag offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nActorDBID) == 41, "SACTOR_PROP_PUBLIC_Client.nActorDBID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, byEHeroID) == 45, "SACTOR_PROP_PUBLIC_Client.byEHeroID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, HairBuff) == 47, "SACTOR_PROP_PUBLIC_Client.HairBuff offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nVehicalViewID) == 50, "SACTOR_PROP_PUBLIC_Client.nVehicalViewID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nBrotherHoodID) == 54, "SACTOR_PROP_PUBLIC_Client.nBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nBrotherHoodRights) == 58, "SACTOR_PROP_PUBLIC_Client.nBrotherHoodRights offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nPKMode) == 62, "SACTOR_PROP_PUBLIC_Client.nPKMode offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nBattleTeamID) == 63, "SACTOR_PROP_PUBLIC_Client.nBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nShowCap) == 67, "SACTOR_PROP_PUBLIC_Client.nShowCap offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nNameLen) == 68, "SACTOR_PROP_PUBLIC_Client.nNameLen offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nClanNameLen) == 69, "SACTOR_PROP_PUBLIC_Client.nClanNameLen offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nNameEffcetLen) == 70, "SACTOR_PROP_PUBLIC_Client.nNameEffcetLen offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nBrotherHoodNameLen) == 71, "SACTOR_PROP_PUBLIC_Client.nBrotherHoodNameLen offset");
const _: () = assert!(core::mem::offset_of!(SACTOR_PROP_PUBLIC_Client, nSleepInfoLen) == 72, "SACTOR_PROP_PUBLIC_Client.nSleepInfoLen offset");
const _: () = assert!(core::mem::size_of::<SACTORPROP_SNYC_PUB>() == 14, "SACTORPROP_SNYC_PUB size");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC_PUB, nHPMaxCur) == 0, "SACTORPROP_SNYC_PUB.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC_PUB, nMPMaxCur) == 4, "SACTORPROP_SNYC_PUB.nMPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC_PUB, nWalkStyle) == 8, "SACTORPROP_SNYC_PUB.nWalkStyle offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC_PUB, nMoveSpeed) == 10, "SACTORPROP_SNYC_PUB.nMoveSpeed offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC_PUB, nMoveSpeedNew) == 12, "SACTORPROP_SNYC_PUB.nMoveSpeedNew offset");
const _: () = assert!(core::mem::size_of::<SACTORPROP_SNYC>() == 72, "SACTORPROP_SNYC size");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nClose_A) == 14, "SACTORPROP_SNYC.nClose_A offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nPowder_A) == 16, "SACTORPROP_SNYC.nPowder_A offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nMagic_A) == 18, "SACTORPROP_SNYC.nMagic_A offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nBuilder_A) == 20, "SACTORPROP_SNYC.nBuilder_A offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nCommA_Time) == 22, "SACTORPROP_SNYC.nCommA_Time offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nClose_D) == 24, "SACTORPROP_SNYC.nClose_D offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nPowder_D) == 26, "SACTORPROP_SNYC.nPowder_D offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nMagic_D) == 28, "SACTORPROP_SNYC.nMagic_D offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nBuilder_D) == 30, "SACTORPROP_SNYC.nBuilder_D offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nAll_D) == 32, "SACTORPROP_SNYC.nAll_D offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nClose_Dead) == 34, "SACTORPROP_SNYC.nClose_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nPowder_Dead) == 36, "SACTORPROP_SNYC.nPowder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nMagic_Dead) == 38, "SACTORPROP_SNYC.nMagic_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nBuilder_Dead) == 40, "SACTORPROP_SNYC.nBuilder_Dead offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nClose_Dead_L) == 42, "SACTORPROP_SNYC.nClose_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nPowder_Dead_L) == 44, "SACTORPROP_SNYC.nPowder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nMagic_Dead_L) == 46, "SACTORPROP_SNYC.nMagic_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nBuilder_Dead_L) == 48, "SACTORPROP_SNYC.nBuilder_Dead_L offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nDead_Def) == 50, "SACTORPROP_SNYC.nDead_Def offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nDead_Hurt) == 52, "SACTORPROP_SNYC.nDead_Hurt offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nHit) == 54, "SACTORPROP_SNYC.nHit offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nMiss) == 56, "SACTORPROP_SNYC.nMiss offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nHungerMax) == 58, "SACTORPROP_SNYC.nHungerMax offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nHurt_Add) == 60, "SACTORPROP_SNYC.nHurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nHurt_Reduce) == 62, "SACTORPROP_SNYC.nHurt_Reduce offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nAG_Add) == 64, "SACTORPROP_SNYC.nAG_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nAG_Hurt_Add) == 66, "SACTORPROP_SNYC.nAG_Hurt_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nBlock_Add) == 68, "SACTORPROP_SNYC.nBlock_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, nBlock_P_Add) == 70, "SACTORPROP_SNYC.nBlock_P_Add offset");
const _: () = assert!(core::mem::offset_of!(SACTORPROP_SNYC, base_) == 0, "SACTORPROP_SNYC base");
const _: () = assert!(core::mem::size_of::<SNPCPROP_SNYC_PUB>() == 16, "SNPCPROP_SNYC_PUB size");
const _: () = assert!(core::mem::offset_of!(SNPCPROP_SNYC_PUB, nHPMaxCur) == 0, "SNPCPROP_SNYC_PUB.nHPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SNPCPROP_SNYC_PUB, nMPMaxCur) == 4, "SNPCPROP_SNYC_PUB.nMPMaxCur offset");
const _: () = assert!(core::mem::offset_of!(SNPCPROP_SNYC_PUB, nWalkStyle) == 8, "SNPCPROP_SNYC_PUB.nWalkStyle offset");
const _: () = assert!(core::mem::offset_of!(SNPCPROP_SNYC_PUB, nMoveSpeed) == 12, "SNPCPROP_SNYC_PUB.nMoveSpeed offset");
