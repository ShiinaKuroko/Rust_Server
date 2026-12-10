//! 由 tools/rustgen/gen_contracts.py 从 Common/DBStruct.h 生成，请勿手改。
//! 383 个结构体 / 1576 个字段，全部 #[repr(C, packed)] 复刻 VC6 的 #pragma pack(1)。
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

/// SCenterDBLogin_Set  (Common/DBStruct.h:273)  size=159
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBLogin_Set {
    pub lQQFlag: u8,
    pub szUserName: [u8; 33],
    pub szPassword: [u8; 41],
    pub szAreaWorld: [u8; 32],
    pub szGameWorld: [u8; 16],
    pub szIP: [u8; 16],
    pub szSerialNO: [u8; 20],
}

impl Default for SCenterDBLogin_Set {
    fn default() -> Self {
        Self {
            lQQFlag: 0,
            szUserName: [0u8; 33],
            szPassword: [0u8; 41],
            szAreaWorld: [0u8; 32],
            szGameWorld: [0u8; 16],
            szIP: [0u8; 16],
            szSerialNO: [0u8; 20],
        }
    }
}

/// SCenterDBLogin_Get  (Common/DBStruct.h:290)  size=503
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBLogin_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lToTXZ: u8,
    pub lUserID: i32,
    pub UserName: [u8; 33],
    pub QQ: [u8; 32],
    pub szPermitPwd: [u8; 41],
    pub szSureCode: [u8; 41],
    pub szIP: [u8; 16],
    pub RegTime: [u8; 20],
    pub IsSafeFlag: u8,
    pub MediaID: i32,
    pub MediaAdID: i32,
    pub UserStatus: i32,
    pub lUserMatrix: u8,
    pub lIsStealFind: u8,
    pub StealFindTime: [u8; 20],
    pub ActTXZTime: [u8; 20],
    pub ReserveBuff: [u8; 128],
}

impl Default for SCenterDBLogin_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lToTXZ: 0,
            lUserID: 0,
            UserName: [0u8; 33],
            QQ: [0u8; 32],
            szPermitPwd: [0u8; 41],
            szSureCode: [0u8; 41],
            szIP: [0u8; 16],
            RegTime: [0u8; 20],
            IsSafeFlag: 0,
            MediaID: 0,
            MediaAdID: 0,
            UserStatus: 0,
            lUserMatrix: 0,
            lIsStealFind: 0,
            StealFindTime: [0u8; 20],
            ActTXZTime: [0u8; 20],
            ReserveBuff: [0u8; 128],
        }
    }
}

/// SCenterUserAreaAdd_Set  (Common/DBStruct.h:326)  size=212
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterUserAreaAdd_Set {
    pub lUserID: i32,
    pub UserName: [u8; 33],
    pub QQ: [u8; 32],
    pub szPermitPwd: [u8; 41],
    pub szSureCode: [u8; 41],
    pub szIP: [u8; 16],
    pub RegTime: [u8; 20],
    pub IsSafeFlag: u8,
    pub Birthday: [u8; 11],
    pub Sex: u8,
    pub MediaID: i32,
    pub MediaAdID: i32,
    pub UserStatus: i32,
}

impl Default for SCenterUserAreaAdd_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            UserName: [0u8; 33],
            QQ: [0u8; 32],
            szPermitPwd: [0u8; 41],
            szSureCode: [0u8; 41],
            szIP: [0u8; 16],
            RegTime: [0u8; 20],
            IsSafeFlag: 0,
            Birthday: [0u8; 11],
            Sex: 0,
            MediaID: 0,
            MediaAdID: 0,
            UserStatus: 0,
        }
    }
}

/// SCenterUserAreaAdd_Get  (Common/DBStruct.h:349)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterUserAreaAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lUserID: i32,
}

impl Default for SCenterUserAreaAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lUserID: 0,
        }
    }
}

/// SCenterDBSuperCard_Set  (Common/DBStruct.h:368)  size=139
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBSuperCard_Set {
    pub lUserID: i32,
    pub lPos_1: i32,
    pub szValue_1: [u8; 41],
    pub lPos_2: i32,
    pub szValue_2: [u8; 41],
    pub lPos_3: i32,
    pub szValue_3: [u8; 41],
}

impl Default for SCenterDBSuperCard_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lPos_1: 0,
            szValue_1: [0u8; 41],
            lPos_2: 0,
            szValue_2: [0u8; 41],
            lPos_3: 0,
            szValue_3: [0u8; 41],
        }
    }
}

/// SCenterDBSuperCard_Get  (Common/DBStruct.h:388)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBSuperCard_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SCenterDBSuperCard_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SCenterDBGetSecPsw_Set  (Common/DBStruct.h:405)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBGetSecPsw_Set {
    pub lUserID: i32,
}

impl Default for SCenterDBGetSecPsw_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
        }
    }
}

/// SCenterDBGetSecPsw_Get  (Common/DBStruct.h:416)  size=173
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBGetSecPsw_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub szSecPsw: [u8; 41],
}

impl Default for SCenterDBGetSecPsw_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            szSecPsw: [0u8; 41],
        }
    }
}

/// SCenterDBCreateActor_Set  (Common/DBStruct.h:435)  size=163
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBCreateActor_Set {
    pub lUserID: i32,
    pub szName: [u8; 18],
    pub lSex: u8,
    pub lCampID: u8,
    pub lFaceID: u8,
    pub lHairStyle: u8,
    pub lServerID: u8,
    pub AppearRes: [u8; 88],
    pub OtherBuff: [u8; 16],
    pub szIP: [u8; 16],
    pub szGameWorld: [u8; 16],
}

impl Default for SCenterDBCreateActor_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            szName: [0u8; 18],
            lSex: 0,
            lCampID: 0,
            lFaceID: 0,
            lHairStyle: 0,
            lServerID: 0,
            AppearRes: [0u8; 88],
            OtherBuff: [0u8; 16],
            szIP: [0u8; 16],
            szGameWorld: [0u8; 16],
        }
    }
}

/// SCenterDBCreateActor_Get  (Common/DBStruct.h:456)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCenterDBCreateActor_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lActorID: i32,
}

impl Default for SCenterDBCreateActor_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lActorID: 0,
        }
    }
}

/// SAreaDBLogin_Set  (Common/DBStruct.h:474)  size=319
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAreaDBLogin_Set {
    pub lQQFlag: u8,
    pub szUserName: [u8; 33],
    pub szPassword: [u8; 41],
    pub szAreaWorld: [u8; 32],
    pub szGameWorld: [u8; 16],
    pub szIP: [u8; 16],
    pub szSerialNO: [u8; 20],
    pub szBuffHardDisk: [u8; 64],
    pub szBuffBios: [u8; 64],
    pub szBuffCpu: [u8; 32],
}

impl Default for SAreaDBLogin_Set {
    fn default() -> Self {
        Self {
            lQQFlag: 0,
            szUserName: [0u8; 33],
            szPassword: [0u8; 41],
            szAreaWorld: [0u8; 32],
            szGameWorld: [0u8; 16],
            szIP: [0u8; 16],
            szSerialNO: [0u8; 20],
            szBuffHardDisk: [0u8; 64],
            szBuffBios: [0u8; 64],
            szBuffCpu: [0u8; 32],
        }
    }
}

/// SAreaDBLogin_Get  (Common/DBStruct.h:495)  size=565
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAreaDBLogin_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lToCenterDB: u8,
    pub lUserID: i32,
    pub lUserType: i32,
    pub szSecPsw: [u8; 41],
    pub lPPFlag: i32,
    pub lSuperKard: i32,
    pub lPromptFlag: i32,
    pub lPromptMsg: [u8; 256],
    pub lConfigVIP: i32,
    pub lMediaID: i32,
    pub QQ: [u8; 32],
    pub szUserName: [u8; 32],
    pub szActorPsw: [u8; 41],
    pub byNewUser: u8,
    pub byHasPID: u8,
}

impl Default for SAreaDBLogin_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lToCenterDB: 0,
            lUserID: 0,
            lUserType: 0,
            szSecPsw: [0u8; 41],
            lPPFlag: 0,
            lSuperKard: 0,
            lPromptFlag: 0,
            lPromptMsg: [0u8; 256],
            lConfigVIP: 0,
            lMediaID: 0,
            QQ: [0u8; 32],
            szUserName: [0u8; 32],
            szActorPsw: [0u8; 41],
            byNewUser: 0,
            byHasPID: 0,
        }
    }
}

/// SAreaUserAdd_Set  (Common/DBStruct.h:532)  size=370
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAreaUserAdd_Set {
    pub lUserID: i32,
    pub UserName: [u8; 33],
    pub QQ: [u8; 32],
    pub szPermitPwd: [u8; 41],
    pub szSureCode: [u8; 41],
    pub szIP: [u8; 16],
    pub RegTime: [u8; 20],
    pub IsSafeFlag: u8,
    pub MediaID: i32,
    pub MediaAdID: i32,
    pub UserStatus: i32,
    pub lUserMatrix: u8,
    pub lIsStealFind: u8,
    pub StealFindTime: [u8; 20],
    pub ActTXZTime: [u8; 20],
    pub ReserveBuff: [u8; 128],
}

impl Default for SAreaUserAdd_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            UserName: [0u8; 33],
            QQ: [0u8; 32],
            szPermitPwd: [0u8; 41],
            szSureCode: [0u8; 41],
            szIP: [0u8; 16],
            RegTime: [0u8; 20],
            IsSafeFlag: 0,
            MediaID: 0,
            MediaAdID: 0,
            UserStatus: 0,
            lUserMatrix: 0,
            lIsStealFind: 0,
            StealFindTime: [0u8; 20],
            ActTXZTime: [0u8; 20],
            ReserveBuff: [0u8; 128],
        }
    }
}

/// SAreaUserAdd_Get  (Common/DBStruct.h:560)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAreaUserAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lUserID: i32,
}

impl Default for SAreaUserAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lUserID: 0,
        }
    }
}

/// SActorGet_Set  (Common/DBStruct.h:578)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorGet_Set {
    pub lUserID: i32,
}

impl Default for SActorGet_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
        }
    }
}

/// SActorGet_Get  (Common/DBStruct.h:589)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorGet_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lActorNum: i32,
}

impl Default for SActorGet_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lActorNum: 0,
        }
    }
}

/// SActorGet_GetSet  (Common/DBStruct.h:603)  size=139
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorGet_GetSet {
    pub szName: [u8; 18],
    pub lActorID: i32,
    pub lSex: u8,
    pub lCampID: u8,
    pub lFaceID: u8,
    pub lHairStyle: u8,
    pub lExploitLevel: u8,
    pub lMapID: i16,
    pub lBackMapID: i16,
    pub AppearRes: [u8; 88],
    pub OtherBuff: [u8; 16],
    pub lFlag: i32,
}

impl Default for SActorGet_GetSet {
    fn default() -> Self {
        Self {
            szName: [0u8; 18],
            lActorID: 0,
            lSex: 0,
            lCampID: 0,
            lFaceID: 0,
            lHairStyle: 0,
            lExploitLevel: 0,
            lMapID: 0,
            lBackMapID: 0,
            AppearRes: [0u8; 88],
            OtherBuff: [0u8; 16],
            lFlag: 0,
        }
    }
}

/// SActorCreate_Set  (Common/DBStruct.h:630)  size=163
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorCreate_Set {
    pub lUserID: i32,
    pub szName: [u8; 18],
    pub lSex: u8,
    pub lCampID: u8,
    pub lFaceID: u8,
    pub lHairStyle: u8,
    pub lServerID: u8,
    pub AppearRes: [u8; 88],
    pub OtherBuff: [u8; 16],
    pub szIP: [u8; 16],
    pub szGameWorld: [u8; 16],
}

impl Default for SActorCreate_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            szName: [0u8; 18],
            lSex: 0,
            lCampID: 0,
            lFaceID: 0,
            lHairStyle: 0,
            lServerID: 0,
            AppearRes: [0u8; 88],
            OtherBuff: [0u8; 16],
            szIP: [0u8; 16],
            szGameWorld: [0u8; 16],
        }
    }
}

/// SActorDelete_Set  (Common/DBStruct.h:663)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorDelete_Set {
    pub lUserID: i32,
    pub lActorID: i32,
}

impl Default for SActorDelete_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
        }
    }
}

/// S_TW_CheckAccount_Set  (Common/DBStruct.h:686)  size=62
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_TW_CheckAccount_Set {
    pub strAccountName: [u8; 17],
    pub strPassword: [u8; 29],
    pub strIP: [u8; 16],
}

impl Default for S_TW_CheckAccount_Set {
    fn default() -> Self {
        Self {
            strAccountName: [0u8; 17],
            strPassword: [0u8; 29],
            strIP: [0u8; 16],
        }
    }
}

/// S_TW_CheckAccount_Get  (Common/DBStruct.h:698)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_TW_CheckAccount_Get {
    pub lReturn: i32,
    pub lAccountID: i32,
    pub lUserTypeID: i32,
}

impl Default for S_TW_CheckAccount_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            lAccountID: 0,
            lUserTypeID: 0,
        }
    }
}

/// S_JP_CheckAccount_Set  (Common/DBStruct.h:716)  size=290
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_JP_CheckAccount_Set {
    pub strAccountName: [u8; 257],
    pub strPassword: [u8; 17],
    pub strIP: [u8; 16],
}

impl Default for S_JP_CheckAccount_Set {
    fn default() -> Self {
        Self {
            strAccountName: [0u8; 257],
            strPassword: [0u8; 17],
            strIP: [0u8; 16],
        }
    }
}

/// S_JP_CheckAccount_Get  (Common/DBStruct.h:728)  size=16
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct S_JP_CheckAccount_Get {
    pub lReturn: i32,
    pub lAccountID: i32,
    pub lUserTypeID: i32,
    pub lIsUseMatrix: i32,
}

impl Default for S_JP_CheckAccount_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            lAccountID: 0,
            lUserTypeID: 0,
            lIsUseMatrix: 0,
        }
    }
}

/// SActorLogin_Set  (Common/DBStruct.h:743)  size=49
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorLogin_Set {
    pub lIdenID: i32,
    pub lUserID: i32,
    pub lActorID: i32,
    pub lQQFlag: u8,
    pub szIP: [u8; 16],
    pub szSerialNO: [u8; 20],
}

impl Default for SActorLogin_Set {
    fn default() -> Self {
        Self {
            lIdenID: 0,
            lUserID: 0,
            lActorID: 0,
            lQQFlag: 0,
            szIP: [0u8; 16],
            szSerialNO: [0u8; 20],
        }
    }
}

/// SActorLogin_Get  (Common/DBStruct.h:761)  size=2661
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorLogin_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub szName: [u8; 18],
    pub lSex: u8,
    pub lCampID: u8,
    pub lFaceID: u8,
    pub lHairStyle: u8,
    pub lClanID: i32,
    pub lCurMapID: i16,
    pub lCurMapLocX: i16,
    pub lCurMapLocY: i16,
    pub lBackMapID: i16,
    pub lBackMapLocX: i16,
    pub lBackMapLocY: i16,
    pub lHoldMoney: i32,
    pub lWareMoney: i32,
    pub lHomeMoney: i32,
    pub lCurHP: u16,
    pub lCurPW: u16,
    pub lCurJE: i16,
    pub lExploitLevel: u8,
    pub lExploitAll: i32,
    pub BattSkillBuffer: [u8; 308],
    pub LiveSkillBuffer: [u8; 410],
    pub StatusBuffer: [u8; 148],
    pub ColdTimeBuffer: [u8; 84],
    pub ShortCutBuffer: [u8; 138],
    pub BagsBuffer: [u8; 14],
    pub ConSkillBuffer: [u8; 120],
    pub CheckBuffer: [u8; 8],
    pub PetBuffer: [u8; 250],
    pub BagGoodsBuffer: [u8; 388],
    pub VehicalBuffer: [u8; 210],
    pub KeyPropBuffer: [u8; 60],
    pub lConfig: i32,
    pub lGMPurview: i32,
    pub lLastTime: i32,
    pub lNewMail: u8,
    pub AppearRes: [u8; 88],
    pub OtherBuff: [u8; 16],
    pub lPoint: i32,
    pub lLandNum: u8,
    pub lLevelTime: i32,
    pub lBattlePower: i32,
    pub ReserveBuff: [u8; 128],
    pub lShoppingMoney: i32,
    pub lCreateTime: i32,
    pub lPayFlag: i32,
    pub RankBuff: [u8; 60],
}

impl Default for SActorLogin_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            szName: [0u8; 18],
            lSex: 0,
            lCampID: 0,
            lFaceID: 0,
            lHairStyle: 0,
            lClanID: 0,
            lCurMapID: 0,
            lCurMapLocX: 0,
            lCurMapLocY: 0,
            lBackMapID: 0,
            lBackMapLocX: 0,
            lBackMapLocY: 0,
            lHoldMoney: 0,
            lWareMoney: 0,
            lHomeMoney: 0,
            lCurHP: 0,
            lCurPW: 0,
            lCurJE: 0,
            lExploitLevel: 0,
            lExploitAll: 0,
            BattSkillBuffer: [0u8; 308],
            LiveSkillBuffer: [0u8; 410],
            StatusBuffer: [0u8; 148],
            ColdTimeBuffer: [0u8; 84],
            ShortCutBuffer: [0u8; 138],
            BagsBuffer: [0u8; 14],
            ConSkillBuffer: [0u8; 120],
            CheckBuffer: [0u8; 8],
            PetBuffer: [0u8; 250],
            BagGoodsBuffer: [0u8; 388],
            VehicalBuffer: [0u8; 210],
            KeyPropBuffer: [0u8; 60],
            lConfig: 0,
            lGMPurview: 0,
            lLastTime: 0,
            lNewMail: 0,
            AppearRes: [0u8; 88],
            OtherBuff: [0u8; 16],
            lPoint: 0,
            lLandNum: 0,
            lLevelTime: 0,
            lBattlePower: 0,
            ReserveBuff: [0u8; 128],
            lShoppingMoney: 0,
            lCreateTime: 0,
            lPayFlag: 0,
            RankBuff: [0u8; 60],
        }
    }
}

/// SActorUpdate_Set  (Common/DBStruct.h:838)  size=2537
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorUpdate_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub szName: [u8; 18],
    pub lSex: u8,
    pub lCampID: u8,
    pub lFaceID: u8,
    pub lHairStyle: u8,
    pub lClanID: i32,
    pub lCurMapID: i16,
    pub lCurMapLocX: i16,
    pub lCurMapLocY: i16,
    pub lBackMapID: i16,
    pub lBackMapLocX: i16,
    pub lBackMapLocY: i16,
    pub lHoldMoney: i32,
    pub lWareMoney: i32,
    pub lHomeMoney: i32,
    pub lCurHP: u16,
    pub lCurPW: u16,
    pub lCurJE: i16,
    pub lExploitLevel: u8,
    pub lExploitAll: i32,
    pub BattSkillBuffer: [u8; 308],
    pub LiveSkillBuffer: [u8; 410],
    pub StatusBuffer: [u8; 148],
    pub ColdTimeBuffer: [u8; 84],
    pub ShortCutBuffer: [u8; 138],
    pub BagsBuffer: [u8; 14],
    pub ConSkillBuffer: [u8; 120],
    pub CheckBuffer: [u8; 8],
    pub PetBuffer: [u8; 250],
    pub BagGoodsBuffer: [u8; 388],
    pub VehicalBuffer: [u8; 210],
    pub KeyPropBuffer: [u8; 60],
    pub lConfig: i32,
    pub lGMPurview: i32,
    pub lLastTime: i32,
    pub lNewMail: u8,
    pub AppearRes: [u8; 88],
    pub OtherBuff: [u8; 16],
    pub lPoint: i32,
    pub lLandNum: u8,
    pub lLevelTime: i32,
    pub lBattlePower: i32,
    pub ReserveBuff: [u8; 128],
    pub lShoppingMoney: i32,
    pub lCreateTime: i32,
    pub lPayFlag: i32,
    pub RankBuff: [u8; 60],
}

impl Default for SActorUpdate_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            szName: [0u8; 18],
            lSex: 0,
            lCampID: 0,
            lFaceID: 0,
            lHairStyle: 0,
            lClanID: 0,
            lCurMapID: 0,
            lCurMapLocX: 0,
            lCurMapLocY: 0,
            lBackMapID: 0,
            lBackMapLocX: 0,
            lBackMapLocY: 0,
            lHoldMoney: 0,
            lWareMoney: 0,
            lHomeMoney: 0,
            lCurHP: 0,
            lCurPW: 0,
            lCurJE: 0,
            lExploitLevel: 0,
            lExploitAll: 0,
            BattSkillBuffer: [0u8; 308],
            LiveSkillBuffer: [0u8; 410],
            StatusBuffer: [0u8; 148],
            ColdTimeBuffer: [0u8; 84],
            ShortCutBuffer: [0u8; 138],
            BagsBuffer: [0u8; 14],
            ConSkillBuffer: [0u8; 120],
            CheckBuffer: [0u8; 8],
            PetBuffer: [0u8; 250],
            BagGoodsBuffer: [0u8; 388],
            VehicalBuffer: [0u8; 210],
            KeyPropBuffer: [0u8; 60],
            lConfig: 0,
            lGMPurview: 0,
            lLastTime: 0,
            lNewMail: 0,
            AppearRes: [0u8; 88],
            OtherBuff: [0u8; 16],
            lPoint: 0,
            lLandNum: 0,
            lLevelTime: 0,
            lBattlePower: 0,
            ReserveBuff: [0u8; 128],
            lShoppingMoney: 0,
            lCreateTime: 0,
            lPayFlag: 0,
            RankBuff: [0u8; 60],
        }
    }
}

/// SActorUpdate_Get  (Common/DBStruct.h:910)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SActorUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SGoodsGet_Set  (Common/DBStruct.h:927)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGoodsGet_Set {
    pub lActorID: i32,
    pub lContainerID: u8,
}

impl Default for SGoodsGet_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lContainerID: 0,
        }
    }
}

/// SGoodsGet_Get  (Common/DBStruct.h:939)  size=133
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGoodsGet_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lGoodsNum: u8,
}

impl Default for SGoodsGet_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lGoodsNum: 0,
        }
    }
}

/// SGoodsGet_GetSet  (Common/DBStruct.h:953)  size=97
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGoodsGet_GetSet {
    pub lGoodsID: i32,
    pub lContainerID: u8,
    pub lPlace: u8,
    pub lNum: i16,
    pub lReserve: i16,
    pub lTime: i32,
    pub lTradeCount: u8,
    pub lFlag: u8,
    pub lCurEndure: i16,
    pub lCurMaxEndure: i16,
    pub lSmeltLevel: u8,
    pub EffectBuf: [u8; 26],
    pub ItemName: [u8; 16],
    pub szMaker: [u8; 18],
    pub AdditionalBuf: [u8; 16],
}

impl Default for SGoodsGet_GetSet {
    fn default() -> Self {
        Self {
            lGoodsID: 0,
            lContainerID: 0,
            lPlace: 0,
            lNum: 0,
            lReserve: 0,
            lTime: 0,
            lTradeCount: 0,
            lFlag: 0,
            lCurEndure: 0,
            lCurMaxEndure: 0,
            lSmeltLevel: 0,
            EffectBuf: [0u8; 26],
            ItemName: [0u8; 16],
            szMaker: [0u8; 18],
            AdditionalBuf: [0u8; 16],
        }
    }
}

/// SGoodsUpdate_Set  (Common/DBStruct.h:985)  size=3894
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGoodsUpdate_Set {
    pub lActorID: i32,
    pub lContainerID: u8,
    pub lGoodsNum: u8,
    pub GoodsBuf: [u8; 3888],
}

impl Default for SGoodsUpdate_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lContainerID: 0,
            lGoodsNum: 0,
            GoodsBuf: [0u8; 3888],
        }
    }
}

/// SGoodsUpdate_Get  (Common/DBStruct.h:999)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGoodsUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SGoodsUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SActorLogout_Set  (Common/DBStruct.h:1016)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorLogout_Set {
    pub lUserID: i32,
    pub lActorID: i32,
}

impl Default for SActorLogout_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
        }
    }
}

/// SActorLogout_Get  (Common/DBStruct.h:1028)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorLogout_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SActorLogout_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SInteractLoad_Set  (Common/DBStruct.h:1045)  size=6
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SInteractLoad_Set {
    pub lTypeID: u8,
    pub lServerID: u8,
    pub lOwnerID: i32,
}

impl Default for SInteractLoad_Set {
    fn default() -> Self {
        Self {
            lTypeID: 0,
            lServerID: 0,
            lOwnerID: 0,
        }
    }
}

/// SInteractLoad_Get  (Common/DBStruct.h:1058)  size=3732
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SInteractLoad_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub DataBuffer: [u8; 3600],
}

impl Default for SInteractLoad_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            DataBuffer: [0u8; 3600],
        }
    }
}

/// SInteractSave_Set  (Common/DBStruct.h:1077)  size=3606
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SInteractSave_Set {
    pub lTypeID: u8,
    pub lServerID: u8,
    pub lOwnerID: i32,
    pub DataBuffer: [u8; 3600],
}

impl Default for SInteractSave_Set {
    fn default() -> Self {
        Self {
            lTypeID: 0,
            lServerID: 0,
            lOwnerID: 0,
            DataBuffer: [0u8; 3600],
        }
    }
}

/// SInteractSave_Get  (Common/DBStruct.h:1091)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SInteractSave_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SInteractSave_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SRelationGetList_Set  (Common/DBStruct.h:1108)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetList_Set {
    pub lActorID: i32,
}

impl Default for SRelationGetList_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SRelationGetList_Get  (Common/DBStruct.h:1119)  size=240
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lSetting: i32,
    pub szInfo: [u8; 100],
    pub lNum: i32,
}

impl Default for SRelationGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lSetting: 0,
            szInfo: [0u8; 100],
            lNum: 0,
        }
    }
}

/// SRelationGetList_GetSet  (Common/DBStruct.h:1135)  size=43
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetList_GetSet {
    pub lRelationID: i32,
    pub szName: [u8; 18],
    pub lFaceID: u8,
    pub lType: u8,
    pub lFate: u8,
    pub lFavor: i16,
    pub lClanID: i32,
    pub lCamp: u8,
    pub lExpLevel: i32,
    pub lReserve1: u8,
    pub lTime: i32,
    pub lMapID: i16,
}

impl Default for SRelationGetList_GetSet {
    fn default() -> Self {
        Self {
            lRelationID: 0,
            szName: [0u8; 18],
            lFaceID: 0,
            lType: 0,
            lFate: 0,
            lFavor: 0,
            lClanID: 0,
            lCamp: 0,
            lExpLevel: 0,
            lReserve1: 0,
            lTime: 0,
            lMapID: 0,
        }
    }
}

/// SRelationGetList2_Set  (Common/DBStruct.h:1165)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetList2_Set {
    pub lActorID: i32,
}

impl Default for SRelationGetList2_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SRelationGetList2_Get  (Common/DBStruct.h:1176)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetList2_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SRelationGetList2_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SRelationGetList2_GetSet  (Common/DBStruct.h:1190)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetList2_GetSet {
    pub lRelationID: i32,
}

impl Default for SRelationGetList2_GetSet {
    fn default() -> Self {
        Self {
            lRelationID: 0,
        }
    }
}

/// SRelationAdd_Set  (Common/DBStruct.h:1206)  size=28
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationAdd_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
    pub lType: u8,
    pub lFate: u8,
    pub lFavor: i16,
    pub lClanID: i32,
    pub lCamp: u8,
    pub lExpLevel: i32,
    pub lReserve1: u8,
    pub lTime: i32,
    pub lMapID: i16,
}

impl Default for SRelationAdd_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
            lType: 0,
            lFate: 0,
            lFavor: 0,
            lClanID: 0,
            lCamp: 0,
            lExpLevel: 0,
            lReserve1: 0,
            lTime: 0,
            lMapID: 0,
        }
    }
}

/// SRelationAdd_Get  (Common/DBStruct.h:1230)  size=151
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub szName: [u8; 18],
    pub lFaceID: u8,
}

impl Default for SRelationAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            szName: [0u8; 18],
            lFaceID: 0,
        }
    }
}

/// SRelationDelete_Set  (Common/DBStruct.h:1250)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationDelete_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
}

impl Default for SRelationDelete_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
        }
    }
}

/// SRelationDelete_Get  (Common/DBStruct.h:1262)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationDelete_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SRelationDelete_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SRelationUpdate_Set  (Common/DBStruct.h:1279)  size=28
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationUpdate_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
    pub lType: u8,
    pub lFate: u8,
    pub lFavor: i16,
    pub lClanID: i32,
    pub lCamp: u8,
    pub lExpLevel: i32,
    pub lReserve1: u8,
    pub lTime: i32,
    pub lMapID: i16,
}

impl Default for SRelationUpdate_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
            lType: 0,
            lFate: 0,
            lFavor: 0,
            lClanID: 0,
            lCamp: 0,
            lExpLevel: 0,
            lReserve1: 0,
            lTime: 0,
            lMapID: 0,
        }
    }
}

/// SRelationUpdate_Get  (Common/DBStruct.h:1301)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SRelationUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SRelationFind_Set  (Common/DBStruct.h:1318)  size=22
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationFind_Set {
    pub lActorID: i32,
    pub szName: [u8; 18],
}

impl Default for SRelationFind_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            szName: [0u8; 18],
        }
    }
}

/// SRelationFind_Get  (Common/DBStruct.h:1330)  size=254
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationFind_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lActorID: i32,
    pub szName: [u8; 18],
    pub szInfo: [u8; 100],
}

impl Default for SRelationFind_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lActorID: 0,
            szName: [0u8; 18],
            szInfo: [0u8; 100],
        }
    }
}

/// SRelationFind2_Set  (Common/DBStruct.h:1351)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationFind2_Set {
    pub lActorID: i32,
}

impl Default for SRelationFind2_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SRelationFind2_Get  (Common/DBStruct.h:1362)  size=257
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationFind2_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub szName: [u8; 18],
    pub lExploitLevel: i32,
    pub lFaceID: u8,
    pub lSex: u8,
    pub lMarried: u8,
    pub szInfo: [u8; 100],
}

impl Default for SRelationFind2_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            szName: [0u8; 18],
            lExploitLevel: 0,
            lFaceID: 0,
            lSex: 0,
            lMarried: 0,
            szInfo: [0u8; 100],
        }
    }
}

/// SRelationUpdateInfo_Set  (Common/DBStruct.h:1386)  size=109
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationUpdateInfo_Set {
    pub lActorID: i32,
    pub lFaceID: u8,
    pub lSetting: i32,
    pub szInfo: [u8; 100],
}

impl Default for SRelationUpdateInfo_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lFaceID: 0,
            lSetting: 0,
            szInfo: [0u8; 100],
        }
    }
}

/// SRelationUpdateInfo_Get  (Common/DBStruct.h:1400)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationUpdateInfo_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SRelationUpdateInfo_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SRelationGetMsg_Set  (Common/DBStruct.h:1417)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetMsg_Set {
    pub lActorID: i32,
}

impl Default for SRelationGetMsg_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SRelationGetMsg_Get  (Common/DBStruct.h:1428)  size=140
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetMsg_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
    pub lLeftNum: i32,
}

impl Default for SRelationGetMsg_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
            lLeftNum: 0,
        }
    }
}

/// SRelationGetMsg_GetSet  (Common/DBStruct.h:1443)  size=204
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationGetMsg_GetSet {
    pub lRelationID: i32,
    pub szMsg: [u8; 200],
}

impl Default for SRelationGetMsg_GetSet {
    fn default() -> Self {
        Self {
            lRelationID: 0,
            szMsg: [0u8; 200],
        }
    }
}

/// SRelationAddMsg_Set  (Common/DBStruct.h:1460)  size=208
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationAddMsg_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
    pub szMsg: [u8; 200],
}

impl Default for SRelationAddMsg_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
            szMsg: [0u8; 200],
        }
    }
}

/// SRelationAddMsg_Get  (Common/DBStruct.h:1473)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationAddMsg_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SRelationAddMsg_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SLandLoad_Set  (Common/DBStruct.h:1490)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLandLoad_Set {
    pub lMap: i16,
}

impl Default for SLandLoad_Set {
    fn default() -> Self {
        Self {
            lMap: 0,
        }
    }
}

/// SLandLoad_Get  (Common/DBStruct.h:1501)  size=3933
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLandLoad_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lUsdLanNum: u8,
    pub LandBuf: [u8; 3800],
}

impl Default for SLandLoad_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lUsdLanNum: 0,
            LandBuf: [0u8; 3800],
        }
    }
}

/// SLandSave_Set  (Common/DBStruct.h:1521)  size=3803
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLandSave_Set {
    pub lMap: i16,
    pub lUsdLanNum: u8,
    pub LandBuf: [u8; 3800],
}

impl Default for SLandSave_Set {
    fn default() -> Self {
        Self {
            lMap: 0,
            lUsdLanNum: 0,
            LandBuf: [0u8; 3800],
        }
    }
}

/// SLandSave_Get  (Common/DBStruct.h:1534)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLandSave_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SLandSave_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SEmailSend_Set  (Common/DBStruct.h:1551)  size=1188
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailSend_Set {
    pub lActorID: i32,
    pub szToName: [u8; 18],
    pub szTitle: [u8; 32],
    pub szText: [u8; 600],
    pub lMoney: i32,
    pub lGoodsNum: u8,
    pub BuffData: [u8; 525],
    pub nType: i32,
}

impl Default for SEmailSend_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            szToName: [0u8; 18],
            szTitle: [0u8; 32],
            szText: [0u8; 600],
            lMoney: 0,
            lGoodsNum: 0,
            BuffData: [0u8; 525],
            nType: 0,
        }
    }
}

/// SEmailSend_Get  (Common/DBStruct.h:1569)  size=140
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailSend_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lToActorID: i32,
    pub lEmailID: i32,
}

impl Default for SEmailSend_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lToActorID: 0,
            lEmailID: 0,
        }
    }
}

/// SEmailValidate_Set  (Common/DBStruct.h:1589)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailValidate_Set {
    pub lEmailID: i32,
}

impl Default for SEmailValidate_Set {
    fn default() -> Self {
        Self {
            lEmailID: 0,
        }
    }
}

/// SEmailValidate_Get  (Common/DBStruct.h:1600)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailValidate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SEmailValidate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SEmailGetList_Set  (Common/DBStruct.h:1617)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailGetList_Set {
    pub lActorID: i32,
}

impl Default for SEmailGetList_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SEmailGetList_Get  (Common/DBStruct.h:1628)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SEmailGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SEmailGetList_GetSet  (Common/DBStruct.h:1642)  size=91
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailGetList_GetSet {
    pub lEmailID: i32,
    pub lSendActorID: i32,
    pub szSendName: [u8; 18],
    pub szTitle: [u8; 32],
    pub szTime: [u8; 20],
    pub lEmailState: u8,
    pub lGoodsID: i32,
    pub lLeftTime: i32,
    pub lMoney: i32,
}

impl Default for SEmailGetList_GetSet {
    fn default() -> Self {
        Self {
            lEmailID: 0,
            lSendActorID: 0,
            szSendName: [0u8; 18],
            szTitle: [0u8; 32],
            szTime: [0u8; 20],
            lEmailState: 0,
            lGoodsID: 0,
            lLeftTime: 0,
            lMoney: 0,
        }
    }
}

/// SEmailOpen_Set  (Common/DBStruct.h:1666)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailOpen_Set {
    pub lActorID: i32,
    pub lEmailID: i32,
    pub nType: i32,
}

impl Default for SEmailOpen_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lEmailID: 0,
            nType: 0,
        }
    }
}

/// SEmailOpen_Get  (Common/DBStruct.h:1679)  size=807
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailOpen_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub szSentName: [u8; 18],
    pub szTitle: [u8; 32],
    pub szText: [u8; 600],
    pub lMoney: i32,
    pub szTime: [u8; 20],
    pub GoodsNum: u8,
}

impl Default for SEmailOpen_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            szSentName: [0u8; 18],
            szTitle: [0u8; 32],
            szText: [0u8; 600],
            lMoney: 0,
            szTime: [0u8; 20],
            GoodsNum: 0,
        }
    }
}

/// SEmailUpdate_Set  (Common/DBStruct.h:1706)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailUpdate_Set {
    pub lActorID: i32,
    pub lEmailID: i32,
    pub bAuto: u8,
}

impl Default for SEmailUpdate_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lEmailID: 0,
            bAuto: 0,
        }
    }
}

/// SEmailUpdate_Get  (Common/DBStruct.h:1720)  size=141
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lMoney: i32,
    pub GoodsNum: u8,
    pub lSendActorID: i32,
}

impl Default for SEmailUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lMoney: 0,
            GoodsNum: 0,
            lSendActorID: 0,
        }
    }
}

/// SEmailDel_Set  (Common/DBStruct.h:1744)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailDel_Set {
    pub lActorID: i32,
    pub lEmailID: i32,
}

impl Default for SEmailDel_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lEmailID: 0,
        }
    }
}

/// SEmailDel_Get  (Common/DBStruct.h:1756)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SEmailDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SEmailGetAllMoney_Set  (Common/DBStruct.h:1773)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailGetAllMoney_Set {
    pub lActorID: i32,
}

impl Default for SEmailGetAllMoney_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SEmailGetAllMoney_Get  (Common/DBStruct.h:1784)  size=140
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SEmailGetAllMoney_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lEmailNum: i32,
    pub lMoney: i32,
}

impl Default for SEmailGetAllMoney_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lEmailNum: 0,
            lMoney: 0,
        }
    }
}

/// STradeGetList_Set  (Common/DBStruct.h:1804)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGetList_Set {
    pub lReserve: i32,
}

impl Default for STradeGetList_Set {
    fn default() -> Self {
        Self {
            lReserve: 0,
        }
    }
}

/// STradeGetList_Get  (Common/DBStruct.h:1815)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeGetList_GetSet  (Common/DBStruct.h:1829)  size=13
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGetList_GetSet {
    pub lGoodsID: i32,
    pub lLastPrice: i32,
    pub lYesterPrice: i32,
    pub lFlag: u8,
}

impl Default for STradeGetList_GetSet {
    fn default() -> Self {
        Self {
            lGoodsID: 0,
            lLastPrice: 0,
            lYesterPrice: 0,
            lFlag: 0,
        }
    }
}

/// STradeRemoveEquips_Set  (Common/DBStruct.h:1848)  size=3804
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeRemoveEquips_Set {
    pub lNum: i32,
    pub lEquipKey: [u8; 3800],
}

impl Default for STradeRemoveEquips_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            lEquipKey: [0u8; 3800],
        }
    }
}

/// STradeRemoveEquips_Get  (Common/DBStruct.h:1860)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeRemoveEquips_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeRemoveEquips_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeRemoveEquips_GetSet  (Common/DBStruct.h:1874)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeRemoveEquips_GetSet {
    pub lEquipKey: i32,
}

impl Default for STradeRemoveEquips_GetSet {
    fn default() -> Self {
        Self {
            lEquipKey: 0,
        }
    }
}

/// STradeAdd_Set  (Common/DBStruct.h:1890)  size=64
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeAdd_Set {
    pub lActorID: i32,
    pub lBuy: u8,
    pub lGoodsId: i32,
    pub szGoodsName: [u8; 32],
    pub lPrice: i32,
    pub lNumber: i16,
    pub lTime: u8,
    pub szIPAddr: [u8; 16],
}

impl Default for STradeAdd_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lBuy: 0,
            lGoodsId: 0,
            szGoodsName: [0u8; 32],
            lPrice: 0,
            lNumber: 0,
            lTime: 0,
            szIPAddr: [0u8; 16],
        }
    }
}

/// STradeAdd_Get  (Common/DBStruct.h:1908)  size=148
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub IndexBuffer: [u8; 8],
    pub lTradeNum: i32,
    pub lStartTime: i32,
}

impl Default for STradeAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            IndexBuffer: [0u8; 8],
            lTradeNum: 0,
            lStartTime: 0,
        }
    }
}

/// STradeFirst4_Set  (Common/DBStruct.h:1929)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeFirst4_Set {
    pub lGoodsID: i32,
}

impl Default for STradeFirst4_Set {
    fn default() -> Self {
        Self {
            lGoodsID: 0,
        }
    }
}

/// STradeFirst4_Get  (Common/DBStruct.h:1940)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeFirst4_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeFirst4_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeFirst4_GetSet  (Common/DBStruct.h:1954)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeFirst4_GetSet {
    pub lBuy: u8,
    pub lPrice: i32,
    pub lNumber: i32,
}

impl Default for STradeFirst4_GetSet {
    fn default() -> Self {
        Self {
            lBuy: 0,
            lPrice: 0,
            lNumber: 0,
        }
    }
}

/// STradeLastLog_Set  (Common/DBStruct.h:1972)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeLastLog_Set {
    pub lGoodsID: i32,
}

impl Default for STradeLastLog_Set {
    fn default() -> Self {
        Self {
            lGoodsID: 0,
        }
    }
}

/// STradeLastLog_Get  (Common/DBStruct.h:1983)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeLastLog_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeLastLog_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeLastsLog_GetSet  (Common/DBStruct.h:1997)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeLastsLog_GetSet {
    pub lPrice: i32,
    pub lNumber: i32,
    pub lTime: i32,
}

impl Default for STradeLastsLog_GetSet {
    fn default() -> Self {
        Self {
            lPrice: 0,
            lNumber: 0,
            lTime: 0,
        }
    }
}

/// STradeGoodsHistory_Set  (Common/DBStruct.h:2015)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGoodsHistory_Set {
    pub lGoodsID: i32,
}

impl Default for STradeGoodsHistory_Set {
    fn default() -> Self {
        Self {
            lGoodsID: 0,
        }
    }
}

/// STradeGoodsHistory_Get  (Common/DBStruct.h:2026)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGoodsHistory_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeGoodsHistory_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeGoodsHistory_GetSet  (Common/DBStruct.h:2040)  size=5
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGoodsHistory_GetSet {
    pub lPos: u8,
    pub lPrice: i32,
}

impl Default for STradeGoodsHistory_GetSet {
    fn default() -> Self {
        Self {
            lPos: 0,
            lPrice: 0,
        }
    }
}

/// STradeMyList_Set  (Common/DBStruct.h:2057)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeMyList_Set {
    pub lActorID: i32,
}

impl Default for STradeMyList_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// STradeMyList_Get  (Common/DBStruct.h:2068)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeMyList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeMyList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeMyList_GetSet  (Common/DBStruct.h:2082)  size=27
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeMyList_GetSet {
    pub lBuy: u8,
    pub IndexBuffer: [u8; 8],
    pub lGoodsID: i32,
    pub lPrice: i32,
    pub lNumber: i16,
    pub lLeftNumber: i16,
    pub lTime: u8,
    pub lStartTime: i32,
    pub nInvalueTime: u8,
}

impl Default for STradeMyList_GetSet {
    fn default() -> Self {
        Self {
            lBuy: 0,
            IndexBuffer: [0u8; 8],
            lGoodsID: 0,
            lPrice: 0,
            lNumber: 0,
            lLeftNumber: 0,
            lTime: 0,
            lStartTime: 0,
            nInvalueTime: 0,
        }
    }
}

/// STradeDel_Set  (Common/DBStruct.h:2106)  size=13
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeDel_Set {
    pub lActorID: i32,
    pub IndexBuffer: [u8; 8],
    pub lFlag: u8,
}

impl Default for STradeDel_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            IndexBuffer: [0u8; 8],
            lFlag: 0,
        }
    }
}

/// STradeDel_Get  (Common/DBStruct.h:2119)  size=144
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lGoodsID: i32,
    pub lPrice: i32,
    pub lNumber: i16,
    pub lLeftNumber: i16,
}

impl Default for STradeDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lGoodsID: 0,
            lPrice: 0,
            lNumber: 0,
            lLeftNumber: 0,
        }
    }
}

/// STradeAddEquip_Set  (Common/DBStruct.h:2141)  size=131
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeAddEquip_Set {
    pub lServerID: u8,
    pub lActorID: i32,
    pub lGoodsID: i32,
    pub lPrice: i32,
    pub ItemName: [u8; 16],
    pub lStartTime: i32,
    pub lTime: u8,
    pub GoodsBuffer: [u8; 97],
}

impl Default for STradeAddEquip_Set {
    fn default() -> Self {
        Self {
            lServerID: 0,
            lActorID: 0,
            lGoodsID: 0,
            lPrice: 0,
            ItemName: [0u8; 16],
            lStartTime: 0,
            lTime: 0,
            GoodsBuffer: [0u8; 97],
        }
    }
}

/// STradeAddEquip_Get  (Common/DBStruct.h:2159)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeAddEquip_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lIndex: i32,
}

impl Default for STradeAddEquip_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lIndex: 0,
        }
    }
}

/// STradeGetEquip_Set  (Common/DBStruct.h:2178)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGetEquip_Set {
    pub lServerID: u8,
}

impl Default for STradeGetEquip_Set {
    fn default() -> Self {
        Self {
            lServerID: 0,
        }
    }
}

/// STradeGetEquip_Get  (Common/DBStruct.h:2189)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGetEquip_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for STradeGetEquip_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// STradeGetEquip_GetSet  (Common/DBStruct.h:2203)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeGetEquip_GetSet {
    pub lIndex: i32,
    pub lActorID: i32,
    pub szActorName: [u8; 18],
    pub lGoodsID: i32,
    pub lPrice: i32,
    pub lStartTime: i32,
    pub lTime: u8,
    pub GoodsBuffer: [u8; 97],
}

impl Default for STradeGetEquip_GetSet {
    fn default() -> Self {
        Self {
            lIndex: 0,
            lActorID: 0,
            szActorName: [0u8; 18],
            lGoodsID: 0,
            lPrice: 0,
            lStartTime: 0,
            lTime: 0,
            GoodsBuffer: [0u8; 97],
        }
    }
}

/// STradeDelEquip_Set  (Common/DBStruct.h:2226)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeDelEquip_Set {
    pub lIndex: i32,
}

impl Default for STradeDelEquip_Set {
    fn default() -> Self {
        Self {
            lIndex: 0,
        }
    }
}

/// STradeDelEquip_Get  (Common/DBStruct.h:2237)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeDelEquip_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for STradeDelEquip_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// STradeRemoveEquipment_Set  (Common/DBStruct.h:2254)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeRemoveEquipment_Set {
    pub lActorID: i32,
    pub lIndex: i32,
}

impl Default for STradeRemoveEquipment_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lIndex: 0,
        }
    }
}

/// STradeRemoveEquipment_Get  (Common/DBStruct.h:2266)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct STradeRemoveEquipment_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for STradeRemoveEquipment_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqHouseLoadIndex_Set  (Common/DBStruct.h:2284)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadIndex_Set {
    pub nDynamciID: u16,
}

impl Default for SReqHouseLoadIndex_Set {
    fn default() -> Self {
        Self {
            nDynamciID: 0,
        }
    }
}

/// SReqHouseLoadIndex_Get  (Common/DBStruct.h:2295)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadIndex_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SReqHouseLoadIndex_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SReqHouseLoadIndex_GetSet  (Common/DBStruct.h:2309)  size=52
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadIndex_GetSet {
    pub nPrimaryKey: u32,
    pub nEntryID: u16,
    pub nDynamicID: u16,
    pub nHouseKey: u16,
    pub nStatusKey: u16,
    pub nActorID: u32,
    pub szHouseName: [u8; 32],
    pub nLevel: u16,
    pub nSexID: u16,
}

impl Default for SReqHouseLoadIndex_GetSet {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nEntryID: 0,
            nDynamicID: 0,
            nHouseKey: 0,
            nStatusKey: 0,
            nActorID: 0,
            szHouseName: [0u8; 32],
            nLevel: 0,
            nSexID: 0,
        }
    }
}

/// SReqHouseLoadActorData_Set  (Common/DBStruct.h:2334)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadActorData_Set {
    pub nPrimaryKey: u32,
}

impl Default for SReqHouseLoadActorData_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
        }
    }
}

/// SReqHouseLoadActorData_Get  (Common/DBStruct.h:2345)  size=3718
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadActorData_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nDataLen: u16,
    pub nData: [u8; 3584],
}

impl Default for SReqHouseLoadActorData_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nDataLen: 0,
            nData: [0u8; 3584],
        }
    }
}

/// SReqHouseUpdateData_Set  (Common/DBStruct.h:2365)  size=3636
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdateData_Set {
    pub nPrimaryKey: u32,
    pub nEntryID: u16,
    pub nDynamicID: u16,
    pub nHouseKey: u16,
    pub nStatusKey: u16,
    pub nActorID: u32,
    pub szHouseName: [u8; 32],
    pub nLevel: u16,
    pub nDataLen: u16,
    pub nData: [u8; 3584],
}

impl Default for SReqHouseUpdateData_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nEntryID: 0,
            nDynamicID: 0,
            nHouseKey: 0,
            nStatusKey: 0,
            nActorID: 0,
            szHouseName: [0u8; 32],
            nLevel: 0,
            nDataLen: 0,
            nData: [0u8; 3584],
        }
    }
}

/// SReqHouseUpdateData_Get  (Common/DBStruct.h:2387)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdateData_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqHouseUpdateData_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqHouseAddNewData_Set  (Common/DBStruct.h:2404)  size=46
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseAddNewData_Set {
    pub nEntryID: u16,
    pub nDynamicID: u16,
    pub nHouseKey: u16,
    pub nStatusKey: u16,
    pub nActorID: u32,
    pub szHouseName: [u8; 32],
    pub nLevel: u16,
}

impl Default for SReqHouseAddNewData_Set {
    fn default() -> Self {
        Self {
            nEntryID: 0,
            nDynamicID: 0,
            nHouseKey: 0,
            nStatusKey: 0,
            nActorID: 0,
            szHouseName: [0u8; 32],
            nLevel: 0,
        }
    }
}

/// SReqHouseAddNewData_Get  (Common/DBStruct.h:2421)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseAddNewData_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nPrimaryKey: u32,
}

impl Default for SReqHouseAddNewData_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nPrimaryKey: 0,
        }
    }
}

/// SReqHouseDestoryData_Set  (Common/DBStruct.h:2441)  size=14
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseDestoryData_Set {
    pub nPrimaryKey: u32,
    pub nHouseKey: u16,
    pub nDynamicID: u16,
    pub nEntryID: u16,
    pub lActorID: i32,
}

impl Default for SReqHouseDestoryData_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nHouseKey: 0,
            nDynamicID: 0,
            nEntryID: 0,
            lActorID: 0,
        }
    }
}

/// SReqHouseDestoryData_Get  (Common/DBStruct.h:2456)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseDestoryData_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqHouseDestoryData_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqHouseAddEntry_Set  (Common/DBStruct.h:2473)  size=22
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseAddEntry_Set {
    pub nEntryID: u16,
    pub nServerID: u16,
    pub nPrimaryKey: u32,
    pub nOwnerActorID: u32,
    pub nStartDate: i32,
    pub nValueDays: u32,
    pub nDelayFlag: u8,
    pub nIsUsed: u8,
}

impl Default for SReqHouseAddEntry_Set {
    fn default() -> Self {
        Self {
            nEntryID: 0,
            nServerID: 0,
            nPrimaryKey: 0,
            nOwnerActorID: 0,
            nStartDate: 0,
            nValueDays: 0,
            nDelayFlag: 0,
            nIsUsed: 0,
        }
    }
}

/// SReqHouseAddEntry_Get  (Common/DBStruct.h:2492)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseAddEntry_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nDoorSerialID: u32,
}

impl Default for SReqHouseAddEntry_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nDoorSerialID: 0,
        }
    }
}

/// SReqHouseLoadEntry_Set  (Common/DBStruct.h:2510)  size=6
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadEntry_Set {
    pub nServerID: u16,
    pub nDoorSerialID: u32,
}

impl Default for SReqHouseLoadEntry_Set {
    fn default() -> Self {
        Self {
            nServerID: 0,
            nDoorSerialID: 0,
        }
    }
}

/// SReqHouseLoadEntry_Get  (Common/DBStruct.h:2523)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadEntry_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SReqHouseLoadEntry_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SReqHouseLoadEntry_GetSet  (Common/DBStruct.h:2537)  size=28
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadEntry_GetSet {
    pub nDoorSerialID: u32,
    pub nEntryID: u16,
    pub nServerID: u16,
    pub nPrimaryKey: u32,
    pub nOwnerActorID: u32,
    pub nStartDate: i32,
    pub nValueDays: u32,
    pub nDelayFlag: u8,
    pub nIsUsed: u8,
    pub nAttachSvrID: u16,
}

impl Default for SReqHouseLoadEntry_GetSet {
    fn default() -> Self {
        Self {
            nDoorSerialID: 0,
            nEntryID: 0,
            nServerID: 0,
            nPrimaryKey: 0,
            nOwnerActorID: 0,
            nStartDate: 0,
            nValueDays: 0,
            nDelayFlag: 0,
            nIsUsed: 0,
            nAttachSvrID: 0,
        }
    }
}

/// SReqHouseRemoveEntry_Set  (Common/DBStruct.h:2562)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseRemoveEntry_Set {
    pub nDoorSerialID: u32,
    pub nActorID: u32,
}

impl Default for SReqHouseRemoveEntry_Set {
    fn default() -> Self {
        Self {
            nDoorSerialID: 0,
            nActorID: 0,
        }
    }
}

/// SReqHouseRemoveEntry_Get  (Common/DBStruct.h:2574)  size=154
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseRemoveEntry_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nEntryID: u16,
    pub nServerID: u16,
    pub nPrimaryKey: u32,
    pub nOwnerActorID: u32,
    pub nStartDate: i32,
    pub nValueDays: u32,
    pub nDelayFlag: u8,
    pub nIsUsed: u8,
}

impl Default for SReqHouseRemoveEntry_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nEntryID: 0,
            nServerID: 0,
            nPrimaryKey: 0,
            nOwnerActorID: 0,
            nStartDate: 0,
            nValueDays: 0,
            nDelayFlag: 0,
            nIsUsed: 0,
        }
    }
}

/// SReqHouseUpdateEntry_Set  (Common/DBStruct.h:2599)  size=26
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdateEntry_Set {
    pub nDoorSerialID: u32,
    pub nEntryID: u16,
    pub nServerID: u16,
    pub nPrimaryKey: u32,
    pub nOwnerActorID: u32,
    pub nStartDate: i32,
    pub nValueDays: u32,
    pub nDelayFlag: u8,
    pub nIsUsed: u8,
}

impl Default for SReqHouseUpdateEntry_Set {
    fn default() -> Self {
        Self {
            nDoorSerialID: 0,
            nEntryID: 0,
            nServerID: 0,
            nPrimaryKey: 0,
            nOwnerActorID: 0,
            nStartDate: 0,
            nValueDays: 0,
            nDelayFlag: 0,
            nIsUsed: 0,
        }
    }
}

/// SReqHouseUpdateEntry_Get  (Common/DBStruct.h:2618)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdateEntry_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqHouseUpdateEntry_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaAdd_Set  (Common/DBStruct.h:2635)  size=58
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAdd_Set {
    pub szConsortiaName: [u8; 18],
    pub lServerID: u8,
    pub lCdrActorID: i32,
    pub lIcon: u8,
    pub lDependencyID: i32,
    pub lTime: i32,
    pub lPopularity: i32,
    pub nWeekActivity: i32,
    pub szName: [u8; 18],
}

impl Default for SConsortiaAdd_Set {
    fn default() -> Self {
        Self {
            szConsortiaName: [0u8; 18],
            lServerID: 0,
            lCdrActorID: 0,
            lIcon: 0,
            lDependencyID: 0,
            lTime: 0,
            lPopularity: 0,
            nWeekActivity: 0,
            szName: [0u8; 18],
        }
    }
}

/// SConsortiaAdd_Get  (Common/DBStruct.h:2654)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lConsortiaId: i32,
}

impl Default for SConsortiaAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lConsortiaId: 0,
        }
    }
}

/// SConsortiaDelete_Set  (Common/DBStruct.h:2673)  size=137
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelete_Set {
    pub lCdrActorID: i32,
    pub lConsortiaID: i32,
    pub lServerID: u8,
    pub szReason: [u8; 128],
}

impl Default for SConsortiaDelete_Set {
    fn default() -> Self {
        Self {
            lCdrActorID: 0,
            lConsortiaID: 0,
            lServerID: 0,
            szReason: [0u8; 128],
        }
    }
}

/// SConsortiaDelete_Get  (Common/DBStruct.h:2687)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelete_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaDelete_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaGetList_Set  (Common/DBStruct.h:2704)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaGetList_Set {
    pub lServerID: u8,
}

impl Default for SConsortiaGetList_Set {
    fn default() -> Self {
        Self {
            lServerID: 0,
        }
    }
}

/// SConsortiaGetList_Get  (Common/DBStruct.h:2715)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaGetList_GetSet  (Common/DBStruct.h:2729)  size=1040
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaGetList_GetSet {
    pub lConsortiaID: i32,
    pub szConsortiaName: [u8; 18],
    pub lCdrActorID: i32,
    pub szCdrActorName: [u8; 18],
    pub lIcon: u8,
    pub lDependencyID: i32,
    pub lTime: i32,
    pub szBulletin: [u8; 400],
    pub lMoney: i32,
    pub lExp: i32,
    pub lPopularity: i32,
    pub lLevel: u8,
    pub lBattle: u8,
    pub lBattle2: u8,
    pub lBattle3: u8,
    pub lMercenaryNum: u8,
    pub lCorpsNum: u8,
    pub lIncrMercenaryNum: u8,
    pub lIncrCorpsNum: u8,
    pub SkillBuf: [u8; 300],
    pub lSkillMaxNum: u8,
    pub lSkillVelocity: i16,
    pub lSkillExpend: u8,
    pub lCamp: u8,
    pub SigBuff: [u8; 246],
    pub nWeekActivity: i32,
    pub lOfflineTime: i32,
    pub lAllyConIDFst: i32,
    pub lAllyConIDSec: i32,
}

impl Default for SConsortiaGetList_GetSet {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            szConsortiaName: [0u8; 18],
            lCdrActorID: 0,
            szCdrActorName: [0u8; 18],
            lIcon: 0,
            lDependencyID: 0,
            lTime: 0,
            szBulletin: [0u8; 400],
            lMoney: 0,
            lExp: 0,
            lPopularity: 0,
            lLevel: 0,
            lBattle: 0,
            lBattle2: 0,
            lBattle3: 0,
            lMercenaryNum: 0,
            lCorpsNum: 0,
            lIncrMercenaryNum: 0,
            lIncrCorpsNum: 0,
            SkillBuf: [0u8; 300],
            lSkillMaxNum: 0,
            lSkillVelocity: 0,
            lSkillExpend: 0,
            lCamp: 0,
            SigBuff: [0u8; 246],
            nWeekActivity: 0,
            lOfflineTime: 0,
            lAllyConIDFst: 0,
            lAllyConIDSec: 0,
        }
    }
}

/// SConsortiaAddMember_Set  (Common/DBStruct.h:2774)  size=26
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddMember_Set {
    pub lConsortiaID: i32,
    pub lActorID: i32,
    pub szName: [u8; 18],
}

impl Default for SConsortiaAddMember_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lActorID: 0,
            szName: [0u8; 18],
        }
    }
}

/// SConsortiaAddMember_Get  (Common/DBStruct.h:2788)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaAddMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaDelMember_Set  (Common/DBStruct.h:2805)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelMember_Set {
    pub lConsortiaID: i32,
    pub lActorID: i32,
}

impl Default for SConsortiaDelMember_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lActorID: 0,
        }
    }
}

/// SConsortiaDelMember_Get  (Common/DBStruct.h:2817)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaDelMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaGetMember_Set  (Common/DBStruct.h:2834)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaGetMember_Set {
    pub lConsortiaID: i32,
}

impl Default for SConsortiaGetMember_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
        }
    }
}

/// SConsortiaGetMember_Get  (Common/DBStruct.h:2845)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaGetMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaGetMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaGetMember_GetSet  (Common/DBStruct.h:2859)  size=43
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaGetMember_GetSet {
    pub lActorID: i32,
    pub lConsortiaID: i32,
    pub szActorName: [u8; 18],
    pub lLevel: u8,
    pub lActivity: i32,
    pub lContribute: i32,
    pub nPositonID: i32,
    pub nNameID: i32,
}

impl Default for SConsortiaGetMember_GetSet {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lConsortiaID: 0,
            szActorName: [0u8; 18],
            lLevel: 0,
            lActivity: 0,
            lContribute: 0,
            nPositonID: 0,
            nNameID: 0,
        }
    }
}

/// SConsortiaUpdate_Set  (Common/DBStruct.h:2881)  size=1040
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaUpdate_Set {
    pub lConsortiaID: i32,
    pub szConsortiaName: [u8; 18],
    pub lCdrActorID: i32,
    pub szCdrActorName: [u8; 18],
    pub lIcon: u8,
    pub lDependencyID: i32,
    pub lTime: i32,
    pub szBulletin: [u8; 400],
    pub lMoney: i32,
    pub lExp: i32,
    pub lPopularity: i32,
    pub lLevel: u8,
    pub lBattle: u8,
    pub lBattle2: u8,
    pub lBattle3: u8,
    pub lMercenaryNum: u8,
    pub lCorpsNum: u8,
    pub lIncrMercenaryNum: u8,
    pub lIncrCorpsNum: u8,
    pub SkillBuf: [u8; 300],
    pub lSkillMaxNum: u8,
    pub lSkillVelocity: i16,
    pub lSkillExpend: u8,
    pub lCamp: u8,
    pub SigBuff: [u8; 246],
    pub nWeekActivity: i32,
    pub lOfflineTime: i32,
    pub lAllyConIDFst: i32,
    pub lAllyConIDSec: i32,
}

impl Default for SConsortiaUpdate_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            szConsortiaName: [0u8; 18],
            lCdrActorID: 0,
            szCdrActorName: [0u8; 18],
            lIcon: 0,
            lDependencyID: 0,
            lTime: 0,
            szBulletin: [0u8; 400],
            lMoney: 0,
            lExp: 0,
            lPopularity: 0,
            lLevel: 0,
            lBattle: 0,
            lBattle2: 0,
            lBattle3: 0,
            lMercenaryNum: 0,
            lCorpsNum: 0,
            lIncrMercenaryNum: 0,
            lIncrCorpsNum: 0,
            SkillBuf: [0u8; 300],
            lSkillMaxNum: 0,
            lSkillVelocity: 0,
            lSkillExpend: 0,
            lCamp: 0,
            SigBuff: [0u8; 246],
            nWeekActivity: 0,
            lOfflineTime: 0,
            lAllyConIDFst: 0,
            lAllyConIDSec: 0,
        }
    }
}

/// SConsortiaUpdate_Get  (Common/DBStruct.h:2921)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaUpdateMem_Set  (Common/DBStruct.h:2938)  size=24
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaUpdateMem_Set {
    pub lActorID: i32,
    pub lConsortiaID: i32,
    pub lActivity: i32,
    pub lContribute: i32,
    pub nPositonID: i32,
    pub nNameID: i32,
}

impl Default for SConsortiaUpdateMem_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lConsortiaID: 0,
            lActivity: 0,
            lContribute: 0,
            nPositonID: 0,
            nNameID: 0,
        }
    }
}

/// SConsortiaUpdateMem_Get  (Common/DBStruct.h:2953)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaUpdateMem_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaUpdateMem_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SPointGetCenter_Set  (Common/DBStruct.h:2970)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointGetCenter_Set {
    pub lUserID: i32,
}

impl Default for SPointGetCenter_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
        }
    }
}

/// SPointGetCenter_Get  (Common/DBStruct.h:2981)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointGetCenter_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SPointGetCenter_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SPointGetWorld_Set  (Common/DBStruct.h:3000)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointGetWorld_Set {
    pub lUserID: i32,
}

impl Default for SPointGetWorld_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
        }
    }
}

/// SPointGetWorld_Get  (Common/DBStruct.h:3011)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointGetWorld_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SPointGetWorld_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SPointUse_Set  (Common/DBStruct.h:3030)  size=50
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointUse_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub lType: i32,
    pub lPara1: i32,
    pub lPara2: i32,
    pub lUseNum: i32,
    pub UIDBuffer: [u8; 10],
    pub szIP: [u8; 16],
}

impl Default for SPointUse_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            lType: 0,
            lPara1: 0,
            lPara2: 0,
            lUseNum: 0,
            UIDBuffer: [0u8; 10],
            szIP: [0u8; 16],
        }
    }
}

/// SPointUse_Get  (Common/DBStruct.h:3048)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointUse_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SPointUse_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SPointBourseSell_Set  (Common/DBStruct.h:3067)  size=28
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseSell_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub lSellNum: i32,
    pub lPrice: i32,
    pub lTime: u8,
    pub UIDBuffer: [u8; 10],
    pub lServerID: u8,
}

impl Default for SPointBourseSell_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            lSellNum: 0,
            lPrice: 0,
            lTime: 0,
            UIDBuffer: [0u8; 10],
            lServerID: 0,
        }
    }
}

/// SPointBourseSell_Get  (Common/DBStruct.h:3084)  size=140
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseSell_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
    pub RID: i32,
}

impl Default for SPointBourseSell_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
            RID: 0,
        }
    }
}

/// SPointBourseUndo_Set  (Common/DBStruct.h:3104)  size=22
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseUndo_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub RID: i32,
    pub UIDBuffer: [u8; 10],
}

impl Default for SPointBourseUndo_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            RID: 0,
            UIDBuffer: [0u8; 10],
        }
    }
}

/// SPointBourseUndo_Get  (Common/DBStruct.h:3118)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseUndo_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SPointBourseUndo_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SPointBourseBuy_Set  (Common/DBStruct.h:3137)  size=30
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseBuy_Set {
    pub lUserID_Sell: i32,
    pub lActorID_Sell: i32,
    pub lUserID_Buy: i32,
    pub lActorID_Buy: i32,
    pub RID: i32,
    pub UIDBuffer: [u8; 10],
}

impl Default for SPointBourseBuy_Set {
    fn default() -> Self {
        Self {
            lUserID_Sell: 0,
            lActorID_Sell: 0,
            lUserID_Buy: 0,
            lActorID_Buy: 0,
            RID: 0,
            UIDBuffer: [0u8; 10],
        }
    }
}

/// SPointBourseBuy_Get  (Common/DBStruct.h:3154)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseBuy_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SPointBourseBuy_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SPointCenterUse_Set  (Common/DBStruct.h:3173)  size=79
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointCenterUse_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub lUseNum: i32,
    pub PSWBuffer: [u8; 41],
    pub UIDBuffer: [u8; 10],
    pub szGameWorld: [u8; 16],
}

impl Default for SPointCenterUse_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            lUseNum: 0,
            PSWBuffer: [0u8; 41],
            UIDBuffer: [0u8; 10],
            szGameWorld: [0u8; 16],
        }
    }
}

/// SPointCenterUse_Get  (Common/DBStruct.h:3189)  size=152
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointCenterUse_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub GUIDBuffer: [u8; 16],
    pub lPointNum: i32,
}

impl Default for SPointCenterUse_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            GUIDBuffer: [0u8; 16],
            lPointNum: 0,
        }
    }
}

/// SPointWorldAdd_Set  (Common/DBStruct.h:3210)  size=38
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointWorldAdd_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub lAddNum: i32,
    pub GUIDBuffer: [u8; 16],
    pub UIDBuffer: [u8; 10],
}

impl Default for SPointWorldAdd_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            lAddNum: 0,
            GUIDBuffer: [0u8; 16],
            UIDBuffer: [0u8; 10],
        }
    }
}

/// SPointWorldAdd_Get  (Common/DBStruct.h:3225)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointWorldAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SPointWorldAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SPointBourseList_Set  (Common/DBStruct.h:3244)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseList_Set {
    pub lServerID: u8,
}

impl Default for SPointBourseList_Set {
    fn default() -> Self {
        Self {
            lServerID: 0,
        }
    }
}

/// SPointBourseList_Get  (Common/DBStruct.h:3255)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SPointBourseList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SPointBourseList_GetSet  (Common/DBStruct.h:3269)  size=43
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointBourseList_GetSet {
    pub RID: i32,
    pub lUserID: i32,
    pub lActorID: i32,
    pub lSellNum: i32,
    pub lPrice: i32,
    pub lStartTime: i32,
    pub lTime: u8,
    pub szActorName: [u8; 18],
}

impl Default for SPointBourseList_GetSet {
    fn default() -> Self {
        Self {
            RID: 0,
            lUserID: 0,
            lActorID: 0,
            lSellNum: 0,
            lPrice: 0,
            lStartTime: 0,
            lTime: 0,
            szActorName: [0u8; 18],
        }
    }
}

/// SMonitorMonster_Set  (Common/DBStruct.h:3292)  size=3604
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorMonster_Set {
    pub lNum: i32,
    pub MonsterBuf: [u8; 3600],
}

impl Default for SMonitorMonster_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            MonsterBuf: [0u8; 3600],
        }
    }
}

/// SMonitorMonster_Get  (Common/DBStruct.h:3304)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorMonster_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorMonster_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorLevel_Set  (Common/DBStruct.h:3321)  size=23
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorLevel_Set {
    pub lActorID: i32,
    pub lLevel: u8,
    pub lHeroType1: u8,
    pub lHeroType2: u8,
    pub lTime: i32,
    pub lOverflowExp: i32,
    pub lConsumeExp: i32,
    pub lConsumeSliver: i32,
}

impl Default for SMonitorLevel_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lLevel: 0,
            lHeroType1: 0,
            lHeroType2: 0,
            lTime: 0,
            lOverflowExp: 0,
            lConsumeExp: 0,
            lConsumeSliver: 0,
        }
    }
}

/// SMonitorLevel_Get  (Common/DBStruct.h:3340)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorLevel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorLevel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorGoodsCreate_Set  (Common/DBStruct.h:3357)  size=3604
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorGoodsCreate_Set {
    pub lNum: i32,
    pub GoodsBuf: [u8; 3600],
}

impl Default for SMonitorGoodsCreate_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            GoodsBuf: [0u8; 3600],
        }
    }
}

/// SMonitorGoodsCreate_Get  (Common/DBStruct.h:3369)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorGoodsCreate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorGoodsCreate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorGoodsDestroy_Set  (Common/DBStruct.h:3386)  size=3604
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorGoodsDestroy_Set {
    pub lNum: i32,
    pub GoodsBuf: [u8; 3600],
}

impl Default for SMonitorGoodsDestroy_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            GoodsBuf: [0u8; 3600],
        }
    }
}

/// SMonitorGoodsDestroy_Get  (Common/DBStruct.h:3398)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorGoodsDestroy_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorGoodsDestroy_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorTask_Set  (Common/DBStruct.h:3415)  size=3604
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorTask_Set {
    pub lNum: i32,
    pub TaskBuf: [u8; 3600],
}

impl Default for SMonitorTask_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            TaskBuf: [0u8; 3600],
        }
    }
}

/// SMonitorTask_Get  (Common/DBStruct.h:3427)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorTask_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorTask_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorBattle_Set  (Common/DBStruct.h:3444)  size=3604
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorBattle_Set {
    pub lNum: i32,
    pub TaskBuf: [u8; 3600],
}

impl Default for SMonitorBattle_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            TaskBuf: [0u8; 3600],
        }
    }
}

/// SMonitorBattle_Get  (Common/DBStruct.h:3457)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorBattle_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorBattle_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorMoraleGoodsBuy_Set  (Common/DBStruct.h:3474)  size=3604
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorMoraleGoodsBuy_Set {
    pub lNum: i32,
    pub MoraleGoodsBuf: [u8; 3600],
}

impl Default for SMonitorMoraleGoodsBuy_Set {
    fn default() -> Self {
        Self {
            lNum: 0,
            MoraleGoodsBuf: [0u8; 3600],
        }
    }
}

/// SMonitorMoraleGoodsBuy_Get  (Common/DBStruct.h:3487)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorMoraleGoodsBuy_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorMoraleGoodsBuy_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorGameData_Set  (Common/DBStruct.h:3504)  size=3970
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorGameData_Set {
    pub shNum: i16,
    pub MoraleGoodsBuf: [u8; 3968],
}

impl Default for SMonitorGameData_Set {
    fn default() -> Self {
        Self {
            shNum: 0,
            MoraleGoodsBuf: [0u8; 3968],
        }
    }
}

/// SMonitorGameData_Get  (Common/DBStruct.h:3517)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorGameData_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorGameData_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SSelectStatistics_Set  (Common/DBStruct.h:3534)  size=45
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SSelectStatistics_Set {
    pub lActorID: i32,
    pub nRankType: u8,
    pub lTopValue: i32,
    pub nStatDate: i32,
    pub szLuaCallback: [u8; 32],
}

impl Default for SSelectStatistics_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            nRankType: 0,
            lTopValue: 0,
            nStatDate: 0,
            szLuaCallback: [0u8; 32],
        }
    }
}

/// SSelectStatistics_Get  (Common/DBStruct.h:3549)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SSelectStatistics_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nNum: i32,
}

impl Default for SSelectStatistics_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nNum: 0,
        }
    }
}

/// SSelectStatistics_GetSet  (Common/DBStruct.h:3563)  size=133
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SSelectStatistics_GetSet {
    pub nCampID: u8,
    pub nExpLevel: i32,
    pub nUserID: i32,
    pub nActorID: i32,
    pub szActorName: [u8; 32],
    pub nActiveValue: i32,
    pub nRankSerial: i32,
    pub nRankValue: i32,
    pub nDynamicValue1: i32,
    pub nDynamicValue2: i32,
    pub nDynamicValue3: i32,
    pub szText: [u8; 64],
}

impl Default for SSelectStatistics_GetSet {
    fn default() -> Self {
        Self {
            nCampID: 0,
            nExpLevel: 0,
            nUserID: 0,
            nActorID: 0,
            szActorName: [0u8; 32],
            nActiveValue: 0,
            nRankSerial: 0,
            nRankValue: 0,
            nDynamicValue1: 0,
            nDynamicValue2: 0,
            nDynamicValue3: 0,
            szText: [0u8; 64],
        }
    }
}

/// SGetInfoByActorName_Set  (Common/DBStruct.h:3591)  size=18
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetInfoByActorName_Set {
    pub szActorName: [u8; 18],
}

impl Default for SGetInfoByActorName_Set {
    fn default() -> Self {
        Self {
            szActorName: [0u8; 18],
        }
    }
}

/// SGetInfoByActorName_Get  (Common/DBStruct.h:3602)  size=160
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetInfoByActorName_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lUserID: i32,
    pub lActorID: i32,
    pub Buff: [u8; 20],
}

impl Default for SGetInfoByActorName_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lUserID: 0,
            lActorID: 0,
            Buff: [0u8; 20],
        }
    }
}

/// SMonitorActorValue_Set  (Common/DBStruct.h:3624)  size=51
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorActorValue_Set {
    pub lActorId: i32,
    pub lReserveId: i32,
    pub lValueType: u8,
    pub lNum: i32,
    pub lOpType: u8,
    pub lApproach: u8,
    pub lReserveTime: i32,
    pub szDesc: [u8; 32],
}

impl Default for SMonitorActorValue_Set {
    fn default() -> Self {
        Self {
            lActorId: 0,
            lReserveId: 0,
            lValueType: 0,
            lNum: 0,
            lOpType: 0,
            lApproach: 0,
            lReserveTime: 0,
            szDesc: [0u8; 32],
        }
    }
}

/// SMonitorActorValue_Get  (Common/DBStruct.h:3642)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorActorValue_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorActorValue_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorActorGoods_Set  (Common/DBStruct.h:3659)  size=150
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorActorGoods_Set {
    pub lGoodsId: i32,
    pub lGoodsNum: i32,
    pub szExclusiveId: [u8; 16],
    pub lMapID: i16,
    pub lLocX: i16,
    pub lLocY: i16,
    pub lFrom: i32,
    pub lFromType: u8,
    pub lTo: i32,
    pub lToType: u8,
    pub lApproach: u8,
    pub aAssoc: [u8; 16],
    pub lCurEndure: i16,
    pub lMaxCurEndure: i16,
    pub lEffectbuffer: [u8; 26],
    pub lSmeltLevel: u8,
    pub lReserve: i16,
    pub lFlag: u8,
    pub lTradeCount: u8,
    pub lTime: i32,
    pub szDesc: [u8; 16],
    pub lTradeMoneyNum: i32,
    pub szMaker: [u8; 18],
    pub AdditionalBuf: [u8; 16],
}

impl Default for SMonitorActorGoods_Set {
    fn default() -> Self {
        Self {
            lGoodsId: 0,
            lGoodsNum: 0,
            szExclusiveId: [0u8; 16],
            lMapID: 0,
            lLocX: 0,
            lLocY: 0,
            lFrom: 0,
            lFromType: 0,
            lTo: 0,
            lToType: 0,
            lApproach: 0,
            aAssoc: [0u8; 16],
            lCurEndure: 0,
            lMaxCurEndure: 0,
            lEffectbuffer: [0u8; 26],
            lSmeltLevel: 0,
            lReserve: 0,
            lFlag: 0,
            lTradeCount: 0,
            lTime: 0,
            szDesc: [0u8; 16],
            lTradeMoneyNum: 0,
            szMaker: [0u8; 18],
            AdditionalBuf: [0u8; 16],
        }
    }
}

/// SMonitorActorGoods_Get  (Common/DBStruct.h:3693)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorActorGoods_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorActorGoods_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMonitorWarning_Set  (Common/DBStruct.h:3710)  size=133
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorWarning_Set {
    pub lType: u8,
    pub lActorID: i32,
    pub szErrMsg: [u8; 128],
}

impl Default for SMonitorWarning_Set {
    fn default() -> Self {
        Self {
            lType: 0,
            lActorID: 0,
            szErrMsg: [0u8; 128],
        }
    }
}

/// SMonitorWarning_Get  (Common/DBStruct.h:3723)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMonitorWarning_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMonitorWarning_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SManageForbidAccount_Set  (Common/DBStruct.h:3738)  size=460
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SManageForbidAccount_Set {
    pub lActorID: i32,
    pub lUserID: i32,
    pub lGMActorID: i32,
    pub lGMUserID: i32,
    pub lPeriod: i32,
    pub szWorldName: [u8; 32],
    pub szDes: [u8; 400],
    pub lUserType: i32,
    pub lPeriodType: i32,
}

impl Default for SManageForbidAccount_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lUserID: 0,
            lGMActorID: 0,
            lGMUserID: 0,
            lPeriod: 0,
            szWorldName: [0u8; 32],
            szDes: [0u8; 400],
            lUserType: 0,
            lPeriodType: 0,
        }
    }
}

/// SManageForbidAccount_Get  (Common/DBStruct.h:3758)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SManageForbidAccount_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SManageForbidAccount_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SPlayerGMCommand_Set  (Common/DBStruct.h:3777)  size=488
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPlayerGMCommand_Set {
    pub lActorID: i32,
    pub lUserID: i32,
    pub lGMActorID: i32,
    pub lGMUserID: i32,
    pub szWorldName: [u8; 32],
    pub lOperationID: i32,
    pub lPeriod: i32,
    pub szGMName: [u8; 32],
    pub szDes: [u8; 400],
}

impl Default for SPlayerGMCommand_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lUserID: 0,
            lGMActorID: 0,
            lGMUserID: 0,
            szWorldName: [0u8; 32],
            lOperationID: 0,
            lPeriod: 0,
            szGMName: [0u8; 32],
            szDes: [0u8; 400],
        }
    }
}

/// SPlayerGMCommand_Get  (Common/DBStruct.h:3795)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPlayerGMCommand_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SPlayerGMCommand_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// DB_S_Head  (Common/DBStruct.h:3810)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct DB_S_Head {
    pub lServerID: i32,
    pub lMsgMain: i32,
}

impl Default for DB_S_Head {
    fn default() -> Self {
        Self {
            lServerID: 0,
            lMsgMain: 0,
        }
    }
}

/// SDomainLoad_Set  (Common/DBStruct.h:3828)  size=2
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SDomainLoad_Set {
    pub lMap: i16,
}

impl Default for SDomainLoad_Set {
    fn default() -> Self {
        Self {
            lMap: 0,
        }
    }
}

/// SDomainLoad_Get  (Common/DBStruct.h:3839)  size=3933
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SDomainLoad_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lUsedDomainNum: u8,
    pub DomainBuf: [u8; 3800],
}

impl Default for SDomainLoad_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lUsedDomainNum: 0,
            DomainBuf: [0u8; 3800],
        }
    }
}

/// SDomainSave_Set  (Common/DBStruct.h:3859)  size=3803
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SDomainSave_Set {
    pub lMap: i16,
    pub lUsedDomainNum: u8,
    pub DomainBuf: [u8; 3800],
}

impl Default for SDomainSave_Set {
    fn default() -> Self {
        Self {
            lMap: 0,
            lUsedDomainNum: 0,
            DomainBuf: [0u8; 3800],
        }
    }
}

/// SDomainSave_Get  (Common/DBStruct.h:3872)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SDomainSave_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SDomainSave_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaAddAppl_Set  (Common/DBStruct.h:3889)  size=17
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddAppl_Set {
    pub lConsortiaID: i32,
    pub lApplicantID: i32,
    pub lTime: i32,
    pub lLevel: u8,
    pub lActivity: i32,
}

impl Default for SConsortiaAddAppl_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lApplicantID: 0,
            lTime: 0,
            lLevel: 0,
            lActivity: 0,
        }
    }
}

/// SConsortiaAddAppl_Get  (Common/DBStruct.h:3905)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddAppl_Get {
    pub lReturn: i32,
    pub IsExist: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaAddAppl_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            IsExist: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaDelAppl_Set  (Common/DBStruct.h:3923)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelAppl_Set {
    pub lConsortiaID: i32,
    pub lApplicantID: i32,
}

impl Default for SConsortiaDelAppl_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lApplicantID: 0,
        }
    }
}

/// SConsortiaDelAppl_Get  (Common/DBStruct.h:3935)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelAppl_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaDelAppl_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaApplList_Set  (Common/DBStruct.h:3952)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaApplList_Set {
    pub lConsortiaID: i32,
}

impl Default for SConsortiaApplList_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
        }
    }
}

/// SConsortiaApplList_Get  (Common/DBStruct.h:3963)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaApplList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaApplList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaApplList_GetSet  (Common/DBStruct.h:3977)  size=32
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaApplList_GetSet {
    pub lApplicantID: i32,
    pub lTime: i32,
    pub szActorName: [u8; 18],
    pub lLevel: u8,
    pub lActivity: i32,
    pub lCamp: u8,
}

impl Default for SConsortiaApplList_GetSet {
    fn default() -> Self {
        Self {
            lApplicantID: 0,
            lTime: 0,
            szActorName: [0u8; 18],
            lLevel: 0,
            lActivity: 0,
            lCamp: 0,
        }
    }
}

/// SFeeQQPayLogGame_Set  (Common/DBStruct.h:3997)  size=140
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SFeeQQPayLogGame_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub lQQ: i32,
    pub lDeduct: i32,
    pub lBalance: i32,
    pub szIndex: [u8; 40],
    pub szIP: [u8; 16],
    pub szDesc: [u8; 64],
}

impl Default for SFeeQQPayLogGame_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            lQQ: 0,
            lDeduct: 0,
            lBalance: 0,
            szIndex: [0u8; 40],
            szIP: [0u8; 16],
            szDesc: [0u8; 64],
        }
    }
}

/// SFeeQQPayLogGame_Get  (Common/DBStruct.h:4014)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SFeeQQPayLogGame_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lPointNum: i32,
}

impl Default for SFeeQQPayLogGame_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lPointNum: 0,
        }
    }
}

/// SAuctionAddGoods_Set  (Common/DBStruct.h:4032)  size=212
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionAddGoods_Set {
    pub byteAuctionID: [u8; 16],
    pub szSellorName: [u8; 32],
    pub dwSellGoodsID: u32,
    pub dwSellActorID: u32,
    pub dwSellBaseMoney: u32,
    pub byteRebootMode: u8,
    pub bytePayMode: u8,
    pub byteSellMode: u8,
    pub wBuyLowestLevel: u16,
    pub wRiseMinRange: u16,
    pub byteThingBuff: [u8; 97],
    pub dwSellLeftTime: u32,
    pub dwLastBuyerActorID: u32,
    pub dwLastBuyerPayment: u32,
    pub dwLastBuyerServerID: u32,
    pub szLastBuyerName: [u8; 32],
}

impl Default for SAuctionAddGoods_Set {
    fn default() -> Self {
        Self {
            byteAuctionID: [0u8; 16],
            szSellorName: [0u8; 32],
            dwSellGoodsID: 0,
            dwSellActorID: 0,
            dwSellBaseMoney: 0,
            byteRebootMode: 0,
            bytePayMode: 0,
            byteSellMode: 0,
            wBuyLowestLevel: 0,
            wRiseMinRange: 0,
            byteThingBuff: [0u8; 97],
            dwSellLeftTime: 0,
            dwLastBuyerActorID: 0,
            dwLastBuyerPayment: 0,
            dwLastBuyerServerID: 0,
            szLastBuyerName: [0u8; 32],
        }
    }
}

/// SAuctionAddGoods_Get  (Common/DBStruct.h:4058)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionAddGoods_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SAuctionAddGoods_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SAuctionDelGoods_Set  (Common/DBStruct.h:4075)  size=16
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionDelGoods_Set {
    pub byteAuctionID: [u8; 16],
}

impl Default for SAuctionDelGoods_Set {
    fn default() -> Self {
        Self {
            byteAuctionID: [0u8; 16],
        }
    }
}

/// SAuctionDelGoods_Get  (Common/DBStruct.h:4086)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionDelGoods_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SAuctionDelGoods_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SAuctionUpdateGoods_Set  (Common/DBStruct.h:4102)  size=64
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionUpdateGoods_Set {
    pub byteAuctionID: [u8; 16],
    pub dwSellLeftTime: u32,
    pub dwLastBuyerActorID: u32,
    pub dwLastBuyerPayment: u32,
    pub dwLastBuyerServerID: u32,
    pub szLastBuyerName: [u8; 32],
}

impl Default for SAuctionUpdateGoods_Set {
    fn default() -> Self {
        Self {
            byteAuctionID: [0u8; 16],
            dwSellLeftTime: 0,
            dwLastBuyerActorID: 0,
            dwLastBuyerPayment: 0,
            dwLastBuyerServerID: 0,
            szLastBuyerName: [0u8; 32],
        }
    }
}

/// SAuctionUpdateGoods_Get  (Common/DBStruct.h:4118)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionUpdateGoods_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SAuctionUpdateGoods_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SAuctionGetGoods_Set  (Common/DBStruct.h:4134)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionGetGoods_Set {
    pub dwParam: u32,
}

impl Default for SAuctionGetGoods_Set {
    fn default() -> Self {
        Self {
            dwParam: 0,
        }
    }
}

/// SAuctionGetGoods_Get  (Common/DBStruct.h:4145)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SAuctionGetGoods_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub dwGoodsNum: u32,
}

impl Default for SAuctionGetGoods_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            dwGoodsNum: 0,
        }
    }
}

/// SConsortiaAddEnemy_Set  (Common/DBStruct.h:4167)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddEnemy_Set {
    pub lConsortiaID: i32,
    pub lEnemyConID: i32,
}

impl Default for SConsortiaAddEnemy_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lEnemyConID: 0,
        }
    }
}

/// SConsortiaAddEnemy_Get  (Common/DBStruct.h:4179)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddEnemy_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaAddEnemy_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaDelEnemy_Set  (Common/DBStruct.h:4196)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelEnemy_Set {
    pub lConsortiaID: i32,
    pub lEnemyConID: i32,
}

impl Default for SConsortiaDelEnemy_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lEnemyConID: 0,
        }
    }
}

/// SConsortiaDelEnemy_Get  (Common/DBStruct.h:4208)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelEnemy_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaDelEnemy_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaEnemyList_Set  (Common/DBStruct.h:4225)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaEnemyList_Set {
    pub lParam: i32,
}

impl Default for SConsortiaEnemyList_Set {
    fn default() -> Self {
        Self {
            lParam: 0,
        }
    }
}

/// SConsortiaEnemyList_Get  (Common/DBStruct.h:4236)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaEnemyList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaEnemyList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaEnemyList_GetSet  (Common/DBStruct.h:4250)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaEnemyList_GetSet {
    pub lConsortiaID: i32,
    pub lEnemyConID: i32,
}

impl Default for SConsortiaEnemyList_GetSet {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            lEnemyConID: 0,
        }
    }
}

/// SConsortiaAddBattleInfo_Set  (Common/DBStruct.h:4265)  size=33
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddBattleInfo_Set {
    pub lConsortiaBattleID: i32,
    pub lChallengeConsortiaID: i32,
    pub lAcceptedConsortiaID: i32,
    pub lStartTime: i32,
    pub nKillEnemeyNum: i32,
    pub nKilledNum: i32,
    pub nChalllengeScore: i32,
    pub nAcceptedScore: i32,
    pub nResult: u8,
}

impl Default for SConsortiaAddBattleInfo_Set {
    fn default() -> Self {
        Self {
            lConsortiaBattleID: 0,
            lChallengeConsortiaID: 0,
            lAcceptedConsortiaID: 0,
            lStartTime: 0,
            nKillEnemeyNum: 0,
            nKilledNum: 0,
            nChalllengeScore: 0,
            nAcceptedScore: 0,
            nResult: 0,
        }
    }
}

/// SConsortiaAddBattleInfo_Get  (Common/DBStruct.h:4283)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaAddBattleInfo_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lConsortiaBattleID: i32,
}

impl Default for SConsortiaAddBattleInfo_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lConsortiaBattleID: 0,
        }
    }
}

/// SConsortiaDelBattleInfo_Set  (Common/DBStruct.h:4302)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelBattleInfo_Set {
    pub lConsortiaBattleID: i32,
}

impl Default for SConsortiaDelBattleInfo_Set {
    fn default() -> Self {
        Self {
            lConsortiaBattleID: 0,
        }
    }
}

/// SConsortiaDelBattleInfo_Get  (Common/DBStruct.h:4313)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaDelBattleInfo_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaDelBattleInfo_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaBattleInfoList_Set  (Common/DBStruct.h:4330)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaBattleInfoList_Set {
    pub nBattleNum: i32,
}

impl Default for SConsortiaBattleInfoList_Set {
    fn default() -> Self {
        Self {
            nBattleNum: 0,
        }
    }
}

/// SConsortiaBattleInfoList_Get  (Common/DBStruct.h:4341)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaBattleInfoList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaBattleInfoList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaBattleInfoList_GetSet  (Common/DBStruct.h:4355)  size=33
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaBattleInfoList_GetSet {
    pub lConsortiaBattleID: i32,
    pub lChallengeConsortiaID: i32,
    pub lAcceptedConsortiaID: i32,
    pub lStartTime: i32,
    pub nKillEnemeyNum: i32,
    pub nKilledNum: i32,
    pub nChalllengeScore: i32,
    pub nAcceptedScore: i32,
    pub nResult: u8,
}

impl Default for SConsortiaBattleInfoList_GetSet {
    fn default() -> Self {
        Self {
            lConsortiaBattleID: 0,
            lChallengeConsortiaID: 0,
            lAcceptedConsortiaID: 0,
            lStartTime: 0,
            nKillEnemeyNum: 0,
            nKilledNum: 0,
            nChalllengeScore: 0,
            nAcceptedScore: 0,
            nResult: 0,
        }
    }
}

/// SResControlLoad_Set  (Common/DBStruct.h:4378)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlLoad_Set {
    pub dwParam: u32,
}

impl Default for SResControlLoad_Set {
    fn default() -> Self {
        Self {
            dwParam: 0,
        }
    }
}

/// SResControlLoad_Get  (Common/DBStruct.h:4389)  size=472
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlLoad_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nData: [u8; 340],
}

impl Default for SResControlLoad_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nData: [0u8; 340],
        }
    }
}

/// SResControlSave_Set  (Common/DBStruct.h:4408)  size=340
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlSave_Set {
    pub nData: [u8; 340],
}

impl Default for SResControlSave_Set {
    fn default() -> Self {
        Self {
            nData: [0u8; 340],
        }
    }
}

/// SResControlSave_Get  (Common/DBStruct.h:4419)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SResControlSave_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SResControlSave_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SNickNameInfoAdd_Set  (Common/DBStruct.h:4436)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoAdd_Set {
    pub lNickNameID: i32,
    pub nOwnedUserNum: i32,
}

impl Default for SNickNameInfoAdd_Set {
    fn default() -> Self {
        Self {
            lNickNameID: 0,
            nOwnedUserNum: 0,
        }
    }
}

/// SNickNameInfoAdd_Get  (Common/DBStruct.h:4448)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SNickNameInfoAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SNickNameInfoDel_Set  (Common/DBStruct.h:4465)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoDel_Set {
    pub lNickNameID: i32,
}

impl Default for SNickNameInfoDel_Set {
    fn default() -> Self {
        Self {
            lNickNameID: 0,
        }
    }
}

/// SNickNameInfoDel_Get  (Common/DBStruct.h:4475)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SNickNameInfoDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SNickNameInfoUpdate_Set  (Common/DBStruct.h:4491)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoUpdate_Set {
    pub lNickNameID: i32,
    pub nOwnedUserNum: i32,
}

impl Default for SNickNameInfoUpdate_Set {
    fn default() -> Self {
        Self {
            lNickNameID: 0,
            nOwnedUserNum: 0,
        }
    }
}

/// SNickNameInfoUpdate_Get  (Common/DBStruct.h:4502)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SNickNameInfoUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SNickNameInfoList_Set  (Common/DBStruct.h:4518)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoList_Set {
    pub lParam: i32,
}

impl Default for SNickNameInfoList_Set {
    fn default() -> Self {
        Self {
            lParam: 0,
        }
    }
}

/// SNickNameInfoList_Get  (Common/DBStruct.h:4529)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SNickNameInfoList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SNickNameInfoList_GetSet  (Common/DBStruct.h:4543)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SNickNameInfoList_GetSet {
    pub lNickNameID: i32,
    pub nOwnedUserNum: i32,
}

impl Default for SNickNameInfoList_GetSet {
    fn default() -> Self {
        Self {
            lNickNameID: 0,
            nOwnedUserNum: 0,
        }
    }
}

/// SActorNickNameInfoAdd_Set  (Common/DBStruct.h:4559)  size=1416
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfoAdd_Set {
    pub lActorID: i32,
    pub lCurNickNameID: i32,
    pub lNum: i32,
    pub lKnownNum: i32,
    pub BufData: [u8; 1400],
}

impl Default for SActorNickNameInfoAdd_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lCurNickNameID: 0,
            lNum: 0,
            lKnownNum: 0,
            BufData: [0u8; 1400],
        }
    }
}

/// SActorNickNameInfoAdd_Get  (Common/DBStruct.h:4581)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfoAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SActorNickNameInfoAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SActorNickNameInfoDel_Set  (Common/DBStruct.h:4598)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfoDel_Set {
    pub lActorID: i32,
}

impl Default for SActorNickNameInfoDel_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SActorNickNameInfoDel_Get  (Common/DBStruct.h:4608)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfoDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SActorNickNameInfoDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SActorNickNameInfoUpdate_Set  (Common/DBStruct.h:4624)  size=1416
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfoUpdate_Set {
    pub lActorID: i32,
    pub lCurNickNameID: i32,
    pub lNum: i32,
    pub lKnownNum: i32,
    pub BufData: [u8; 1400],
}

impl Default for SActorNickNameInfoUpdate_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lCurNickNameID: 0,
            lNum: 0,
            lKnownNum: 0,
            BufData: [0u8; 1400],
        }
    }
}

/// SActorNickNameInfoUpdate_Get  (Common/DBStruct.h:4638)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfoUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SActorNickNameInfoUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SActorNickNameInfo_Set  (Common/DBStruct.h:4654)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfo_Set {
    pub lActorID: i32,
}

impl Default for SActorNickNameInfo_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SActorNickNameInfo_Get  (Common/DBStruct.h:4665)  size=1544
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SActorNickNameInfo_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lCurNickNameID: i32,
    pub lNum: i32,
    pub lKnownNum: i32,
    pub BufData: [u8; 1400],
}

impl Default for SActorNickNameInfo_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lCurNickNameID: 0,
            lNum: 0,
            lKnownNum: 0,
            BufData: [0u8; 1400],
        }
    }
}

/// SCDKEYCheck_Set  (Common/DBStruct.h:4686)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCDKEYCheck_Set {
    pub lUserID: i32,
    pub lActorID: i32,
    pub lLevel: i32,
    pub szUserIP: [u8; 32],
    pub szUserMac: [u8; 32],
    pub szServName: [u8; 32],
    pub lType: i32,
    pub lParam: i32,
    pub szCDKEY: [u8; 16],
    pub lUsed: i32,
}

impl Default for SCDKEYCheck_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
            lLevel: 0,
            szUserIP: [0u8; 32],
            szUserMac: [0u8; 32],
            szServName: [0u8; 32],
            lType: 0,
            lParam: 0,
            szCDKEY: [0u8; 16],
            lUsed: 0,
        }
    }
}

/// SCDKEYCheck_Get  (Common/DBStruct.h:4708)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SCDKEYCheck_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lDBRetType: i32,
}

impl Default for SCDKEYCheck_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lDBRetType: 0,
        }
    }
}

/// SBrotherHoodAdd_Set  (Common/DBStruct.h:4727)  size=22
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodAdd_Set {
    pub szBrotherHoodName: [u8; 10],
    pub lBrotherHoodScore: i32,
    pub lBrotherHoodLevel: i32,
    pub lMasterID: i32,
}

impl Default for SBrotherHoodAdd_Set {
    fn default() -> Self {
        Self {
            szBrotherHoodName: [0u8; 10],
            lBrotherHoodScore: 0,
            lBrotherHoodLevel: 0,
            lMasterID: 0,
        }
    }
}

/// SBrotherHoodAdd_Get  (Common/DBStruct.h:4741)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lBrotherHoodId: i32,
}

impl Default for SBrotherHoodAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lBrotherHoodId: 0,
        }
    }
}

/// SBrotherHoodDelete_Set  (Common/DBStruct.h:4760)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodDelete_Set {
    pub lBrotherHoodId: i32,
}

impl Default for SBrotherHoodDelete_Set {
    fn default() -> Self {
        Self {
            lBrotherHoodId: 0,
        }
    }
}

/// SBrotherHoodDelete_Get  (Common/DBStruct.h:4771)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodDelete_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBrotherHoodDelete_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBrotherHoodGetList_Set  (Common/DBStruct.h:4788)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodGetList_Set {
    pub byDummy: u8,
}

impl Default for SBrotherHoodGetList_Set {
    fn default() -> Self {
        Self {
            byDummy: 0,
        }
    }
}

/// SBrotherHoodGetList_Get  (Common/DBStruct.h:4799)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SBrotherHoodGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SBrotherHoodGetList_GetSet  (Common/DBStruct.h:4813)  size=45
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodGetList_GetSet {
    pub lBrotherHoodID: i32,
    pub szBrotherHoodName: [u8; 10],
    pub lBrotherHoodScore: i32,
    pub lBrotherHoodLevel: i32,
    pub lMasterID: i32,
    pub cCampID: u8,
    pub szMasterName: [u8; 18],
}

impl Default for SBrotherHoodGetList_GetSet {
    fn default() -> Self {
        Self {
            lBrotherHoodID: 0,
            szBrotherHoodName: [0u8; 10],
            lBrotherHoodScore: 0,
            lBrotherHoodLevel: 0,
            lMasterID: 0,
            cCampID: 0,
            szMasterName: [0u8; 18],
        }
    }
}

/// SBrotherHoodAddMember_Set  (Common/DBStruct.h:4835)  size=45
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodAddMember_Set {
    pub lActorID: i32,
    pub lBrotherHoodID: i32,
    pub szNickName: [u8; 10],
    pub cRights: u8,
    pub lFriendValue: i32,
    pub szName: [u8; 18],
    pub lHeadPic: i32,
}

impl Default for SBrotherHoodAddMember_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lBrotherHoodID: 0,
            szNickName: [0u8; 10],
            cRights: 0,
            lFriendValue: 0,
            szName: [0u8; 18],
            lHeadPic: 0,
        }
    }
}

/// SBrotherHoodAddMember_Get  (Common/DBStruct.h:4853)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodAddMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBrotherHoodAddMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBrotherHoodDelMember_Set  (Common/DBStruct.h:4870)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodDelMember_Set {
    pub lActorID: i32,
}

impl Default for SBrotherHoodDelMember_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SBrotherHoodDelMember_Get  (Common/DBStruct.h:4881)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodDelMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBrotherHoodDelMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBrotherHoodGetMember_Set  (Common/DBStruct.h:4898)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodGetMember_Set {
    pub lBrotherHoodID: i32,
}

impl Default for SBrotherHoodGetMember_Set {
    fn default() -> Self {
        Self {
            lBrotherHoodID: 0,
        }
    }
}

/// SBrotherHoodGetMember_Get  (Common/DBStruct.h:4909)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodGetMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SBrotherHoodGetMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SBrotherHoodGetMember_GetSet  (Common/DBStruct.h:4923)  size=45
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodGetMember_GetSet {
    pub lActorID: i32,
    pub lBrotherHoodID: i32,
    pub szActorName: [u8; 18],
    pub szNickName: [u8; 10],
    pub cRights: u8,
    pub lFriendValue: i32,
    pub lHeadPic: i32,
}

impl Default for SBrotherHoodGetMember_GetSet {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lBrotherHoodID: 0,
            szActorName: [0u8; 18],
            szNickName: [0u8; 10],
            cRights: 0,
            lFriendValue: 0,
            lHeadPic: 0,
        }
    }
}

/// SBrotherHoodUpdate_Set  (Common/DBStruct.h:4945)  size=26
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodUpdate_Set {
    pub lBrotherHoodID: i32,
    pub szBrotherHoodName: [u8; 10],
    pub lBrotherHoodScore: i32,
    pub lBrotherHoodLevel: i32,
    pub lMasterID: i32,
}

impl Default for SBrotherHoodUpdate_Set {
    fn default() -> Self {
        Self {
            lBrotherHoodID: 0,
            szBrotherHoodName: [0u8; 10],
            lBrotherHoodScore: 0,
            lBrotherHoodLevel: 0,
            lMasterID: 0,
        }
    }
}

/// SBrotherHoodUpdate_Get  (Common/DBStruct.h:4959)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBrotherHoodUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBrotherHoodUpdateMem_Set  (Common/DBStruct.h:4976)  size=23
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodUpdateMem_Set {
    pub lActorID: i32,
    pub lBrotherHoodID: i32,
    pub szNickName: [u8; 10],
    pub cRights: u8,
    pub lFriendValue: i32,
}

impl Default for SBrotherHoodUpdateMem_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lBrotherHoodID: 0,
            szNickName: [0u8; 10],
            cRights: 0,
            lFriendValue: 0,
        }
    }
}

/// SBrotherHoodUpdateMem_Get  (Common/DBStruct.h:4991)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBrotherHoodUpdateMem_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBrotherHoodUpdateMem_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SInvestigate_Set  (Common/DBStruct.h:5009)  size=1324
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SInvestigate_Set {
    pub lActorID: i32,
    pub lInvestigateID: i32,
    pub lParam1: i32,
    pub lParam2: i32,
    pub lUserID: i32,
    pub lLevel: i32,
    pub BufData: [u8; 240],
    pub BufData_2: [u8; 280],
    pub lSubjectID_1: i32,
    pub szAnswer_1: [u8; 256],
    pub lSubjectID_2: i32,
    pub szAnswer_2: [u8; 256],
    pub lSubjectID_3: i32,
    pub szAnswer_3: [u8; 256],
}

impl Default for SInvestigate_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lInvestigateID: 0,
            lParam1: 0,
            lParam2: 0,
            lUserID: 0,
            lLevel: 0,
            BufData: [0u8; 240],
            BufData_2: [0u8; 280],
            lSubjectID_1: 0,
            szAnswer_1: [0u8; 256],
            lSubjectID_2: 0,
            szAnswer_2: [0u8; 256],
            lSubjectID_3: 0,
            szAnswer_3: [0u8; 256],
        }
    }
}

/// SInvestigate_Get  (Common/DBStruct.h:5044)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SInvestigate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SInvestigate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMasterGetList_Set  (Common/DBStruct.h:5061)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterGetList_Set {
    pub lActorID: i32,
}

impl Default for SMasterGetList_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SMasterGetList_Get  (Common/DBStruct.h:5072)  size=172
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub dwRegMasterTime: u32,
    pub szMasterDeclar: [u8; 32],
    pub lNum: i32,
}

impl Default for SMasterGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            dwRegMasterTime: 0,
            szMasterDeclar: [0u8; 32],
            lNum: 0,
        }
    }
}

/// SMasterGetList_GetSet  (Common/DBStruct.h:5088)  size=33
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterGetList_GetSet {
    pub lActorID: i32,
    pub szName: [u8; 18],
    pub byteFaceID: u8,
    pub byteDismissFlag: u8,
    pub dwContribution: u32,
    pub dwDismissTime: u32,
    pub lType: u8,
}

impl Default for SMasterGetList_GetSet {
    fn default() -> Self {
        Self {
            lActorID: 0,
            szName: [0u8; 18],
            byteFaceID: 0,
            byteDismissFlag: 0,
            dwContribution: 0,
            dwDismissTime: 0,
            lType: 0,
        }
    }
}

/// SMasterAdd_Set  (Common/DBStruct.h:5110)  size=18
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterAdd_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
    pub byteDismissFlag: u8,
    pub dwContribution: u32,
    pub dwDismissTime: u32,
    pub lType: u8,
}

impl Default for SMasterAdd_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
            byteDismissFlag: 0,
            dwContribution: 0,
            dwDismissTime: 0,
            lType: 0,
        }
    }
}

/// SMasterAdd_Get  (Common/DBStruct.h:5126)  size=152
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub szName: [u8; 18],
    pub lFaceID: u8,
    pub byLevel: u8,
}

impl Default for SMasterAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            szName: [0u8; 18],
            lFaceID: 0,
            byLevel: 0,
        }
    }
}

/// SMasterDelete_Set  (Common/DBStruct.h:5147)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterDelete_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
}

impl Default for SMasterDelete_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
        }
    }
}

/// SMasterDelete_Get  (Common/DBStruct.h:5159)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterDelete_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMasterDelete_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMasterUpdate_Set  (Common/DBStruct.h:5175)  size=18
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterUpdate_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
    pub byteDismissFlag: u8,
    pub dwContribution: u32,
    pub dwDismissTime: u32,
    pub lType: u8,
}

impl Default for SMasterUpdate_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
            byteDismissFlag: 0,
            dwContribution: 0,
            dwDismissTime: 0,
            lType: 0,
        }
    }
}

/// SMasterUpdate_Get  (Common/DBStruct.h:5191)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMasterUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SMasterReg_Set  (Common/DBStruct.h:5207)  size=40
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterReg_Set {
    pub lActorID: i32,
    pub dwRegMasterTime: u32,
    pub szMasterDeclar: [u8; 32],
}

impl Default for SMasterReg_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            dwRegMasterTime: 0,
            szMasterDeclar: [0u8; 32],
        }
    }
}

/// SMasterReg_Get  (Common/DBStruct.h:5220)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SMasterReg_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SMasterReg_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaRightsAdd_Set  (Common/DBStruct.h:5237)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsAdd_Set {
    pub lConsortiaID: i32,
    pub nPositionID: i32,
    pub nPermission: i32,
}

impl Default for SConsortiaRightsAdd_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nPositionID: 0,
            nPermission: 0,
        }
    }
}

/// SConsortiaRightsAdd_Get  (Common/DBStruct.h:5250)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaRightsAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaRightsDel_Set  (Common/DBStruct.h:5267)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsDel_Set {
    pub lConsortiaID: i32,
    pub nPositionID: i32,
}

impl Default for SConsortiaRightsDel_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nPositionID: 0,
        }
    }
}

/// SConsortiaRightsDel_Get  (Common/DBStruct.h:5279)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaRightsDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaRightsUpdate_Set  (Common/DBStruct.h:5296)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsUpdate_Set {
    pub lConsortiaID: i32,
    pub nPositionID: i32,
    pub nPermission: i32,
}

impl Default for SConsortiaRightsUpdate_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nPositionID: 0,
            nPermission: 0,
        }
    }
}

/// SConsortiaRightsUpdate_Get  (Common/DBStruct.h:5309)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaRightsUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaRightsList_Set  (Common/DBStruct.h:5327)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsList_Set {
    pub lParam: i32,
}

impl Default for SConsortiaRightsList_Set {
    fn default() -> Self {
        Self {
            lParam: 0,
        }
    }
}

/// SConsortiaRightsList_Get  (Common/DBStruct.h:5338)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaRightsList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaRightsList_GetSet  (Common/DBStruct.h:5352)  size=12
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaRightsList_GetSet {
    pub lConsortiaID: i32,
    pub nPositionID: i32,
    pub nPermission: i32,
}

impl Default for SConsortiaRightsList_GetSet {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nPositionID: 0,
            nPermission: 0,
        }
    }
}

/// SConsortiaNameAdd_Set  (Common/DBStruct.h:5368)  size=24
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameAdd_Set {
    pub lConsortiaID: i32,
    pub nNameID: i32,
    pub szName: [u8; 16],
}

impl Default for SConsortiaNameAdd_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nNameID: 0,
            szName: [0u8; 16],
        }
    }
}

/// SConsortiaNameAdd_Get  (Common/DBStruct.h:5380)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaNameAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaNameDel_Set  (Common/DBStruct.h:5397)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameDel_Set {
    pub lConsortiaID: i32,
    pub nNameID: i32,
}

impl Default for SConsortiaNameDel_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nNameID: 0,
        }
    }
}

/// SConsortiaNameDel_Get  (Common/DBStruct.h:5409)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaNameDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaNameUpdate_Set  (Common/DBStruct.h:5426)  size=24
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameUpdate_Set {
    pub lConsortiaID: i32,
    pub nNameID: i32,
    pub szName: [u8; 16],
}

impl Default for SConsortiaNameUpdate_Set {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nNameID: 0,
            szName: [0u8; 16],
        }
    }
}

/// SConsortiaNameUpdate_Get  (Common/DBStruct.h:5439)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaNameUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SConsortiaNameList_Set  (Common/DBStruct.h:5457)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameList_Set {
    pub lParam: i32,
}

impl Default for SConsortiaNameList_Set {
    fn default() -> Self {
        Self {
            lParam: 0,
        }
    }
}

/// SConsortiaNameList_Get  (Common/DBStruct.h:5468)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SConsortiaNameList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SConsortiaNameList_GetSet  (Common/DBStruct.h:5482)  size=24
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaNameList_GetSet {
    pub lConsortiaID: i32,
    pub nNameID: i32,
    pub szName: [u8; 16],
}

impl Default for SConsortiaNameList_GetSet {
    fn default() -> Self {
        Self {
            lConsortiaID: 0,
            nNameID: 0,
            szName: [0u8; 16],
        }
    }
}

/// SVIPServiceReq_Set  (Common/DBStruct.h:5499)  size=122
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SVIPServiceReq_Set {
    pub lVIPID: i32,
    pub lVIPStyle: i32,
    pub lVIPPurview: i32,
    pub lUserID: i32,
    pub lActorID: i32,
    pub lActorLevel: i32,
    pub szIPAddr: [u8; 16],
    pub szMacAddr: [u8; 18],
    pub szRegionName: [u8; 32],
    pub szServerName: [u8; 32],
}

impl Default for SVIPServiceReq_Set {
    fn default() -> Self {
        Self {
            lVIPID: 0,
            lVIPStyle: 0,
            lVIPPurview: 0,
            lUserID: 0,
            lActorID: 0,
            lActorLevel: 0,
            szIPAddr: [0u8; 16],
            szMacAddr: [0u8; 18],
            szRegionName: [0u8; 32],
            szServerName: [0u8; 32],
        }
    }
}

/// SVIPServiceReq_Get  (Common/DBStruct.h:5519)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SVIPServiceReq_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SVIPServiceReq_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SVIPServiceQueueReq_Set  (Common/DBStruct.h:5536)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SVIPServiceQueueReq_Set {
    pub lUserID: i32,
    pub lActorID: i32,
}

impl Default for SVIPServiceQueueReq_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
            lActorID: 0,
        }
    }
}

/// SVIPServiceQueueReq_Get  (Common/DBStruct.h:5548)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SVIPServiceQueueReq_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNums: i32,
}

impl Default for SVIPServiceQueueReq_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNums: 0,
        }
    }
}

/// SVIPServiceQueueReq_GetSet  (Common/DBStruct.h:5562)  size=44
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SVIPServiceQueueReq_GetSet {
    pub lVIPID: i32,
    pub nBeginTime: [u8; 20],
    pub nEndTime: [u8; 20],
}

impl Default for SVIPServiceQueueReq_GetSet {
    fn default() -> Self {
        Self {
            lVIPID: 0,
            nBeginTime: [0u8; 20],
            nEndTime: [0u8; 20],
        }
    }
}

/// SConsortiaIntroduce_Set  (Common/DBStruct.h:5582)  size=38
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaIntroduce_Set {
    pub lActorID: i32,
    pub lConsortiaID: i32,
    pub lTopConsortiaID: i32,
    pub lActivity: i32,
    pub lContribute: i32,
    pub szName: [u8; 18],
}

impl Default for SConsortiaIntroduce_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lConsortiaID: 0,
            lTopConsortiaID: 0,
            lActivity: 0,
            lContribute: 0,
            szName: [0u8; 18],
        }
    }
}

/// SConsortiaIntroduce_Get  (Common/DBStruct.h:5597)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsortiaIntroduce_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsortiaIntroduce_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SLogAdd_Set  (Common/DBStruct.h:5615)  size=1566
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogAdd_Set {
    pub lActorID: i32,
    pub nEventType: u8,
    pub nCount: u8,
    pub BufData: [u8; 1560],
}

impl Default for SLogAdd_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            nEventType: 0,
            nCount: 0,
            BufData: [0u8; 1560],
        }
    }
}

/// SLogAdd_Get  (Common/DBStruct.h:5639)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SLogAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SLogList_Set  (Common/DBStruct.h:5655)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogList_Set {
    pub lActorID: i32,
}

impl Default for SLogList_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SLogList_Get  (Common/DBStruct.h:5667)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SLogList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SLogList_GetSet  (Common/DBStruct.h:5681)  size=1562
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogList_GetSet {
    pub nEventType: u8,
    pub nCount: u8,
    pub BufData: [u8; 1560],
}

impl Default for SLogList_GetSet {
    fn default() -> Self {
        Self {
            nEventType: 0,
            nCount: 0,
            BufData: [0u8; 1560],
        }
    }
}

/// SRelationMsgOfflineAdd_Set  (Common/DBStruct.h:5709)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineAdd_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
    pub nMsgType: u8,
}

impl Default for SRelationMsgOfflineAdd_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
            nMsgType: 0,
        }
    }
}

/// SRelationMsgOfflineAdd_Get  (Common/DBStruct.h:5721)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SRelationMsgOfflineAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SRelationMsgOfflineDel_Set  (Common/DBStruct.h:5738)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineDel_Set {
    pub lActorID: i32,
    pub lRelationID: i32,
}

impl Default for SRelationMsgOfflineDel_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lRelationID: 0,
        }
    }
}

/// SRelationMsgOfflineDel_Get  (Common/DBStruct.h:5750)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineDel_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SRelationMsgOfflineDel_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SRelationMsgOfflineList_Set  (Common/DBStruct.h:5767)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineList_Set {
    pub lActorID: i32,
}

impl Default for SRelationMsgOfflineList_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SRelationMsgOfflineList_Get  (Common/DBStruct.h:5778)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SRelationMsgOfflineList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SRelationMsgOfflineList_GetSet  (Common/DBStruct.h:5792)  size=23
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SRelationMsgOfflineList_GetSet {
    pub lRelationID: i32,
    pub nMsgType: u8,
    pub szName: [u8; 18],
}

impl Default for SRelationMsgOfflineList_GetSet {
    fn default() -> Self {
        Self {
            lRelationID: 0,
            nMsgType: 0,
            szName: [0u8; 18],
        }
    }
}

/// SGetPoint_TW_Set  (Common/DBStruct.h:5807)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetPoint_TW_Set {
    pub lAccountID: i32,
}

impl Default for SGetPoint_TW_Set {
    fn default() -> Self {
        Self {
            lAccountID: 0,
        }
    }
}

/// SGetPoint_TW_Get  (Common/DBStruct.h:5818)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetPoint_TW_Get {
    pub lReturn: i32,
    pub lPointNum: i32,
}

impl Default for SGetPoint_TW_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            lPointNum: 0,
        }
    }
}

/// SPointConsume_TW_Set  (Common/DBStruct.h:5834)  size=76
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointConsume_TW_Set {
    pub lAccountID: i32,
    pub szOrderID: [u8; 34],
    pub lConsumePoint: i32,
    pub nAreaID: u8,
    pub nServerID: u8,
    pub lActorID: i32,
    pub szActorName: [u8; 16],
    pub lGoodID: i32,
    pub lGoodsNum: i32,
    pub lType: i32,
}

impl Default for SPointConsume_TW_Set {
    fn default() -> Self {
        Self {
            lAccountID: 0,
            szOrderID: [0u8; 34],
            lConsumePoint: 0,
            nAreaID: 0,
            nServerID: 0,
            lActorID: 0,
            szActorName: [0u8; 16],
            lGoodID: 0,
            lGoodsNum: 0,
            lType: 0,
        }
    }
}

/// SPointConsume_TW_Get  (Common/DBStruct.h:5854)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointConsume_TW_Get {
    pub lReturn: i32,
    pub lLeftPointNum: i32,
}

impl Default for SPointConsume_TW_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            lLeftPointNum: 0,
        }
    }
}

/// SConsumePointLog_Set  (Common/DBStruct.h:5873)  size=77
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsumePointLog_Set {
    pub lAccountID: i32,
    pub szOrderID: [u8; 34],
    pub lConsumePoint: i32,
    pub nAreaID: u8,
    pub nServerID: u8,
    pub lType: i32,
    pub lActorID: i32,
    pub lGoodID: i32,
    pub lGoodsNum: i32,
    pub nStatus: u8,
    pub szIP: [u8; 16],
}

impl Default for SConsumePointLog_Set {
    fn default() -> Self {
        Self {
            lAccountID: 0,
            szOrderID: [0u8; 34],
            lConsumePoint: 0,
            nAreaID: 0,
            nServerID: 0,
            lType: 0,
            lActorID: 0,
            lGoodID: 0,
            lGoodsNum: 0,
            nStatus: 0,
            szIP: [0u8; 16],
        }
    }
}

/// SConsumePointLog_Get  (Common/DBStruct.h:5894)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsumePointLog_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsumePointLog_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SLogOutUnLock_TW_Set  (Common/DBStruct.h:5910)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogOutUnLock_TW_Set {
    pub lUserID: i32,
}

impl Default for SLogOutUnLock_TW_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
        }
    }
}

/// SLogOutUnLock_TW_Get  (Common/DBStruct.h:5921)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogOutUnLock_TW_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SLogOutUnLock_TW_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBattleTeamAdd_Set  (Common/DBStruct.h:5940)  size=36
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamAdd_Set {
    pub szBattleTeamName: [u8; 32],
    pub lLeaderID: i32,
}

impl Default for SBattleTeamAdd_Set {
    fn default() -> Self {
        Self {
            szBattleTeamName: [0u8; 32],
            lLeaderID: 0,
        }
    }
}

/// SBattleTeamAdd_Get  (Common/DBStruct.h:5952)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lBattleTeamId: i32,
}

impl Default for SBattleTeamAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lBattleTeamId: 0,
        }
    }
}

/// SBattleTeamDelete_Set  (Common/DBStruct.h:5971)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamDelete_Set {
    pub lBattleTeamId: i32,
}

impl Default for SBattleTeamDelete_Set {
    fn default() -> Self {
        Self {
            lBattleTeamId: 0,
        }
    }
}

/// SBattleTeamDelete_Get  (Common/DBStruct.h:5982)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamDelete_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBattleTeamDelete_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBattleTeamGetList_Set  (Common/DBStruct.h:5999)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGetList_Set {
    pub byDummy: u8,
}

impl Default for SBattleTeamGetList_Set {
    fn default() -> Self {
        Self {
            byDummy: 0,
        }
    }
}

/// SBattleTeamGetList_Get  (Common/DBStruct.h:6010)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGetList_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SBattleTeamGetList_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SBattleTeamGetList_GetSet  (Common/DBStruct.h:6024)  size=72
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGetList_GetSet {
    pub lBattleTeamID: i32,
    pub szBattleTeamName: [u8; 32],
    pub lintegral: i32,
    pub lKillActorNum: i32,
    pub lDistCastleNum: i32,
    pub bIsRun: u8,
    pub lLeaderID: i32,
    pub cCampID: u8,
    pub szLeaderName: [u8; 18],
}

impl Default for SBattleTeamGetList_GetSet {
    fn default() -> Self {
        Self {
            lBattleTeamID: 0,
            szBattleTeamName: [0u8; 32],
            lintegral: 0,
            lKillActorNum: 0,
            lDistCastleNum: 0,
            bIsRun: 0,
            lLeaderID: 0,
            cCampID: 0,
            szLeaderName: [0u8; 18],
        }
    }
}

/// SBattleTeamAddMember_Set  (Common/DBStruct.h:6051)  size=34
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamAddMember_Set {
    pub lActorID: i32,
    pub lBattleTeamID: i32,
    pub szName: [u8; 18],
    pub lExpLevel: i32,
    pub lHeadPic: i32,
}

impl Default for SBattleTeamAddMember_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lBattleTeamID: 0,
            szName: [0u8; 18],
            lExpLevel: 0,
            lHeadPic: 0,
        }
    }
}

/// SBattleTeamAddMember_Get  (Common/DBStruct.h:6067)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamAddMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBattleTeamAddMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBattleTeamDelMember_Set  (Common/DBStruct.h:6084)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamDelMember_Set {
    pub lActorID: i32,
}

impl Default for SBattleTeamDelMember_Set {
    fn default() -> Self {
        Self {
            lActorID: 0,
        }
    }
}

/// SBattleTeamDelMember_Get  (Common/DBStruct.h:6095)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamDelMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBattleTeamDelMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBattleTeamGetMember_Set  (Common/DBStruct.h:6112)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGetMember_Set {
    pub lBattleTeamID: i32,
}

impl Default for SBattleTeamGetMember_Set {
    fn default() -> Self {
        Self {
            lBattleTeamID: 0,
        }
    }
}

/// SBattleTeamGetMember_Get  (Common/DBStruct.h:6123)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGetMember_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SBattleTeamGetMember_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SBattleTeamGetMember_GetSet  (Common/DBStruct.h:6137)  size=34
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGetMember_GetSet {
    pub lActorID: i32,
    pub lBattleTeamID: i32,
    pub szActorName: [u8; 18],
    pub lExpLevel: i32,
    pub lHeadPic: i32,
}

impl Default for SBattleTeamGetMember_GetSet {
    fn default() -> Self {
        Self {
            lActorID: 0,
            lBattleTeamID: 0,
            szActorName: [0u8; 18],
            lExpLevel: 0,
            lHeadPic: 0,
        }
    }
}

/// SBattleTeamUpdate_Set  (Common/DBStruct.h:6157)  size=9
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamUpdate_Set {
    pub lBattleTeamID: i32,
    pub lLeaderID: i32,
    pub bIsRun: u8,
}

impl Default for SBattleTeamUpdate_Set {
    fn default() -> Self {
        Self {
            lBattleTeamID: 0,
            lLeaderID: 0,
            bIsRun: 0,
        }
    }
}

/// SBattleTeamUpdate_Get  (Common/DBStruct.h:6170)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBattleTeamUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBattleTeamGameUpdate_Set  (Common/DBStruct.h:6188)  size=16
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGameUpdate_Set {
    pub lBattleTeamID: i32,
    pub lintegral: i32,
    pub lKillActorNum: i32,
    pub lDistCastleNum: i32,
}

impl Default for SBattleTeamGameUpdate_Set {
    fn default() -> Self {
        Self {
            lBattleTeamID: 0,
            lintegral: 0,
            lKillActorNum: 0,
            lDistCastleNum: 0,
        }
    }
}

/// SBattleTeamGameUpdate_Get  (Common/DBStruct.h:6202)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGameUpdate_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBattleTeamGameUpdate_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SBattleTeamGameLogAdd_Set  (Common/DBStruct.h:6218)  size=25
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGameLogAdd_Set {
    pub lRed_BTID: i32,
    pub lBlue_BTID: i32,
    pub lRed_KANum: i32,
    pub lRed_DCNum: i32,
    pub lBlue_KANum: i32,
    pub lBlue_DCNum: i32,
    pub bWiner: u8,
}

impl Default for SBattleTeamGameLogAdd_Set {
    fn default() -> Self {
        Self {
            lRed_BTID: 0,
            lBlue_BTID: 0,
            lRed_KANum: 0,
            lRed_DCNum: 0,
            lBlue_KANum: 0,
            lBlue_DCNum: 0,
            bWiner: 0,
        }
    }
}

/// SBattleTeamGameLogAdd_Get  (Common/DBStruct.h:6236)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SBattleTeamGameLogAdd_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SBattleTeamGameLogAdd_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SGetPoint_JAP_Set  (Common/DBStruct.h:6250)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetPoint_JAP_Set {
    pub lAccountID: i32,
}

impl Default for SGetPoint_JAP_Set {
    fn default() -> Self {
        Self {
            lAccountID: 0,
        }
    }
}

/// SGetPoint_JAP_Get  (Common/DBStruct.h:6261)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SGetPoint_JAP_Get {
    pub lReturn: i32,
    pub lPointNum: i32,
}

impl Default for SGetPoint_JAP_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            lPointNum: 0,
        }
    }
}

/// SPointConsume_JAP_Set  (Common/DBStruct.h:6277)  size=76
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointConsume_JAP_Set {
    pub lAccountID: i32,
    pub szOrderID: [u8; 34],
    pub lConsumePoint: i32,
    pub nAreaID: u8,
    pub nServerID: u8,
    pub lActorID: i32,
    pub szActorName: [u8; 16],
    pub lGoodID: i32,
    pub lGoodsNum: i32,
    pub lType: i32,
}

impl Default for SPointConsume_JAP_Set {
    fn default() -> Self {
        Self {
            lAccountID: 0,
            szOrderID: [0u8; 34],
            lConsumePoint: 0,
            nAreaID: 0,
            nServerID: 0,
            lActorID: 0,
            szActorName: [0u8; 16],
            lGoodID: 0,
            lGoodsNum: 0,
            lType: 0,
        }
    }
}

/// SPointConsume_JAP_Get  (Common/DBStruct.h:6297)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SPointConsume_JAP_Get {
    pub lReturn: i32,
    pub lLeftPointNum: i32,
}

impl Default for SPointConsume_JAP_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            lLeftPointNum: 0,
        }
    }
}

/// SConsumePointLog_JAP_Set  (Common/DBStruct.h:6316)  size=77
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsumePointLog_JAP_Set {
    pub lAccountID: i32,
    pub szOrderID: [u8; 34],
    pub lConsumePoint: i32,
    pub nAreaID: u8,
    pub nServerID: u8,
    pub lType: i32,
    pub lActorID: i32,
    pub lGoodID: i32,
    pub lGoodsNum: i32,
    pub nStatus: u8,
    pub szIP: [u8; 16],
}

impl Default for SConsumePointLog_JAP_Set {
    fn default() -> Self {
        Self {
            lAccountID: 0,
            szOrderID: [0u8; 34],
            lConsumePoint: 0,
            nAreaID: 0,
            nServerID: 0,
            lType: 0,
            lActorID: 0,
            lGoodID: 0,
            lGoodsNum: 0,
            nStatus: 0,
            szIP: [0u8; 16],
        }
    }
}

/// SConsumePointLog_JAP_Get  (Common/DBStruct.h:6337)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SConsumePointLog_JAP_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SConsumePointLog_JAP_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SLogOutUnLock_JAP_Set  (Common/DBStruct.h:6353)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogOutUnLock_JAP_Set {
    pub lUserID: i32,
}

impl Default for SLogOutUnLock_JAP_Set {
    fn default() -> Self {
        Self {
            lUserID: 0,
        }
    }
}

/// SLogOutUnLock_JAP_Get  (Common/DBStruct.h:6364)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SLogOutUnLock_JAP_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SLogOutUnLock_JAP_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqHouseLoadIndexNew_Set  (Common/DBStruct.h:6383)  size=4
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadIndexNew_Set {
    pub nPrimaryKey: u32,
}

impl Default for SReqHouseLoadIndexNew_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
        }
    }
}

/// SReqHouseLoadIndexNew_Get  (Common/DBStruct.h:6394)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadIndexNew_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SReqHouseLoadIndexNew_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SReqHouseLoadIndexNew_GetSet  (Common/DBStruct.h:6408)  size=60
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadIndexNew_GetSet {
    pub nPrimaryKey: u32,
    pub nParkKey: u32,
    pub nHouseKey: u16,
    pub nStatusKey: u16,
    pub nActorID: u32,
    pub szHouseName: [u8; 32],
    pub nLevel: u16,
    pub nIntegral: u32,
    pub nLastVisit: i32,
    pub nSexID: u16,
}

impl Default for SReqHouseLoadIndexNew_GetSet {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nParkKey: 0,
            nHouseKey: 0,
            nStatusKey: 0,
            nActorID: 0,
            szHouseName: [0u8; 32],
            nLevel: 0,
            nIntegral: 0,
            nLastVisit: 0,
            nSexID: 0,
        }
    }
}

/// SReqHouseLoadActorDataNew_Set  (Common/DBStruct.h:6435)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadActorDataNew_Set {
    pub nPrimaryKey: u32,
    pub nActorID: i32,
}

impl Default for SReqHouseLoadActorDataNew_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nActorID: 0,
        }
    }
}

/// SReqHouseLoadActorDataNew_Get  (Common/DBStruct.h:6447)  size=3794
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseLoadActorDataNew_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nPrimaryKey: u32,
    pub nParkKey: u32,
    pub nHouseKey: u16,
    pub nStatusKey: u16,
    pub nActorID: u32,
    pub szHouseName: [u8; 32],
    pub nLevel: u16,
    pub nIntegral: u32,
    pub nLastVisit: i32,
    pub nSexID: u16,
    pub nData: [u8; 3584],
    pub nActorName: [u8; 18],
}

impl Default for SReqHouseLoadActorDataNew_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nPrimaryKey: 0,
            nParkKey: 0,
            nHouseKey: 0,
            nStatusKey: 0,
            nActorID: 0,
            szHouseName: [0u8; 32],
            nLevel: 0,
            nIntegral: 0,
            nLastVisit: 0,
            nSexID: 0,
            nData: [0u8; 3584],
            nActorName: [0u8; 18],
        }
    }
}

/// SReqHouseUpdatePropNew_Set  (Common/DBStruct.h:6481)  size=62
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdatePropNew_Set {
    pub nPrimaryKey: u32,
    pub nAttchNum: i32,
    pub nActorID: u32,
    pub nParkKey: u32,
    pub nHouseKey: u16,
    pub nStatusKey: u16,
    pub nLevel: u16,
    pub nIntegral: u32,
    pub nLastVisit: i32,
    pub szHouseName: [u8; 32],
}

impl Default for SReqHouseUpdatePropNew_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nAttchNum: 0,
            nActorID: 0,
            nParkKey: 0,
            nHouseKey: 0,
            nStatusKey: 0,
            nLevel: 0,
            nIntegral: 0,
            nLastVisit: 0,
            szHouseName: [0u8; 32],
        }
    }
}

/// SReqHouseUpdatePropNew_Get  (Common/DBStruct.h:6503)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdatePropNew_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqHouseUpdatePropNew_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqHouseUpdateDataNew_Set  (Common/DBStruct.h:6519)  size=3592
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdateDataNew_Set {
    pub nPrimaryKey: u32,
    pub nAttchNum: i32,
    pub nData: [u8; 3584],
}

impl Default for SReqHouseUpdateDataNew_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            nAttchNum: 0,
            nData: [0u8; 3584],
        }
    }
}

/// SReqHouseUpdateDataNew_Get  (Common/DBStruct.h:6532)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseUpdateDataNew_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqHouseUpdateDataNew_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqHouseAddNewDataNew_Set  (Common/DBStruct.h:6549)  size=14
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseAddNewDataNew_Set {
    pub nActorID: u32,
    pub nHouseKey: u16,
    pub nPayPrice: i32,
    pub nFormat: i32,
}

impl Default for SReqHouseAddNewDataNew_Set {
    fn default() -> Self {
        Self {
            nActorID: 0,
            nHouseKey: 0,
            nPayPrice: 0,
            nFormat: 0,
        }
    }
}

/// SReqHouseAddNewDataNew_Get  (Common/DBStruct.h:6563)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseAddNewDataNew_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub nPrimaryKey: u32,
}

impl Default for SReqHouseAddNewDataNew_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            nPrimaryKey: 0,
        }
    }
}

/// SReqHouseDestoryDataNew_Set  (Common/DBStruct.h:6583)  size=8
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseDestoryDataNew_Set {
    pub nPrimaryKey: u32,
    pub lActorID: i32,
}

impl Default for SReqHouseDestoryDataNew_Set {
    fn default() -> Self {
        Self {
            nPrimaryKey: 0,
            lActorID: 0,
        }
    }
}

/// SReqHouseDestoryDataNew_Get  (Common/DBStruct.h:6595)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqHouseDestoryDataNew_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqHouseDestoryDataNew_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// SReqChatInfoStore_Set  (Common/DBStruct.h:6617)  size=2012
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqChatInfoStore_Set {
    pub lGameWorld: i16,
    pub lAccountId: i32,
    pub lActorId: i32,
    pub lNum: i16,
    pub ChatInfoBuf: [u8; 2000],
}

impl Default for SReqChatInfoStore_Set {
    fn default() -> Self {
        Self {
            lGameWorld: 0,
            lAccountId: 0,
            lActorId: 0,
            lNum: 0,
            ChatInfoBuf: [0u8; 2000],
        }
    }
}

/// SReqChatInfoStore_Get  (Common/DBStruct.h:6632)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SReqChatInfoStore_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SReqChatInfoStore_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

/// _SChatInfo  (Common/DBStruct.h:6644)  size=159
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct _SChatInfo {
    pub lChatType: u8,
    pub lObjId: i32,
    pub szReceiver: [u8; 16],
    pub lReserveTime: i32,
    pub lMapID: i16,
    pub lLocX: i16,
    pub lLocY: i16,
    pub szChat: [u8; 128],
}

impl Default for _SChatInfo {
    fn default() -> Self {
        Self {
            lChatType: 0,
            lObjId: 0,
            szReceiver: [0u8; 16],
            lReserveTime: 0,
            lMapID: 0,
            lLocX: 0,
            lLocY: 0,
            szChat: [0u8; 128],
        }
    }
}

/// SSelectStatisticsEx_Set  (Common/DBStruct.h:6666)  size=1
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SSelectStatisticsEx_Set {
    pub nRankType: u8,
}

impl Default for SSelectStatisticsEx_Set {
    fn default() -> Self {
        Self {
            nRankType: 0,
        }
    }
}

/// SSelectStatisticsEx_Get  (Common/DBStruct.h:6677)  size=136
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SSelectStatisticsEx_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
    pub lNum: i32,
}

impl Default for SSelectStatisticsEx_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
            lNum: 0,
        }
    }
}

/// SSelectStatisticsEx_GetSet  (Common/DBStruct.h:6690)  size=151
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SSelectStatisticsEx_GetSet {
    pub nRankType: u8,
    pub lKey: i32,
    pub lIndex: i16,
    pub lValue1: i32,
    pub lValue2: i32,
    pub lValue3: i32,
    pub lValue4: i32,
    pub szAttInf: [u8; 128],
}

impl Default for SSelectStatisticsEx_GetSet {
    fn default() -> Self {
        Self {
            nRankType: 0,
            lKey: 0,
            lIndex: 0,
            lValue1: 0,
            lValue2: 0,
            lValue3: 0,
            lValue4: 0,
            szAttInf: [0u8; 128],
        }
    }
}

/// SUpdateStatisticsEx_Set  (Common/DBStruct.h:6713)  size=3905
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SUpdateStatisticsEx_Set {
    pub nRankType: u8,
    pub lNum: i32,
    pub RankBuf: [u8; 3900],
}

impl Default for SUpdateStatisticsEx_Set {
    fn default() -> Self {
        Self {
            nRankType: 0,
            lNum: 0,
            RankBuf: [0u8; 3900],
        }
    }
}

/// SUpdateStatisticsEx_Get  (Common/DBStruct.h:6725)  size=132
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct SUpdateStatisticsEx_Get {
    pub lReturn: i32,
    pub szDes: [u8; 128],
}

impl Default for SUpdateStatisticsEx_Get {
    fn default() -> Self {
        Self {
            lReturn: 0,
            szDes: [0u8; 128],
        }
    }
}

// ===== 编译期布局断言：错一个字节即编译失败 =====
const _: () = assert!(core::mem::size_of::<SCenterDBLogin_Set>() == 159, "SCenterDBLogin_Set size");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, lQQFlag) == 0, "SCenterDBLogin_Set.lQQFlag offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, szUserName) == 1, "SCenterDBLogin_Set.szUserName offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, szPassword) == 34, "SCenterDBLogin_Set.szPassword offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, szAreaWorld) == 75, "SCenterDBLogin_Set.szAreaWorld offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, szGameWorld) == 107, "SCenterDBLogin_Set.szGameWorld offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, szIP) == 123, "SCenterDBLogin_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Set, szSerialNO) == 139, "SCenterDBLogin_Set.szSerialNO offset");
const _: () = assert!(core::mem::size_of::<SCenterDBLogin_Get>() == 503, "SCenterDBLogin_Get size");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, lReturn) == 0, "SCenterDBLogin_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, szDes) == 4, "SCenterDBLogin_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, lToTXZ) == 132, "SCenterDBLogin_Get.lToTXZ offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, lUserID) == 133, "SCenterDBLogin_Get.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, UserName) == 137, "SCenterDBLogin_Get.UserName offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, QQ) == 170, "SCenterDBLogin_Get.QQ offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, szPermitPwd) == 202, "SCenterDBLogin_Get.szPermitPwd offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, szSureCode) == 243, "SCenterDBLogin_Get.szSureCode offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, szIP) == 284, "SCenterDBLogin_Get.szIP offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, RegTime) == 300, "SCenterDBLogin_Get.RegTime offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, IsSafeFlag) == 320, "SCenterDBLogin_Get.IsSafeFlag offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, MediaID) == 321, "SCenterDBLogin_Get.MediaID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, MediaAdID) == 325, "SCenterDBLogin_Get.MediaAdID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, UserStatus) == 329, "SCenterDBLogin_Get.UserStatus offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, lUserMatrix) == 333, "SCenterDBLogin_Get.lUserMatrix offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, lIsStealFind) == 334, "SCenterDBLogin_Get.lIsStealFind offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, StealFindTime) == 335, "SCenterDBLogin_Get.StealFindTime offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, ActTXZTime) == 355, "SCenterDBLogin_Get.ActTXZTime offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBLogin_Get, ReserveBuff) == 375, "SCenterDBLogin_Get.ReserveBuff offset");
const _: () = assert!(core::mem::size_of::<SCenterUserAreaAdd_Set>() == 212, "SCenterUserAreaAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, lUserID) == 0, "SCenterUserAreaAdd_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, UserName) == 4, "SCenterUserAreaAdd_Set.UserName offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, QQ) == 37, "SCenterUserAreaAdd_Set.QQ offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, szPermitPwd) == 69, "SCenterUserAreaAdd_Set.szPermitPwd offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, szSureCode) == 110, "SCenterUserAreaAdd_Set.szSureCode offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, szIP) == 151, "SCenterUserAreaAdd_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, RegTime) == 167, "SCenterUserAreaAdd_Set.RegTime offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, IsSafeFlag) == 187, "SCenterUserAreaAdd_Set.IsSafeFlag offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, Birthday) == 188, "SCenterUserAreaAdd_Set.Birthday offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, Sex) == 199, "SCenterUserAreaAdd_Set.Sex offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, MediaID) == 200, "SCenterUserAreaAdd_Set.MediaID offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, MediaAdID) == 204, "SCenterUserAreaAdd_Set.MediaAdID offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Set, UserStatus) == 208, "SCenterUserAreaAdd_Set.UserStatus offset");
const _: () = assert!(core::mem::size_of::<SCenterUserAreaAdd_Get>() == 136, "SCenterUserAreaAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Get, lReturn) == 0, "SCenterUserAreaAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Get, szDes) == 4, "SCenterUserAreaAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SCenterUserAreaAdd_Get, lUserID) == 132, "SCenterUserAreaAdd_Get.lUserID offset");
const _: () = assert!(core::mem::size_of::<SCenterDBSuperCard_Set>() == 139, "SCenterDBSuperCard_Set size");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, lUserID) == 0, "SCenterDBSuperCard_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, lPos_1) == 4, "SCenterDBSuperCard_Set.lPos_1 offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, szValue_1) == 8, "SCenterDBSuperCard_Set.szValue_1 offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, lPos_2) == 49, "SCenterDBSuperCard_Set.lPos_2 offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, szValue_2) == 53, "SCenterDBSuperCard_Set.szValue_2 offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, lPos_3) == 94, "SCenterDBSuperCard_Set.lPos_3 offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Set, szValue_3) == 98, "SCenterDBSuperCard_Set.szValue_3 offset");
const _: () = assert!(core::mem::size_of::<SCenterDBSuperCard_Get>() == 132, "SCenterDBSuperCard_Get size");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Get, lReturn) == 0, "SCenterDBSuperCard_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBSuperCard_Get, szDes) == 4, "SCenterDBSuperCard_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SCenterDBGetSecPsw_Set>() == 4, "SCenterDBGetSecPsw_Set size");
const _: () = assert!(core::mem::offset_of!(SCenterDBGetSecPsw_Set, lUserID) == 0, "SCenterDBGetSecPsw_Set.lUserID offset");
const _: () = assert!(core::mem::size_of::<SCenterDBGetSecPsw_Get>() == 173, "SCenterDBGetSecPsw_Get size");
const _: () = assert!(core::mem::offset_of!(SCenterDBGetSecPsw_Get, lReturn) == 0, "SCenterDBGetSecPsw_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBGetSecPsw_Get, szDes) == 4, "SCenterDBGetSecPsw_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBGetSecPsw_Get, szSecPsw) == 132, "SCenterDBGetSecPsw_Get.szSecPsw offset");
const _: () = assert!(core::mem::size_of::<SCenterDBCreateActor_Set>() == 163, "SCenterDBCreateActor_Set size");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, lUserID) == 0, "SCenterDBCreateActor_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, szName) == 4, "SCenterDBCreateActor_Set.szName offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, lSex) == 22, "SCenterDBCreateActor_Set.lSex offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, lCampID) == 23, "SCenterDBCreateActor_Set.lCampID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, lFaceID) == 24, "SCenterDBCreateActor_Set.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, lHairStyle) == 25, "SCenterDBCreateActor_Set.lHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, lServerID) == 26, "SCenterDBCreateActor_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, AppearRes) == 27, "SCenterDBCreateActor_Set.AppearRes offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, OtherBuff) == 115, "SCenterDBCreateActor_Set.OtherBuff offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, szIP) == 131, "SCenterDBCreateActor_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Set, szGameWorld) == 147, "SCenterDBCreateActor_Set.szGameWorld offset");
const _: () = assert!(core::mem::size_of::<SCenterDBCreateActor_Get>() == 136, "SCenterDBCreateActor_Get size");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Get, lReturn) == 0, "SCenterDBCreateActor_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Get, szDes) == 4, "SCenterDBCreateActor_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SCenterDBCreateActor_Get, lActorID) == 132, "SCenterDBCreateActor_Get.lActorID offset");
const _: () = assert!(core::mem::size_of::<SAreaDBLogin_Set>() == 319, "SAreaDBLogin_Set size");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, lQQFlag) == 0, "SAreaDBLogin_Set.lQQFlag offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szUserName) == 1, "SAreaDBLogin_Set.szUserName offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szPassword) == 34, "SAreaDBLogin_Set.szPassword offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szAreaWorld) == 75, "SAreaDBLogin_Set.szAreaWorld offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szGameWorld) == 107, "SAreaDBLogin_Set.szGameWorld offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szIP) == 123, "SAreaDBLogin_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szSerialNO) == 139, "SAreaDBLogin_Set.szSerialNO offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szBuffHardDisk) == 159, "SAreaDBLogin_Set.szBuffHardDisk offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szBuffBios) == 223, "SAreaDBLogin_Set.szBuffBios offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Set, szBuffCpu) == 287, "SAreaDBLogin_Set.szBuffCpu offset");
const _: () = assert!(core::mem::size_of::<SAreaDBLogin_Get>() == 565, "SAreaDBLogin_Get size");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lReturn) == 0, "SAreaDBLogin_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, szDes) == 4, "SAreaDBLogin_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lToCenterDB) == 132, "SAreaDBLogin_Get.lToCenterDB offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lUserID) == 133, "SAreaDBLogin_Get.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lUserType) == 137, "SAreaDBLogin_Get.lUserType offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, szSecPsw) == 141, "SAreaDBLogin_Get.szSecPsw offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lPPFlag) == 182, "SAreaDBLogin_Get.lPPFlag offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lSuperKard) == 186, "SAreaDBLogin_Get.lSuperKard offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lPromptFlag) == 190, "SAreaDBLogin_Get.lPromptFlag offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lPromptMsg) == 194, "SAreaDBLogin_Get.lPromptMsg offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lConfigVIP) == 450, "SAreaDBLogin_Get.lConfigVIP offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, lMediaID) == 454, "SAreaDBLogin_Get.lMediaID offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, QQ) == 458, "SAreaDBLogin_Get.QQ offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, szUserName) == 490, "SAreaDBLogin_Get.szUserName offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, szActorPsw) == 522, "SAreaDBLogin_Get.szActorPsw offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, byNewUser) == 563, "SAreaDBLogin_Get.byNewUser offset");
const _: () = assert!(core::mem::offset_of!(SAreaDBLogin_Get, byHasPID) == 564, "SAreaDBLogin_Get.byHasPID offset");
const _: () = assert!(core::mem::size_of::<SAreaUserAdd_Set>() == 370, "SAreaUserAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, lUserID) == 0, "SAreaUserAdd_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, UserName) == 4, "SAreaUserAdd_Set.UserName offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, QQ) == 37, "SAreaUserAdd_Set.QQ offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, szPermitPwd) == 69, "SAreaUserAdd_Set.szPermitPwd offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, szSureCode) == 110, "SAreaUserAdd_Set.szSureCode offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, szIP) == 151, "SAreaUserAdd_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, RegTime) == 167, "SAreaUserAdd_Set.RegTime offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, IsSafeFlag) == 187, "SAreaUserAdd_Set.IsSafeFlag offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, MediaID) == 188, "SAreaUserAdd_Set.MediaID offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, MediaAdID) == 192, "SAreaUserAdd_Set.MediaAdID offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, UserStatus) == 196, "SAreaUserAdd_Set.UserStatus offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, lUserMatrix) == 200, "SAreaUserAdd_Set.lUserMatrix offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, lIsStealFind) == 201, "SAreaUserAdd_Set.lIsStealFind offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, StealFindTime) == 202, "SAreaUserAdd_Set.StealFindTime offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, ActTXZTime) == 222, "SAreaUserAdd_Set.ActTXZTime offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Set, ReserveBuff) == 242, "SAreaUserAdd_Set.ReserveBuff offset");
const _: () = assert!(core::mem::size_of::<SAreaUserAdd_Get>() == 136, "SAreaUserAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Get, lReturn) == 0, "SAreaUserAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Get, szDes) == 4, "SAreaUserAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SAreaUserAdd_Get, lUserID) == 132, "SAreaUserAdd_Get.lUserID offset");
const _: () = assert!(core::mem::size_of::<SActorGet_Set>() == 4, "SActorGet_Set size");
const _: () = assert!(core::mem::offset_of!(SActorGet_Set, lUserID) == 0, "SActorGet_Set.lUserID offset");
const _: () = assert!(core::mem::size_of::<SActorGet_Get>() == 136, "SActorGet_Get size");
const _: () = assert!(core::mem::offset_of!(SActorGet_Get, lReturn) == 0, "SActorGet_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_Get, szDes) == 4, "SActorGet_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_Get, lActorNum) == 132, "SActorGet_Get.lActorNum offset");
const _: () = assert!(core::mem::size_of::<SActorGet_GetSet>() == 139, "SActorGet_GetSet size");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, szName) == 0, "SActorGet_GetSet.szName offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lActorID) == 18, "SActorGet_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lSex) == 22, "SActorGet_GetSet.lSex offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lCampID) == 23, "SActorGet_GetSet.lCampID offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lFaceID) == 24, "SActorGet_GetSet.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lHairStyle) == 25, "SActorGet_GetSet.lHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lExploitLevel) == 26, "SActorGet_GetSet.lExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lMapID) == 27, "SActorGet_GetSet.lMapID offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lBackMapID) == 29, "SActorGet_GetSet.lBackMapID offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, AppearRes) == 31, "SActorGet_GetSet.AppearRes offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, OtherBuff) == 119, "SActorGet_GetSet.OtherBuff offset");
const _: () = assert!(core::mem::offset_of!(SActorGet_GetSet, lFlag) == 135, "SActorGet_GetSet.lFlag offset");
const _: () = assert!(core::mem::size_of::<SActorCreate_Set>() == 163, "SActorCreate_Set size");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, lUserID) == 0, "SActorCreate_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, szName) == 4, "SActorCreate_Set.szName offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, lSex) == 22, "SActorCreate_Set.lSex offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, lCampID) == 23, "SActorCreate_Set.lCampID offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, lFaceID) == 24, "SActorCreate_Set.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, lHairStyle) == 25, "SActorCreate_Set.lHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, lServerID) == 26, "SActorCreate_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, AppearRes) == 27, "SActorCreate_Set.AppearRes offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, OtherBuff) == 115, "SActorCreate_Set.OtherBuff offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, szIP) == 131, "SActorCreate_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SActorCreate_Set, szGameWorld) == 147, "SActorCreate_Set.szGameWorld offset");
const _: () = assert!(core::mem::size_of::<SActorDelete_Set>() == 8, "SActorDelete_Set size");
const _: () = assert!(core::mem::offset_of!(SActorDelete_Set, lUserID) == 0, "SActorDelete_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SActorDelete_Set, lActorID) == 4, "SActorDelete_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<S_TW_CheckAccount_Set>() == 62, "S_TW_CheckAccount_Set size");
const _: () = assert!(core::mem::offset_of!(S_TW_CheckAccount_Set, strAccountName) == 0, "S_TW_CheckAccount_Set.strAccountName offset");
const _: () = assert!(core::mem::offset_of!(S_TW_CheckAccount_Set, strPassword) == 17, "S_TW_CheckAccount_Set.strPassword offset");
const _: () = assert!(core::mem::offset_of!(S_TW_CheckAccount_Set, strIP) == 46, "S_TW_CheckAccount_Set.strIP offset");
const _: () = assert!(core::mem::size_of::<S_TW_CheckAccount_Get>() == 12, "S_TW_CheckAccount_Get size");
const _: () = assert!(core::mem::offset_of!(S_TW_CheckAccount_Get, lReturn) == 0, "S_TW_CheckAccount_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(S_TW_CheckAccount_Get, lAccountID) == 4, "S_TW_CheckAccount_Get.lAccountID offset");
const _: () = assert!(core::mem::offset_of!(S_TW_CheckAccount_Get, lUserTypeID) == 8, "S_TW_CheckAccount_Get.lUserTypeID offset");
const _: () = assert!(core::mem::size_of::<S_JP_CheckAccount_Set>() == 290, "S_JP_CheckAccount_Set size");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Set, strAccountName) == 0, "S_JP_CheckAccount_Set.strAccountName offset");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Set, strPassword) == 257, "S_JP_CheckAccount_Set.strPassword offset");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Set, strIP) == 274, "S_JP_CheckAccount_Set.strIP offset");
const _: () = assert!(core::mem::size_of::<S_JP_CheckAccount_Get>() == 16, "S_JP_CheckAccount_Get size");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Get, lReturn) == 0, "S_JP_CheckAccount_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Get, lAccountID) == 4, "S_JP_CheckAccount_Get.lAccountID offset");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Get, lUserTypeID) == 8, "S_JP_CheckAccount_Get.lUserTypeID offset");
const _: () = assert!(core::mem::offset_of!(S_JP_CheckAccount_Get, lIsUseMatrix) == 12, "S_JP_CheckAccount_Get.lIsUseMatrix offset");
const _: () = assert!(core::mem::size_of::<SActorLogin_Set>() == 49, "SActorLogin_Set size");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Set, lIdenID) == 0, "SActorLogin_Set.lIdenID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Set, lUserID) == 4, "SActorLogin_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Set, lActorID) == 8, "SActorLogin_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Set, lQQFlag) == 12, "SActorLogin_Set.lQQFlag offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Set, szIP) == 13, "SActorLogin_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Set, szSerialNO) == 29, "SActorLogin_Set.szSerialNO offset");
const _: () = assert!(core::mem::size_of::<SActorLogin_Get>() == 2661, "SActorLogin_Get size");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lReturn) == 0, "SActorLogin_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, szDes) == 4, "SActorLogin_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, szName) == 132, "SActorLogin_Get.szName offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lSex) == 150, "SActorLogin_Get.lSex offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCampID) == 151, "SActorLogin_Get.lCampID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lFaceID) == 152, "SActorLogin_Get.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lHairStyle) == 153, "SActorLogin_Get.lHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lClanID) == 154, "SActorLogin_Get.lClanID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCurMapID) == 158, "SActorLogin_Get.lCurMapID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCurMapLocX) == 160, "SActorLogin_Get.lCurMapLocX offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCurMapLocY) == 162, "SActorLogin_Get.lCurMapLocY offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lBackMapID) == 164, "SActorLogin_Get.lBackMapID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lBackMapLocX) == 166, "SActorLogin_Get.lBackMapLocX offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lBackMapLocY) == 168, "SActorLogin_Get.lBackMapLocY offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lHoldMoney) == 170, "SActorLogin_Get.lHoldMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lWareMoney) == 174, "SActorLogin_Get.lWareMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lHomeMoney) == 178, "SActorLogin_Get.lHomeMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCurHP) == 182, "SActorLogin_Get.lCurHP offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCurPW) == 184, "SActorLogin_Get.lCurPW offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCurJE) == 186, "SActorLogin_Get.lCurJE offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lExploitLevel) == 188, "SActorLogin_Get.lExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lExploitAll) == 189, "SActorLogin_Get.lExploitAll offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, BattSkillBuffer) == 193, "SActorLogin_Get.BattSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, LiveSkillBuffer) == 501, "SActorLogin_Get.LiveSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, StatusBuffer) == 911, "SActorLogin_Get.StatusBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, ColdTimeBuffer) == 1059, "SActorLogin_Get.ColdTimeBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, ShortCutBuffer) == 1143, "SActorLogin_Get.ShortCutBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, BagsBuffer) == 1281, "SActorLogin_Get.BagsBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, ConSkillBuffer) == 1295, "SActorLogin_Get.ConSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, CheckBuffer) == 1415, "SActorLogin_Get.CheckBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, PetBuffer) == 1423, "SActorLogin_Get.PetBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, BagGoodsBuffer) == 1673, "SActorLogin_Get.BagGoodsBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, VehicalBuffer) == 2061, "SActorLogin_Get.VehicalBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, KeyPropBuffer) == 2271, "SActorLogin_Get.KeyPropBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lConfig) == 2331, "SActorLogin_Get.lConfig offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lGMPurview) == 2335, "SActorLogin_Get.lGMPurview offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lLastTime) == 2339, "SActorLogin_Get.lLastTime offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lNewMail) == 2343, "SActorLogin_Get.lNewMail offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, AppearRes) == 2344, "SActorLogin_Get.AppearRes offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, OtherBuff) == 2432, "SActorLogin_Get.OtherBuff offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lPoint) == 2448, "SActorLogin_Get.lPoint offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lLandNum) == 2452, "SActorLogin_Get.lLandNum offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lLevelTime) == 2453, "SActorLogin_Get.lLevelTime offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lBattlePower) == 2457, "SActorLogin_Get.lBattlePower offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, ReserveBuff) == 2461, "SActorLogin_Get.ReserveBuff offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lShoppingMoney) == 2589, "SActorLogin_Get.lShoppingMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lCreateTime) == 2593, "SActorLogin_Get.lCreateTime offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, lPayFlag) == 2597, "SActorLogin_Get.lPayFlag offset");
const _: () = assert!(core::mem::offset_of!(SActorLogin_Get, RankBuff) == 2601, "SActorLogin_Get.RankBuff offset");
const _: () = assert!(core::mem::size_of::<SActorUpdate_Set>() == 2537, "SActorUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lUserID) == 0, "SActorUpdate_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lActorID) == 4, "SActorUpdate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, szName) == 8, "SActorUpdate_Set.szName offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lSex) == 26, "SActorUpdate_Set.lSex offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCampID) == 27, "SActorUpdate_Set.lCampID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lFaceID) == 28, "SActorUpdate_Set.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lHairStyle) == 29, "SActorUpdate_Set.lHairStyle offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lClanID) == 30, "SActorUpdate_Set.lClanID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCurMapID) == 34, "SActorUpdate_Set.lCurMapID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCurMapLocX) == 36, "SActorUpdate_Set.lCurMapLocX offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCurMapLocY) == 38, "SActorUpdate_Set.lCurMapLocY offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lBackMapID) == 40, "SActorUpdate_Set.lBackMapID offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lBackMapLocX) == 42, "SActorUpdate_Set.lBackMapLocX offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lBackMapLocY) == 44, "SActorUpdate_Set.lBackMapLocY offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lHoldMoney) == 46, "SActorUpdate_Set.lHoldMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lWareMoney) == 50, "SActorUpdate_Set.lWareMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lHomeMoney) == 54, "SActorUpdate_Set.lHomeMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCurHP) == 58, "SActorUpdate_Set.lCurHP offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCurPW) == 60, "SActorUpdate_Set.lCurPW offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCurJE) == 62, "SActorUpdate_Set.lCurJE offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lExploitLevel) == 64, "SActorUpdate_Set.lExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lExploitAll) == 65, "SActorUpdate_Set.lExploitAll offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, BattSkillBuffer) == 69, "SActorUpdate_Set.BattSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, LiveSkillBuffer) == 377, "SActorUpdate_Set.LiveSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, StatusBuffer) == 787, "SActorUpdate_Set.StatusBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, ColdTimeBuffer) == 935, "SActorUpdate_Set.ColdTimeBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, ShortCutBuffer) == 1019, "SActorUpdate_Set.ShortCutBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, BagsBuffer) == 1157, "SActorUpdate_Set.BagsBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, ConSkillBuffer) == 1171, "SActorUpdate_Set.ConSkillBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, CheckBuffer) == 1291, "SActorUpdate_Set.CheckBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, PetBuffer) == 1299, "SActorUpdate_Set.PetBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, BagGoodsBuffer) == 1549, "SActorUpdate_Set.BagGoodsBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, VehicalBuffer) == 1937, "SActorUpdate_Set.VehicalBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, KeyPropBuffer) == 2147, "SActorUpdate_Set.KeyPropBuffer offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lConfig) == 2207, "SActorUpdate_Set.lConfig offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lGMPurview) == 2211, "SActorUpdate_Set.lGMPurview offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lLastTime) == 2215, "SActorUpdate_Set.lLastTime offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lNewMail) == 2219, "SActorUpdate_Set.lNewMail offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, AppearRes) == 2220, "SActorUpdate_Set.AppearRes offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, OtherBuff) == 2308, "SActorUpdate_Set.OtherBuff offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lPoint) == 2324, "SActorUpdate_Set.lPoint offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lLandNum) == 2328, "SActorUpdate_Set.lLandNum offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lLevelTime) == 2329, "SActorUpdate_Set.lLevelTime offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lBattlePower) == 2333, "SActorUpdate_Set.lBattlePower offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, ReserveBuff) == 2337, "SActorUpdate_Set.ReserveBuff offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lShoppingMoney) == 2465, "SActorUpdate_Set.lShoppingMoney offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lCreateTime) == 2469, "SActorUpdate_Set.lCreateTime offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, lPayFlag) == 2473, "SActorUpdate_Set.lPayFlag offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Set, RankBuff) == 2477, "SActorUpdate_Set.RankBuff offset");
const _: () = assert!(core::mem::size_of::<SActorUpdate_Get>() == 132, "SActorUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Get, lReturn) == 0, "SActorUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorUpdate_Get, szDes) == 4, "SActorUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SGoodsGet_Set>() == 5, "SGoodsGet_Set size");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_Set, lActorID) == 0, "SGoodsGet_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_Set, lContainerID) == 4, "SGoodsGet_Set.lContainerID offset");
const _: () = assert!(core::mem::size_of::<SGoodsGet_Get>() == 133, "SGoodsGet_Get size");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_Get, lReturn) == 0, "SGoodsGet_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_Get, szDes) == 4, "SGoodsGet_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_Get, lGoodsNum) == 132, "SGoodsGet_Get.lGoodsNum offset");
const _: () = assert!(core::mem::size_of::<SGoodsGet_GetSet>() == 97, "SGoodsGet_GetSet size");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lGoodsID) == 0, "SGoodsGet_GetSet.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lContainerID) == 4, "SGoodsGet_GetSet.lContainerID offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lPlace) == 5, "SGoodsGet_GetSet.lPlace offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lNum) == 6, "SGoodsGet_GetSet.lNum offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lReserve) == 8, "SGoodsGet_GetSet.lReserve offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lTime) == 10, "SGoodsGet_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lTradeCount) == 14, "SGoodsGet_GetSet.lTradeCount offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lFlag) == 15, "SGoodsGet_GetSet.lFlag offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lCurEndure) == 16, "SGoodsGet_GetSet.lCurEndure offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lCurMaxEndure) == 18, "SGoodsGet_GetSet.lCurMaxEndure offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, lSmeltLevel) == 20, "SGoodsGet_GetSet.lSmeltLevel offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, EffectBuf) == 21, "SGoodsGet_GetSet.EffectBuf offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, ItemName) == 47, "SGoodsGet_GetSet.ItemName offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, szMaker) == 63, "SGoodsGet_GetSet.szMaker offset");
const _: () = assert!(core::mem::offset_of!(SGoodsGet_GetSet, AdditionalBuf) == 81, "SGoodsGet_GetSet.AdditionalBuf offset");
const _: () = assert!(core::mem::size_of::<SGoodsUpdate_Set>() == 3894, "SGoodsUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SGoodsUpdate_Set, lActorID) == 0, "SGoodsUpdate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SGoodsUpdate_Set, lContainerID) == 4, "SGoodsUpdate_Set.lContainerID offset");
const _: () = assert!(core::mem::offset_of!(SGoodsUpdate_Set, lGoodsNum) == 5, "SGoodsUpdate_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SGoodsUpdate_Set, GoodsBuf) == 6, "SGoodsUpdate_Set.GoodsBuf offset");
const _: () = assert!(core::mem::size_of::<SGoodsUpdate_Get>() == 132, "SGoodsUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SGoodsUpdate_Get, lReturn) == 0, "SGoodsUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SGoodsUpdate_Get, szDes) == 4, "SGoodsUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SActorLogout_Set>() == 8, "SActorLogout_Set size");
const _: () = assert!(core::mem::offset_of!(SActorLogout_Set, lUserID) == 0, "SActorLogout_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SActorLogout_Set, lActorID) == 4, "SActorLogout_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SActorLogout_Get>() == 132, "SActorLogout_Get size");
const _: () = assert!(core::mem::offset_of!(SActorLogout_Get, lReturn) == 0, "SActorLogout_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorLogout_Get, szDes) == 4, "SActorLogout_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SInteractLoad_Set>() == 6, "SInteractLoad_Set size");
const _: () = assert!(core::mem::offset_of!(SInteractLoad_Set, lTypeID) == 0, "SInteractLoad_Set.lTypeID offset");
const _: () = assert!(core::mem::offset_of!(SInteractLoad_Set, lServerID) == 1, "SInteractLoad_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(SInteractLoad_Set, lOwnerID) == 2, "SInteractLoad_Set.lOwnerID offset");
const _: () = assert!(core::mem::size_of::<SInteractLoad_Get>() == 3732, "SInteractLoad_Get size");
const _: () = assert!(core::mem::offset_of!(SInteractLoad_Get, lReturn) == 0, "SInteractLoad_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SInteractLoad_Get, szDes) == 4, "SInteractLoad_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SInteractLoad_Get, DataBuffer) == 132, "SInteractLoad_Get.DataBuffer offset");
const _: () = assert!(core::mem::size_of::<SInteractSave_Set>() == 3606, "SInteractSave_Set size");
const _: () = assert!(core::mem::offset_of!(SInteractSave_Set, lTypeID) == 0, "SInteractSave_Set.lTypeID offset");
const _: () = assert!(core::mem::offset_of!(SInteractSave_Set, lServerID) == 1, "SInteractSave_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(SInteractSave_Set, lOwnerID) == 2, "SInteractSave_Set.lOwnerID offset");
const _: () = assert!(core::mem::offset_of!(SInteractSave_Set, DataBuffer) == 6, "SInteractSave_Set.DataBuffer offset");
const _: () = assert!(core::mem::size_of::<SInteractSave_Get>() == 132, "SInteractSave_Get size");
const _: () = assert!(core::mem::offset_of!(SInteractSave_Get, lReturn) == 0, "SInteractSave_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SInteractSave_Get, szDes) == 4, "SInteractSave_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SRelationGetList_Set>() == 4, "SRelationGetList_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_Set, lActorID) == 0, "SRelationGetList_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SRelationGetList_Get>() == 240, "SRelationGetList_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_Get, lReturn) == 0, "SRelationGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_Get, szDes) == 4, "SRelationGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_Get, lSetting) == 132, "SRelationGetList_Get.lSetting offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_Get, szInfo) == 136, "SRelationGetList_Get.szInfo offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_Get, lNum) == 236, "SRelationGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SRelationGetList_GetSet>() == 43, "SRelationGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lRelationID) == 0, "SRelationGetList_GetSet.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, szName) == 4, "SRelationGetList_GetSet.szName offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lFaceID) == 22, "SRelationGetList_GetSet.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lType) == 23, "SRelationGetList_GetSet.lType offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lFate) == 24, "SRelationGetList_GetSet.lFate offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lFavor) == 25, "SRelationGetList_GetSet.lFavor offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lClanID) == 27, "SRelationGetList_GetSet.lClanID offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lCamp) == 31, "SRelationGetList_GetSet.lCamp offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lExpLevel) == 32, "SRelationGetList_GetSet.lExpLevel offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lReserve1) == 36, "SRelationGetList_GetSet.lReserve1 offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lTime) == 37, "SRelationGetList_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList_GetSet, lMapID) == 41, "SRelationGetList_GetSet.lMapID offset");
const _: () = assert!(core::mem::size_of::<SRelationGetList2_Set>() == 4, "SRelationGetList2_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationGetList2_Set, lActorID) == 0, "SRelationGetList2_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SRelationGetList2_Get>() == 136, "SRelationGetList2_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationGetList2_Get, lReturn) == 0, "SRelationGetList2_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList2_Get, szDes) == 4, "SRelationGetList2_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetList2_Get, lNum) == 132, "SRelationGetList2_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SRelationGetList2_GetSet>() == 4, "SRelationGetList2_GetSet size");
const _: () = assert!(core::mem::offset_of!(SRelationGetList2_GetSet, lRelationID) == 0, "SRelationGetList2_GetSet.lRelationID offset");
const _: () = assert!(core::mem::size_of::<SRelationAdd_Set>() == 28, "SRelationAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lActorID) == 0, "SRelationAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lRelationID) == 4, "SRelationAdd_Set.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lType) == 8, "SRelationAdd_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lFate) == 9, "SRelationAdd_Set.lFate offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lFavor) == 10, "SRelationAdd_Set.lFavor offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lClanID) == 12, "SRelationAdd_Set.lClanID offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lCamp) == 16, "SRelationAdd_Set.lCamp offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lExpLevel) == 17, "SRelationAdd_Set.lExpLevel offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lReserve1) == 21, "SRelationAdd_Set.lReserve1 offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lTime) == 22, "SRelationAdd_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Set, lMapID) == 26, "SRelationAdd_Set.lMapID offset");
const _: () = assert!(core::mem::size_of::<SRelationAdd_Get>() == 151, "SRelationAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Get, lReturn) == 0, "SRelationAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Get, szDes) == 4, "SRelationAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Get, szName) == 132, "SRelationAdd_Get.szName offset");
const _: () = assert!(core::mem::offset_of!(SRelationAdd_Get, lFaceID) == 150, "SRelationAdd_Get.lFaceID offset");
const _: () = assert!(core::mem::size_of::<SRelationDelete_Set>() == 8, "SRelationDelete_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationDelete_Set, lActorID) == 0, "SRelationDelete_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationDelete_Set, lRelationID) == 4, "SRelationDelete_Set.lRelationID offset");
const _: () = assert!(core::mem::size_of::<SRelationDelete_Get>() == 132, "SRelationDelete_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationDelete_Get, lReturn) == 0, "SRelationDelete_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationDelete_Get, szDes) == 4, "SRelationDelete_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SRelationUpdate_Set>() == 28, "SRelationUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lActorID) == 0, "SRelationUpdate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lRelationID) == 4, "SRelationUpdate_Set.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lType) == 8, "SRelationUpdate_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lFate) == 9, "SRelationUpdate_Set.lFate offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lFavor) == 10, "SRelationUpdate_Set.lFavor offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lClanID) == 12, "SRelationUpdate_Set.lClanID offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lCamp) == 16, "SRelationUpdate_Set.lCamp offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lExpLevel) == 17, "SRelationUpdate_Set.lExpLevel offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lReserve1) == 21, "SRelationUpdate_Set.lReserve1 offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lTime) == 22, "SRelationUpdate_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Set, lMapID) == 26, "SRelationUpdate_Set.lMapID offset");
const _: () = assert!(core::mem::size_of::<SRelationUpdate_Get>() == 132, "SRelationUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Get, lReturn) == 0, "SRelationUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdate_Get, szDes) == 4, "SRelationUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SRelationFind_Set>() == 22, "SRelationFind_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Set, lActorID) == 0, "SRelationFind_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Set, szName) == 4, "SRelationFind_Set.szName offset");
const _: () = assert!(core::mem::size_of::<SRelationFind_Get>() == 254, "SRelationFind_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Get, lReturn) == 0, "SRelationFind_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Get, szDes) == 4, "SRelationFind_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Get, lActorID) == 132, "SRelationFind_Get.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Get, szName) == 136, "SRelationFind_Get.szName offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind_Get, szInfo) == 154, "SRelationFind_Get.szInfo offset");
const _: () = assert!(core::mem::size_of::<SRelationFind2_Set>() == 4, "SRelationFind2_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Set, lActorID) == 0, "SRelationFind2_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SRelationFind2_Get>() == 257, "SRelationFind2_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, lReturn) == 0, "SRelationFind2_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, szDes) == 4, "SRelationFind2_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, szName) == 132, "SRelationFind2_Get.szName offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, lExploitLevel) == 150, "SRelationFind2_Get.lExploitLevel offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, lFaceID) == 154, "SRelationFind2_Get.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, lSex) == 155, "SRelationFind2_Get.lSex offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, lMarried) == 156, "SRelationFind2_Get.lMarried offset");
const _: () = assert!(core::mem::offset_of!(SRelationFind2_Get, szInfo) == 157, "SRelationFind2_Get.szInfo offset");
const _: () = assert!(core::mem::size_of::<SRelationUpdateInfo_Set>() == 109, "SRelationUpdateInfo_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationUpdateInfo_Set, lActorID) == 0, "SRelationUpdateInfo_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdateInfo_Set, lFaceID) == 4, "SRelationUpdateInfo_Set.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdateInfo_Set, lSetting) == 5, "SRelationUpdateInfo_Set.lSetting offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdateInfo_Set, szInfo) == 9, "SRelationUpdateInfo_Set.szInfo offset");
const _: () = assert!(core::mem::size_of::<SRelationUpdateInfo_Get>() == 132, "SRelationUpdateInfo_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationUpdateInfo_Get, lReturn) == 0, "SRelationUpdateInfo_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationUpdateInfo_Get, szDes) == 4, "SRelationUpdateInfo_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SRelationGetMsg_Set>() == 4, "SRelationGetMsg_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_Set, lActorID) == 0, "SRelationGetMsg_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SRelationGetMsg_Get>() == 140, "SRelationGetMsg_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_Get, lReturn) == 0, "SRelationGetMsg_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_Get, szDes) == 4, "SRelationGetMsg_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_Get, lNum) == 132, "SRelationGetMsg_Get.lNum offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_Get, lLeftNum) == 136, "SRelationGetMsg_Get.lLeftNum offset");
const _: () = assert!(core::mem::size_of::<SRelationGetMsg_GetSet>() == 204, "SRelationGetMsg_GetSet size");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_GetSet, lRelationID) == 0, "SRelationGetMsg_GetSet.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationGetMsg_GetSet, szMsg) == 4, "SRelationGetMsg_GetSet.szMsg offset");
const _: () = assert!(core::mem::size_of::<SRelationAddMsg_Set>() == 208, "SRelationAddMsg_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationAddMsg_Set, lActorID) == 0, "SRelationAddMsg_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationAddMsg_Set, lRelationID) == 4, "SRelationAddMsg_Set.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationAddMsg_Set, szMsg) == 8, "SRelationAddMsg_Set.szMsg offset");
const _: () = assert!(core::mem::size_of::<SRelationAddMsg_Get>() == 132, "SRelationAddMsg_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationAddMsg_Get, lReturn) == 0, "SRelationAddMsg_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationAddMsg_Get, szDes) == 4, "SRelationAddMsg_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SLandLoad_Set>() == 2, "SLandLoad_Set size");
const _: () = assert!(core::mem::offset_of!(SLandLoad_Set, lMap) == 0, "SLandLoad_Set.lMap offset");
const _: () = assert!(core::mem::size_of::<SLandLoad_Get>() == 3933, "SLandLoad_Get size");
const _: () = assert!(core::mem::offset_of!(SLandLoad_Get, lReturn) == 0, "SLandLoad_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SLandLoad_Get, szDes) == 4, "SLandLoad_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SLandLoad_Get, lUsdLanNum) == 132, "SLandLoad_Get.lUsdLanNum offset");
const _: () = assert!(core::mem::offset_of!(SLandLoad_Get, LandBuf) == 133, "SLandLoad_Get.LandBuf offset");
const _: () = assert!(core::mem::size_of::<SLandSave_Set>() == 3803, "SLandSave_Set size");
const _: () = assert!(core::mem::offset_of!(SLandSave_Set, lMap) == 0, "SLandSave_Set.lMap offset");
const _: () = assert!(core::mem::offset_of!(SLandSave_Set, lUsdLanNum) == 2, "SLandSave_Set.lUsdLanNum offset");
const _: () = assert!(core::mem::offset_of!(SLandSave_Set, LandBuf) == 3, "SLandSave_Set.LandBuf offset");
const _: () = assert!(core::mem::size_of::<SLandSave_Get>() == 132, "SLandSave_Get size");
const _: () = assert!(core::mem::offset_of!(SLandSave_Get, lReturn) == 0, "SLandSave_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SLandSave_Get, szDes) == 4, "SLandSave_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SEmailSend_Set>() == 1188, "SEmailSend_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, lActorID) == 0, "SEmailSend_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, szToName) == 4, "SEmailSend_Set.szToName offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, szTitle) == 22, "SEmailSend_Set.szTitle offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, szText) == 54, "SEmailSend_Set.szText offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, lMoney) == 654, "SEmailSend_Set.lMoney offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, lGoodsNum) == 658, "SEmailSend_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, BuffData) == 659, "SEmailSend_Set.BuffData offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Set, nType) == 1184, "SEmailSend_Set.nType offset");
const _: () = assert!(core::mem::size_of::<SEmailSend_Get>() == 140, "SEmailSend_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Get, lReturn) == 0, "SEmailSend_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Get, szDes) == 4, "SEmailSend_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Get, lToActorID) == 132, "SEmailSend_Get.lToActorID offset");
const _: () = assert!(core::mem::offset_of!(SEmailSend_Get, lEmailID) == 136, "SEmailSend_Get.lEmailID offset");
const _: () = assert!(core::mem::size_of::<SEmailValidate_Set>() == 4, "SEmailValidate_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailValidate_Set, lEmailID) == 0, "SEmailValidate_Set.lEmailID offset");
const _: () = assert!(core::mem::size_of::<SEmailValidate_Get>() == 132, "SEmailValidate_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailValidate_Get, lReturn) == 0, "SEmailValidate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailValidate_Get, szDes) == 4, "SEmailValidate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SEmailGetList_Set>() == 4, "SEmailGetList_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_Set, lActorID) == 0, "SEmailGetList_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SEmailGetList_Get>() == 136, "SEmailGetList_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_Get, lReturn) == 0, "SEmailGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_Get, szDes) == 4, "SEmailGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_Get, lNum) == 132, "SEmailGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SEmailGetList_GetSet>() == 91, "SEmailGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, lEmailID) == 0, "SEmailGetList_GetSet.lEmailID offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, lSendActorID) == 4, "SEmailGetList_GetSet.lSendActorID offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, szSendName) == 8, "SEmailGetList_GetSet.szSendName offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, szTitle) == 26, "SEmailGetList_GetSet.szTitle offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, szTime) == 58, "SEmailGetList_GetSet.szTime offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, lEmailState) == 78, "SEmailGetList_GetSet.lEmailState offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, lGoodsID) == 79, "SEmailGetList_GetSet.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, lLeftTime) == 83, "SEmailGetList_GetSet.lLeftTime offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetList_GetSet, lMoney) == 87, "SEmailGetList_GetSet.lMoney offset");
const _: () = assert!(core::mem::size_of::<SEmailOpen_Set>() == 12, "SEmailOpen_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Set, lActorID) == 0, "SEmailOpen_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Set, lEmailID) == 4, "SEmailOpen_Set.lEmailID offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Set, nType) == 8, "SEmailOpen_Set.nType offset");
const _: () = assert!(core::mem::size_of::<SEmailOpen_Get>() == 807, "SEmailOpen_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, lReturn) == 0, "SEmailOpen_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, szDes) == 4, "SEmailOpen_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, szSentName) == 132, "SEmailOpen_Get.szSentName offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, szTitle) == 150, "SEmailOpen_Get.szTitle offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, szText) == 182, "SEmailOpen_Get.szText offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, lMoney) == 782, "SEmailOpen_Get.lMoney offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, szTime) == 786, "SEmailOpen_Get.szTime offset");
const _: () = assert!(core::mem::offset_of!(SEmailOpen_Get, GoodsNum) == 806, "SEmailOpen_Get.GoodsNum offset");
const _: () = assert!(core::mem::size_of::<SEmailUpdate_Set>() == 9, "SEmailUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Set, lActorID) == 0, "SEmailUpdate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Set, lEmailID) == 4, "SEmailUpdate_Set.lEmailID offset");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Set, bAuto) == 8, "SEmailUpdate_Set.bAuto offset");
const _: () = assert!(core::mem::size_of::<SEmailUpdate_Get>() == 141, "SEmailUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Get, lReturn) == 0, "SEmailUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Get, szDes) == 4, "SEmailUpdate_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Get, lMoney) == 132, "SEmailUpdate_Get.lMoney offset");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Get, GoodsNum) == 136, "SEmailUpdate_Get.GoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SEmailUpdate_Get, lSendActorID) == 137, "SEmailUpdate_Get.lSendActorID offset");
const _: () = assert!(core::mem::size_of::<SEmailDel_Set>() == 8, "SEmailDel_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailDel_Set, lActorID) == 0, "SEmailDel_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SEmailDel_Set, lEmailID) == 4, "SEmailDel_Set.lEmailID offset");
const _: () = assert!(core::mem::size_of::<SEmailDel_Get>() == 132, "SEmailDel_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailDel_Get, lReturn) == 0, "SEmailDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailDel_Get, szDes) == 4, "SEmailDel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SEmailGetAllMoney_Set>() == 4, "SEmailGetAllMoney_Set size");
const _: () = assert!(core::mem::offset_of!(SEmailGetAllMoney_Set, lActorID) == 0, "SEmailGetAllMoney_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SEmailGetAllMoney_Get>() == 140, "SEmailGetAllMoney_Get size");
const _: () = assert!(core::mem::offset_of!(SEmailGetAllMoney_Get, lReturn) == 0, "SEmailGetAllMoney_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetAllMoney_Get, szDes) == 4, "SEmailGetAllMoney_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetAllMoney_Get, lEmailNum) == 132, "SEmailGetAllMoney_Get.lEmailNum offset");
const _: () = assert!(core::mem::offset_of!(SEmailGetAllMoney_Get, lMoney) == 136, "SEmailGetAllMoney_Get.lMoney offset");
const _: () = assert!(core::mem::size_of::<STradeGetList_Set>() == 4, "STradeGetList_Set size");
const _: () = assert!(core::mem::offset_of!(STradeGetList_Set, lReserve) == 0, "STradeGetList_Set.lReserve offset");
const _: () = assert!(core::mem::size_of::<STradeGetList_Get>() == 136, "STradeGetList_Get size");
const _: () = assert!(core::mem::offset_of!(STradeGetList_Get, lReturn) == 0, "STradeGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeGetList_Get, szDes) == 4, "STradeGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeGetList_Get, lNum) == 132, "STradeGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeGetList_GetSet>() == 13, "STradeGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeGetList_GetSet, lGoodsID) == 0, "STradeGetList_GetSet.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(STradeGetList_GetSet, lLastPrice) == 4, "STradeGetList_GetSet.lLastPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeGetList_GetSet, lYesterPrice) == 8, "STradeGetList_GetSet.lYesterPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeGetList_GetSet, lFlag) == 12, "STradeGetList_GetSet.lFlag offset");
const _: () = assert!(core::mem::size_of::<STradeRemoveEquips_Set>() == 3804, "STradeRemoveEquips_Set size");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquips_Set, lNum) == 0, "STradeRemoveEquips_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquips_Set, lEquipKey) == 4, "STradeRemoveEquips_Set.lEquipKey offset");
const _: () = assert!(core::mem::size_of::<STradeRemoveEquips_Get>() == 136, "STradeRemoveEquips_Get size");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquips_Get, lReturn) == 0, "STradeRemoveEquips_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquips_Get, szDes) == 4, "STradeRemoveEquips_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquips_Get, lNum) == 132, "STradeRemoveEquips_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeRemoveEquips_GetSet>() == 4, "STradeRemoveEquips_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquips_GetSet, lEquipKey) == 0, "STradeRemoveEquips_GetSet.lEquipKey offset");
const _: () = assert!(core::mem::size_of::<STradeAdd_Set>() == 64, "STradeAdd_Set size");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, lActorID) == 0, "STradeAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, lBuy) == 4, "STradeAdd_Set.lBuy offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, lGoodsId) == 5, "STradeAdd_Set.lGoodsId offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, szGoodsName) == 9, "STradeAdd_Set.szGoodsName offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, lPrice) == 41, "STradeAdd_Set.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, lNumber) == 45, "STradeAdd_Set.lNumber offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, lTime) == 47, "STradeAdd_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Set, szIPAddr) == 48, "STradeAdd_Set.szIPAddr offset");
const _: () = assert!(core::mem::size_of::<STradeAdd_Get>() == 148, "STradeAdd_Get size");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Get, lReturn) == 0, "STradeAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Get, szDes) == 4, "STradeAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Get, IndexBuffer) == 132, "STradeAdd_Get.IndexBuffer offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Get, lTradeNum) == 140, "STradeAdd_Get.lTradeNum offset");
const _: () = assert!(core::mem::offset_of!(STradeAdd_Get, lStartTime) == 144, "STradeAdd_Get.lStartTime offset");
const _: () = assert!(core::mem::size_of::<STradeFirst4_Set>() == 4, "STradeFirst4_Set size");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_Set, lGoodsID) == 0, "STradeFirst4_Set.lGoodsID offset");
const _: () = assert!(core::mem::size_of::<STradeFirst4_Get>() == 136, "STradeFirst4_Get size");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_Get, lReturn) == 0, "STradeFirst4_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_Get, szDes) == 4, "STradeFirst4_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_Get, lNum) == 132, "STradeFirst4_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeFirst4_GetSet>() == 9, "STradeFirst4_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_GetSet, lBuy) == 0, "STradeFirst4_GetSet.lBuy offset");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_GetSet, lPrice) == 1, "STradeFirst4_GetSet.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeFirst4_GetSet, lNumber) == 5, "STradeFirst4_GetSet.lNumber offset");
const _: () = assert!(core::mem::size_of::<STradeLastLog_Set>() == 4, "STradeLastLog_Set size");
const _: () = assert!(core::mem::offset_of!(STradeLastLog_Set, lGoodsID) == 0, "STradeLastLog_Set.lGoodsID offset");
const _: () = assert!(core::mem::size_of::<STradeLastLog_Get>() == 136, "STradeLastLog_Get size");
const _: () = assert!(core::mem::offset_of!(STradeLastLog_Get, lReturn) == 0, "STradeLastLog_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeLastLog_Get, szDes) == 4, "STradeLastLog_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeLastLog_Get, lNum) == 132, "STradeLastLog_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeLastsLog_GetSet>() == 12, "STradeLastsLog_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeLastsLog_GetSet, lPrice) == 0, "STradeLastsLog_GetSet.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeLastsLog_GetSet, lNumber) == 4, "STradeLastsLog_GetSet.lNumber offset");
const _: () = assert!(core::mem::offset_of!(STradeLastsLog_GetSet, lTime) == 8, "STradeLastsLog_GetSet.lTime offset");
const _: () = assert!(core::mem::size_of::<STradeGoodsHistory_Set>() == 4, "STradeGoodsHistory_Set size");
const _: () = assert!(core::mem::offset_of!(STradeGoodsHistory_Set, lGoodsID) == 0, "STradeGoodsHistory_Set.lGoodsID offset");
const _: () = assert!(core::mem::size_of::<STradeGoodsHistory_Get>() == 136, "STradeGoodsHistory_Get size");
const _: () = assert!(core::mem::offset_of!(STradeGoodsHistory_Get, lReturn) == 0, "STradeGoodsHistory_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeGoodsHistory_Get, szDes) == 4, "STradeGoodsHistory_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeGoodsHistory_Get, lNum) == 132, "STradeGoodsHistory_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeGoodsHistory_GetSet>() == 5, "STradeGoodsHistory_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeGoodsHistory_GetSet, lPos) == 0, "STradeGoodsHistory_GetSet.lPos offset");
const _: () = assert!(core::mem::offset_of!(STradeGoodsHistory_GetSet, lPrice) == 1, "STradeGoodsHistory_GetSet.lPrice offset");
const _: () = assert!(core::mem::size_of::<STradeMyList_Set>() == 4, "STradeMyList_Set size");
const _: () = assert!(core::mem::offset_of!(STradeMyList_Set, lActorID) == 0, "STradeMyList_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<STradeMyList_Get>() == 136, "STradeMyList_Get size");
const _: () = assert!(core::mem::offset_of!(STradeMyList_Get, lReturn) == 0, "STradeMyList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_Get, szDes) == 4, "STradeMyList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_Get, lNum) == 132, "STradeMyList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeMyList_GetSet>() == 27, "STradeMyList_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lBuy) == 0, "STradeMyList_GetSet.lBuy offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, IndexBuffer) == 1, "STradeMyList_GetSet.IndexBuffer offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lGoodsID) == 9, "STradeMyList_GetSet.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lPrice) == 13, "STradeMyList_GetSet.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lNumber) == 17, "STradeMyList_GetSet.lNumber offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lLeftNumber) == 19, "STradeMyList_GetSet.lLeftNumber offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lTime) == 21, "STradeMyList_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, lStartTime) == 22, "STradeMyList_GetSet.lStartTime offset");
const _: () = assert!(core::mem::offset_of!(STradeMyList_GetSet, nInvalueTime) == 26, "STradeMyList_GetSet.nInvalueTime offset");
const _: () = assert!(core::mem::size_of::<STradeDel_Set>() == 13, "STradeDel_Set size");
const _: () = assert!(core::mem::offset_of!(STradeDel_Set, lActorID) == 0, "STradeDel_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Set, IndexBuffer) == 4, "STradeDel_Set.IndexBuffer offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Set, lFlag) == 12, "STradeDel_Set.lFlag offset");
const _: () = assert!(core::mem::size_of::<STradeDel_Get>() == 144, "STradeDel_Get size");
const _: () = assert!(core::mem::offset_of!(STradeDel_Get, lReturn) == 0, "STradeDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Get, szDes) == 4, "STradeDel_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Get, lGoodsID) == 132, "STradeDel_Get.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Get, lPrice) == 136, "STradeDel_Get.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Get, lNumber) == 140, "STradeDel_Get.lNumber offset");
const _: () = assert!(core::mem::offset_of!(STradeDel_Get, lLeftNumber) == 142, "STradeDel_Get.lLeftNumber offset");
const _: () = assert!(core::mem::size_of::<STradeAddEquip_Set>() == 131, "STradeAddEquip_Set size");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, lServerID) == 0, "STradeAddEquip_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, lActorID) == 1, "STradeAddEquip_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, lGoodsID) == 5, "STradeAddEquip_Set.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, lPrice) == 9, "STradeAddEquip_Set.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, ItemName) == 13, "STradeAddEquip_Set.ItemName offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, lStartTime) == 29, "STradeAddEquip_Set.lStartTime offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, lTime) == 33, "STradeAddEquip_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Set, GoodsBuffer) == 34, "STradeAddEquip_Set.GoodsBuffer offset");
const _: () = assert!(core::mem::size_of::<STradeAddEquip_Get>() == 136, "STradeAddEquip_Get size");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Get, lReturn) == 0, "STradeAddEquip_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Get, szDes) == 4, "STradeAddEquip_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeAddEquip_Get, lIndex) == 132, "STradeAddEquip_Get.lIndex offset");
const _: () = assert!(core::mem::size_of::<STradeGetEquip_Set>() == 1, "STradeGetEquip_Set size");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_Set, lServerID) == 0, "STradeGetEquip_Set.lServerID offset");
const _: () = assert!(core::mem::size_of::<STradeGetEquip_Get>() == 136, "STradeGetEquip_Get size");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_Get, lReturn) == 0, "STradeGetEquip_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_Get, szDes) == 4, "STradeGetEquip_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_Get, lNum) == 132, "STradeGetEquip_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<STradeGetEquip_GetSet>() == 136, "STradeGetEquip_GetSet size");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, lIndex) == 0, "STradeGetEquip_GetSet.lIndex offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, lActorID) == 4, "STradeGetEquip_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, szActorName) == 8, "STradeGetEquip_GetSet.szActorName offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, lGoodsID) == 26, "STradeGetEquip_GetSet.lGoodsID offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, lPrice) == 30, "STradeGetEquip_GetSet.lPrice offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, lStartTime) == 34, "STradeGetEquip_GetSet.lStartTime offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, lTime) == 38, "STradeGetEquip_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(STradeGetEquip_GetSet, GoodsBuffer) == 39, "STradeGetEquip_GetSet.GoodsBuffer offset");
const _: () = assert!(core::mem::size_of::<STradeDelEquip_Set>() == 4, "STradeDelEquip_Set size");
const _: () = assert!(core::mem::offset_of!(STradeDelEquip_Set, lIndex) == 0, "STradeDelEquip_Set.lIndex offset");
const _: () = assert!(core::mem::size_of::<STradeDelEquip_Get>() == 132, "STradeDelEquip_Get size");
const _: () = assert!(core::mem::offset_of!(STradeDelEquip_Get, lReturn) == 0, "STradeDelEquip_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeDelEquip_Get, szDes) == 4, "STradeDelEquip_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<STradeRemoveEquipment_Set>() == 8, "STradeRemoveEquipment_Set size");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquipment_Set, lActorID) == 0, "STradeRemoveEquipment_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquipment_Set, lIndex) == 4, "STradeRemoveEquipment_Set.lIndex offset");
const _: () = assert!(core::mem::size_of::<STradeRemoveEquipment_Get>() == 132, "STradeRemoveEquipment_Get size");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquipment_Get, lReturn) == 0, "STradeRemoveEquipment_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(STradeRemoveEquipment_Get, szDes) == 4, "STradeRemoveEquipment_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadIndex_Set>() == 2, "SReqHouseLoadIndex_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_Set, nDynamciID) == 0, "SReqHouseLoadIndex_Set.nDynamciID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadIndex_Get>() == 136, "SReqHouseLoadIndex_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_Get, lReturn) == 0, "SReqHouseLoadIndex_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_Get, szDes) == 4, "SReqHouseLoadIndex_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_Get, lNum) == 132, "SReqHouseLoadIndex_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadIndex_GetSet>() == 52, "SReqHouseLoadIndex_GetSet size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nPrimaryKey) == 0, "SReqHouseLoadIndex_GetSet.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nEntryID) == 4, "SReqHouseLoadIndex_GetSet.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nDynamicID) == 6, "SReqHouseLoadIndex_GetSet.nDynamicID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nHouseKey) == 8, "SReqHouseLoadIndex_GetSet.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nStatusKey) == 10, "SReqHouseLoadIndex_GetSet.nStatusKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nActorID) == 12, "SReqHouseLoadIndex_GetSet.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, szHouseName) == 16, "SReqHouseLoadIndex_GetSet.szHouseName offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nLevel) == 48, "SReqHouseLoadIndex_GetSet.nLevel offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndex_GetSet, nSexID) == 50, "SReqHouseLoadIndex_GetSet.nSexID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadActorData_Set>() == 4, "SReqHouseLoadActorData_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorData_Set, nPrimaryKey) == 0, "SReqHouseLoadActorData_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadActorData_Get>() == 3718, "SReqHouseLoadActorData_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorData_Get, lReturn) == 0, "SReqHouseLoadActorData_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorData_Get, szDes) == 4, "SReqHouseLoadActorData_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorData_Get, nDataLen) == 132, "SReqHouseLoadActorData_Get.nDataLen offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorData_Get, nData) == 134, "SReqHouseLoadActorData_Get.nData offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdateData_Set>() == 3636, "SReqHouseUpdateData_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nPrimaryKey) == 0, "SReqHouseUpdateData_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nEntryID) == 4, "SReqHouseUpdateData_Set.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nDynamicID) == 6, "SReqHouseUpdateData_Set.nDynamicID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nHouseKey) == 8, "SReqHouseUpdateData_Set.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nStatusKey) == 10, "SReqHouseUpdateData_Set.nStatusKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nActorID) == 12, "SReqHouseUpdateData_Set.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, szHouseName) == 16, "SReqHouseUpdateData_Set.szHouseName offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nLevel) == 48, "SReqHouseUpdateData_Set.nLevel offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nDataLen) == 50, "SReqHouseUpdateData_Set.nDataLen offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Set, nData) == 52, "SReqHouseUpdateData_Set.nData offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdateData_Get>() == 132, "SReqHouseUpdateData_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Get, lReturn) == 0, "SReqHouseUpdateData_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateData_Get, szDes) == 4, "SReqHouseUpdateData_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqHouseAddNewData_Set>() == 46, "SReqHouseAddNewData_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, nEntryID) == 0, "SReqHouseAddNewData_Set.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, nDynamicID) == 2, "SReqHouseAddNewData_Set.nDynamicID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, nHouseKey) == 4, "SReqHouseAddNewData_Set.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, nStatusKey) == 6, "SReqHouseAddNewData_Set.nStatusKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, nActorID) == 8, "SReqHouseAddNewData_Set.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, szHouseName) == 12, "SReqHouseAddNewData_Set.szHouseName offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Set, nLevel) == 44, "SReqHouseAddNewData_Set.nLevel offset");
const _: () = assert!(core::mem::size_of::<SReqHouseAddNewData_Get>() == 136, "SReqHouseAddNewData_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Get, lReturn) == 0, "SReqHouseAddNewData_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Get, szDes) == 4, "SReqHouseAddNewData_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewData_Get, nPrimaryKey) == 132, "SReqHouseAddNewData_Get.nPrimaryKey offset");
const _: () = assert!(core::mem::size_of::<SReqHouseDestoryData_Set>() == 14, "SReqHouseDestoryData_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Set, nPrimaryKey) == 0, "SReqHouseDestoryData_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Set, nHouseKey) == 4, "SReqHouseDestoryData_Set.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Set, nDynamicID) == 6, "SReqHouseDestoryData_Set.nDynamicID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Set, nEntryID) == 8, "SReqHouseDestoryData_Set.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Set, lActorID) == 10, "SReqHouseDestoryData_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseDestoryData_Get>() == 132, "SReqHouseDestoryData_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Get, lReturn) == 0, "SReqHouseDestoryData_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryData_Get, szDes) == 4, "SReqHouseDestoryData_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqHouseAddEntry_Set>() == 22, "SReqHouseAddEntry_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nEntryID) == 0, "SReqHouseAddEntry_Set.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nServerID) == 2, "SReqHouseAddEntry_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nPrimaryKey) == 4, "SReqHouseAddEntry_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nOwnerActorID) == 8, "SReqHouseAddEntry_Set.nOwnerActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nStartDate) == 12, "SReqHouseAddEntry_Set.nStartDate offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nValueDays) == 16, "SReqHouseAddEntry_Set.nValueDays offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nDelayFlag) == 20, "SReqHouseAddEntry_Set.nDelayFlag offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Set, nIsUsed) == 21, "SReqHouseAddEntry_Set.nIsUsed offset");
const _: () = assert!(core::mem::size_of::<SReqHouseAddEntry_Get>() == 136, "SReqHouseAddEntry_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Get, lReturn) == 0, "SReqHouseAddEntry_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Get, szDes) == 4, "SReqHouseAddEntry_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddEntry_Get, nDoorSerialID) == 132, "SReqHouseAddEntry_Get.nDoorSerialID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadEntry_Set>() == 6, "SReqHouseLoadEntry_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_Set, nServerID) == 0, "SReqHouseLoadEntry_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_Set, nDoorSerialID) == 2, "SReqHouseLoadEntry_Set.nDoorSerialID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadEntry_Get>() == 136, "SReqHouseLoadEntry_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_Get, lReturn) == 0, "SReqHouseLoadEntry_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_Get, szDes) == 4, "SReqHouseLoadEntry_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_Get, lNum) == 132, "SReqHouseLoadEntry_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadEntry_GetSet>() == 28, "SReqHouseLoadEntry_GetSet size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nDoorSerialID) == 0, "SReqHouseLoadEntry_GetSet.nDoorSerialID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nEntryID) == 4, "SReqHouseLoadEntry_GetSet.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nServerID) == 6, "SReqHouseLoadEntry_GetSet.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nPrimaryKey) == 8, "SReqHouseLoadEntry_GetSet.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nOwnerActorID) == 12, "SReqHouseLoadEntry_GetSet.nOwnerActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nStartDate) == 16, "SReqHouseLoadEntry_GetSet.nStartDate offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nValueDays) == 20, "SReqHouseLoadEntry_GetSet.nValueDays offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nDelayFlag) == 24, "SReqHouseLoadEntry_GetSet.nDelayFlag offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nIsUsed) == 25, "SReqHouseLoadEntry_GetSet.nIsUsed offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadEntry_GetSet, nAttachSvrID) == 26, "SReqHouseLoadEntry_GetSet.nAttachSvrID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseRemoveEntry_Set>() == 8, "SReqHouseRemoveEntry_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Set, nDoorSerialID) == 0, "SReqHouseRemoveEntry_Set.nDoorSerialID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Set, nActorID) == 4, "SReqHouseRemoveEntry_Set.nActorID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseRemoveEntry_Get>() == 154, "SReqHouseRemoveEntry_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, lReturn) == 0, "SReqHouseRemoveEntry_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, szDes) == 4, "SReqHouseRemoveEntry_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nEntryID) == 132, "SReqHouseRemoveEntry_Get.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nServerID) == 134, "SReqHouseRemoveEntry_Get.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nPrimaryKey) == 136, "SReqHouseRemoveEntry_Get.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nOwnerActorID) == 140, "SReqHouseRemoveEntry_Get.nOwnerActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nStartDate) == 144, "SReqHouseRemoveEntry_Get.nStartDate offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nValueDays) == 148, "SReqHouseRemoveEntry_Get.nValueDays offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nDelayFlag) == 152, "SReqHouseRemoveEntry_Get.nDelayFlag offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseRemoveEntry_Get, nIsUsed) == 153, "SReqHouseRemoveEntry_Get.nIsUsed offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdateEntry_Set>() == 26, "SReqHouseUpdateEntry_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nDoorSerialID) == 0, "SReqHouseUpdateEntry_Set.nDoorSerialID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nEntryID) == 4, "SReqHouseUpdateEntry_Set.nEntryID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nServerID) == 6, "SReqHouseUpdateEntry_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nPrimaryKey) == 8, "SReqHouseUpdateEntry_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nOwnerActorID) == 12, "SReqHouseUpdateEntry_Set.nOwnerActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nStartDate) == 16, "SReqHouseUpdateEntry_Set.nStartDate offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nValueDays) == 20, "SReqHouseUpdateEntry_Set.nValueDays offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nDelayFlag) == 24, "SReqHouseUpdateEntry_Set.nDelayFlag offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Set, nIsUsed) == 25, "SReqHouseUpdateEntry_Set.nIsUsed offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdateEntry_Get>() == 132, "SReqHouseUpdateEntry_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Get, lReturn) == 0, "SReqHouseUpdateEntry_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateEntry_Get, szDes) == 4, "SReqHouseUpdateEntry_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAdd_Set>() == 58, "SConsortiaAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, szConsortiaName) == 0, "SConsortiaAdd_Set.szConsortiaName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, lServerID) == 18, "SConsortiaAdd_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, lCdrActorID) == 19, "SConsortiaAdd_Set.lCdrActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, lIcon) == 23, "SConsortiaAdd_Set.lIcon offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, lDependencyID) == 24, "SConsortiaAdd_Set.lDependencyID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, lTime) == 28, "SConsortiaAdd_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, lPopularity) == 32, "SConsortiaAdd_Set.lPopularity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, nWeekActivity) == 36, "SConsortiaAdd_Set.nWeekActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Set, szName) == 40, "SConsortiaAdd_Set.szName offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAdd_Get>() == 136, "SConsortiaAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Get, lReturn) == 0, "SConsortiaAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Get, szDes) == 4, "SConsortiaAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAdd_Get, lConsortiaId) == 132, "SConsortiaAdd_Get.lConsortiaId offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelete_Set>() == 137, "SConsortiaDelete_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelete_Set, lCdrActorID) == 0, "SConsortiaDelete_Set.lCdrActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelete_Set, lConsortiaID) == 4, "SConsortiaDelete_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelete_Set, lServerID) == 8, "SConsortiaDelete_Set.lServerID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelete_Set, szReason) == 9, "SConsortiaDelete_Set.szReason offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelete_Get>() == 132, "SConsortiaDelete_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelete_Get, lReturn) == 0, "SConsortiaDelete_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelete_Get, szDes) == 4, "SConsortiaDelete_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaGetList_Set>() == 1, "SConsortiaGetList_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_Set, lServerID) == 0, "SConsortiaGetList_Set.lServerID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaGetList_Get>() == 136, "SConsortiaGetList_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_Get, lReturn) == 0, "SConsortiaGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_Get, szDes) == 4, "SConsortiaGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_Get, lNum) == 132, "SConsortiaGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaGetList_GetSet>() == 1040, "SConsortiaGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lConsortiaID) == 0, "SConsortiaGetList_GetSet.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, szConsortiaName) == 4, "SConsortiaGetList_GetSet.szConsortiaName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lCdrActorID) == 22, "SConsortiaGetList_GetSet.lCdrActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, szCdrActorName) == 26, "SConsortiaGetList_GetSet.szCdrActorName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lIcon) == 44, "SConsortiaGetList_GetSet.lIcon offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lDependencyID) == 45, "SConsortiaGetList_GetSet.lDependencyID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lTime) == 49, "SConsortiaGetList_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, szBulletin) == 53, "SConsortiaGetList_GetSet.szBulletin offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lMoney) == 453, "SConsortiaGetList_GetSet.lMoney offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lExp) == 457, "SConsortiaGetList_GetSet.lExp offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lPopularity) == 461, "SConsortiaGetList_GetSet.lPopularity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lLevel) == 465, "SConsortiaGetList_GetSet.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lBattle) == 466, "SConsortiaGetList_GetSet.lBattle offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lBattle2) == 467, "SConsortiaGetList_GetSet.lBattle2 offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lBattle3) == 468, "SConsortiaGetList_GetSet.lBattle3 offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lMercenaryNum) == 469, "SConsortiaGetList_GetSet.lMercenaryNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lCorpsNum) == 470, "SConsortiaGetList_GetSet.lCorpsNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lIncrMercenaryNum) == 471, "SConsortiaGetList_GetSet.lIncrMercenaryNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lIncrCorpsNum) == 472, "SConsortiaGetList_GetSet.lIncrCorpsNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, SkillBuf) == 473, "SConsortiaGetList_GetSet.SkillBuf offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lSkillMaxNum) == 773, "SConsortiaGetList_GetSet.lSkillMaxNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lSkillVelocity) == 774, "SConsortiaGetList_GetSet.lSkillVelocity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lSkillExpend) == 776, "SConsortiaGetList_GetSet.lSkillExpend offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lCamp) == 777, "SConsortiaGetList_GetSet.lCamp offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, SigBuff) == 778, "SConsortiaGetList_GetSet.SigBuff offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, nWeekActivity) == 1024, "SConsortiaGetList_GetSet.nWeekActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lOfflineTime) == 1028, "SConsortiaGetList_GetSet.lOfflineTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lAllyConIDFst) == 1032, "SConsortiaGetList_GetSet.lAllyConIDFst offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetList_GetSet, lAllyConIDSec) == 1036, "SConsortiaGetList_GetSet.lAllyConIDSec offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddMember_Set>() == 26, "SConsortiaAddMember_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddMember_Set, lConsortiaID) == 0, "SConsortiaAddMember_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddMember_Set, lActorID) == 4, "SConsortiaAddMember_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddMember_Set, szName) == 8, "SConsortiaAddMember_Set.szName offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddMember_Get>() == 132, "SConsortiaAddMember_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddMember_Get, lReturn) == 0, "SConsortiaAddMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddMember_Get, szDes) == 4, "SConsortiaAddMember_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelMember_Set>() == 8, "SConsortiaDelMember_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelMember_Set, lConsortiaID) == 0, "SConsortiaDelMember_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelMember_Set, lActorID) == 4, "SConsortiaDelMember_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelMember_Get>() == 132, "SConsortiaDelMember_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelMember_Get, lReturn) == 0, "SConsortiaDelMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelMember_Get, szDes) == 4, "SConsortiaDelMember_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaGetMember_Set>() == 4, "SConsortiaGetMember_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_Set, lConsortiaID) == 0, "SConsortiaGetMember_Set.lConsortiaID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaGetMember_Get>() == 136, "SConsortiaGetMember_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_Get, lReturn) == 0, "SConsortiaGetMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_Get, szDes) == 4, "SConsortiaGetMember_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_Get, lNum) == 132, "SConsortiaGetMember_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaGetMember_GetSet>() == 43, "SConsortiaGetMember_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, lActorID) == 0, "SConsortiaGetMember_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, lConsortiaID) == 4, "SConsortiaGetMember_GetSet.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, szActorName) == 8, "SConsortiaGetMember_GetSet.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, lLevel) == 26, "SConsortiaGetMember_GetSet.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, lActivity) == 27, "SConsortiaGetMember_GetSet.lActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, lContribute) == 31, "SConsortiaGetMember_GetSet.lContribute offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, nPositonID) == 35, "SConsortiaGetMember_GetSet.nPositonID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaGetMember_GetSet, nNameID) == 39, "SConsortiaGetMember_GetSet.nNameID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaUpdate_Set>() == 1040, "SConsortiaUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lConsortiaID) == 0, "SConsortiaUpdate_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, szConsortiaName) == 4, "SConsortiaUpdate_Set.szConsortiaName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lCdrActorID) == 22, "SConsortiaUpdate_Set.lCdrActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, szCdrActorName) == 26, "SConsortiaUpdate_Set.szCdrActorName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lIcon) == 44, "SConsortiaUpdate_Set.lIcon offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lDependencyID) == 45, "SConsortiaUpdate_Set.lDependencyID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lTime) == 49, "SConsortiaUpdate_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, szBulletin) == 53, "SConsortiaUpdate_Set.szBulletin offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lMoney) == 453, "SConsortiaUpdate_Set.lMoney offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lExp) == 457, "SConsortiaUpdate_Set.lExp offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lPopularity) == 461, "SConsortiaUpdate_Set.lPopularity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lLevel) == 465, "SConsortiaUpdate_Set.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lBattle) == 466, "SConsortiaUpdate_Set.lBattle offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lBattle2) == 467, "SConsortiaUpdate_Set.lBattle2 offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lBattle3) == 468, "SConsortiaUpdate_Set.lBattle3 offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lMercenaryNum) == 469, "SConsortiaUpdate_Set.lMercenaryNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lCorpsNum) == 470, "SConsortiaUpdate_Set.lCorpsNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lIncrMercenaryNum) == 471, "SConsortiaUpdate_Set.lIncrMercenaryNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lIncrCorpsNum) == 472, "SConsortiaUpdate_Set.lIncrCorpsNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, SkillBuf) == 473, "SConsortiaUpdate_Set.SkillBuf offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lSkillMaxNum) == 773, "SConsortiaUpdate_Set.lSkillMaxNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lSkillVelocity) == 774, "SConsortiaUpdate_Set.lSkillVelocity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lSkillExpend) == 776, "SConsortiaUpdate_Set.lSkillExpend offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lCamp) == 777, "SConsortiaUpdate_Set.lCamp offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, SigBuff) == 778, "SConsortiaUpdate_Set.SigBuff offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, nWeekActivity) == 1024, "SConsortiaUpdate_Set.nWeekActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lOfflineTime) == 1028, "SConsortiaUpdate_Set.lOfflineTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lAllyConIDFst) == 1032, "SConsortiaUpdate_Set.lAllyConIDFst offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Set, lAllyConIDSec) == 1036, "SConsortiaUpdate_Set.lAllyConIDSec offset");
const _: () = assert!(core::mem::size_of::<SConsortiaUpdate_Get>() == 132, "SConsortiaUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Get, lReturn) == 0, "SConsortiaUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdate_Get, szDes) == 4, "SConsortiaUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaUpdateMem_Set>() == 24, "SConsortiaUpdateMem_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Set, lActorID) == 0, "SConsortiaUpdateMem_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Set, lConsortiaID) == 4, "SConsortiaUpdateMem_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Set, lActivity) == 8, "SConsortiaUpdateMem_Set.lActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Set, lContribute) == 12, "SConsortiaUpdateMem_Set.lContribute offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Set, nPositonID) == 16, "SConsortiaUpdateMem_Set.nPositonID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Set, nNameID) == 20, "SConsortiaUpdateMem_Set.nNameID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaUpdateMem_Get>() == 132, "SConsortiaUpdateMem_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Get, lReturn) == 0, "SConsortiaUpdateMem_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaUpdateMem_Get, szDes) == 4, "SConsortiaUpdateMem_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SPointGetCenter_Set>() == 4, "SPointGetCenter_Set size");
const _: () = assert!(core::mem::offset_of!(SPointGetCenter_Set, lUserID) == 0, "SPointGetCenter_Set.lUserID offset");
const _: () = assert!(core::mem::size_of::<SPointGetCenter_Get>() == 136, "SPointGetCenter_Get size");
const _: () = assert!(core::mem::offset_of!(SPointGetCenter_Get, lReturn) == 0, "SPointGetCenter_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointGetCenter_Get, szDes) == 4, "SPointGetCenter_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointGetCenter_Get, lPointNum) == 132, "SPointGetCenter_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointGetWorld_Set>() == 4, "SPointGetWorld_Set size");
const _: () = assert!(core::mem::offset_of!(SPointGetWorld_Set, lUserID) == 0, "SPointGetWorld_Set.lUserID offset");
const _: () = assert!(core::mem::size_of::<SPointGetWorld_Get>() == 136, "SPointGetWorld_Get size");
const _: () = assert!(core::mem::offset_of!(SPointGetWorld_Get, lReturn) == 0, "SPointGetWorld_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointGetWorld_Get, szDes) == 4, "SPointGetWorld_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointGetWorld_Get, lPointNum) == 132, "SPointGetWorld_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointUse_Set>() == 50, "SPointUse_Set size");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, lUserID) == 0, "SPointUse_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, lActorID) == 4, "SPointUse_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, lType) == 8, "SPointUse_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, lPara1) == 12, "SPointUse_Set.lPara1 offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, lPara2) == 16, "SPointUse_Set.lPara2 offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, lUseNum) == 20, "SPointUse_Set.lUseNum offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, UIDBuffer) == 24, "SPointUse_Set.UIDBuffer offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Set, szIP) == 34, "SPointUse_Set.szIP offset");
const _: () = assert!(core::mem::size_of::<SPointUse_Get>() == 136, "SPointUse_Get size");
const _: () = assert!(core::mem::offset_of!(SPointUse_Get, lReturn) == 0, "SPointUse_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Get, szDes) == 4, "SPointUse_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointUse_Get, lPointNum) == 132, "SPointUse_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointBourseSell_Set>() == 28, "SPointBourseSell_Set size");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, lUserID) == 0, "SPointBourseSell_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, lActorID) == 4, "SPointBourseSell_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, lSellNum) == 8, "SPointBourseSell_Set.lSellNum offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, lPrice) == 12, "SPointBourseSell_Set.lPrice offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, lTime) == 16, "SPointBourseSell_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, UIDBuffer) == 17, "SPointBourseSell_Set.UIDBuffer offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Set, lServerID) == 27, "SPointBourseSell_Set.lServerID offset");
const _: () = assert!(core::mem::size_of::<SPointBourseSell_Get>() == 140, "SPointBourseSell_Get size");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Get, lReturn) == 0, "SPointBourseSell_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Get, szDes) == 4, "SPointBourseSell_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Get, lPointNum) == 132, "SPointBourseSell_Get.lPointNum offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseSell_Get, RID) == 136, "SPointBourseSell_Get.RID offset");
const _: () = assert!(core::mem::size_of::<SPointBourseUndo_Set>() == 22, "SPointBourseUndo_Set size");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Set, lUserID) == 0, "SPointBourseUndo_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Set, lActorID) == 4, "SPointBourseUndo_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Set, RID) == 8, "SPointBourseUndo_Set.RID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Set, UIDBuffer) == 12, "SPointBourseUndo_Set.UIDBuffer offset");
const _: () = assert!(core::mem::size_of::<SPointBourseUndo_Get>() == 136, "SPointBourseUndo_Get size");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Get, lReturn) == 0, "SPointBourseUndo_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Get, szDes) == 4, "SPointBourseUndo_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseUndo_Get, lPointNum) == 132, "SPointBourseUndo_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointBourseBuy_Set>() == 30, "SPointBourseBuy_Set size");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Set, lUserID_Sell) == 0, "SPointBourseBuy_Set.lUserID_Sell offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Set, lActorID_Sell) == 4, "SPointBourseBuy_Set.lActorID_Sell offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Set, lUserID_Buy) == 8, "SPointBourseBuy_Set.lUserID_Buy offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Set, lActorID_Buy) == 12, "SPointBourseBuy_Set.lActorID_Buy offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Set, RID) == 16, "SPointBourseBuy_Set.RID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Set, UIDBuffer) == 20, "SPointBourseBuy_Set.UIDBuffer offset");
const _: () = assert!(core::mem::size_of::<SPointBourseBuy_Get>() == 136, "SPointBourseBuy_Get size");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Get, lReturn) == 0, "SPointBourseBuy_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Get, szDes) == 4, "SPointBourseBuy_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseBuy_Get, lPointNum) == 132, "SPointBourseBuy_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointCenterUse_Set>() == 79, "SPointCenterUse_Set size");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Set, lUserID) == 0, "SPointCenterUse_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Set, lActorID) == 4, "SPointCenterUse_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Set, lUseNum) == 8, "SPointCenterUse_Set.lUseNum offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Set, PSWBuffer) == 12, "SPointCenterUse_Set.PSWBuffer offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Set, UIDBuffer) == 53, "SPointCenterUse_Set.UIDBuffer offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Set, szGameWorld) == 63, "SPointCenterUse_Set.szGameWorld offset");
const _: () = assert!(core::mem::size_of::<SPointCenterUse_Get>() == 152, "SPointCenterUse_Get size");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Get, lReturn) == 0, "SPointCenterUse_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Get, szDes) == 4, "SPointCenterUse_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Get, GUIDBuffer) == 132, "SPointCenterUse_Get.GUIDBuffer offset");
const _: () = assert!(core::mem::offset_of!(SPointCenterUse_Get, lPointNum) == 148, "SPointCenterUse_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointWorldAdd_Set>() == 38, "SPointWorldAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Set, lUserID) == 0, "SPointWorldAdd_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Set, lActorID) == 4, "SPointWorldAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Set, lAddNum) == 8, "SPointWorldAdd_Set.lAddNum offset");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Set, GUIDBuffer) == 12, "SPointWorldAdd_Set.GUIDBuffer offset");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Set, UIDBuffer) == 28, "SPointWorldAdd_Set.UIDBuffer offset");
const _: () = assert!(core::mem::size_of::<SPointWorldAdd_Get>() == 136, "SPointWorldAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Get, lReturn) == 0, "SPointWorldAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Get, szDes) == 4, "SPointWorldAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointWorldAdd_Get, lPointNum) == 132, "SPointWorldAdd_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointBourseList_Set>() == 1, "SPointBourseList_Set size");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_Set, lServerID) == 0, "SPointBourseList_Set.lServerID offset");
const _: () = assert!(core::mem::size_of::<SPointBourseList_Get>() == 136, "SPointBourseList_Get size");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_Get, lReturn) == 0, "SPointBourseList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_Get, szDes) == 4, "SPointBourseList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_Get, lNum) == 132, "SPointBourseList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SPointBourseList_GetSet>() == 43, "SPointBourseList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, RID) == 0, "SPointBourseList_GetSet.RID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, lUserID) == 4, "SPointBourseList_GetSet.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, lActorID) == 8, "SPointBourseList_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, lSellNum) == 12, "SPointBourseList_GetSet.lSellNum offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, lPrice) == 16, "SPointBourseList_GetSet.lPrice offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, lStartTime) == 20, "SPointBourseList_GetSet.lStartTime offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, lTime) == 24, "SPointBourseList_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(SPointBourseList_GetSet, szActorName) == 25, "SPointBourseList_GetSet.szActorName offset");
const _: () = assert!(core::mem::size_of::<SMonitorMonster_Set>() == 3604, "SMonitorMonster_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorMonster_Set, lNum) == 0, "SMonitorMonster_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorMonster_Set, MonsterBuf) == 4, "SMonitorMonster_Set.MonsterBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorMonster_Get>() == 132, "SMonitorMonster_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorMonster_Get, lReturn) == 0, "SMonitorMonster_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorMonster_Get, szDes) == 4, "SMonitorMonster_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorLevel_Set>() == 23, "SMonitorLevel_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lActorID) == 0, "SMonitorLevel_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lLevel) == 4, "SMonitorLevel_Set.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lHeroType1) == 5, "SMonitorLevel_Set.lHeroType1 offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lHeroType2) == 6, "SMonitorLevel_Set.lHeroType2 offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lTime) == 7, "SMonitorLevel_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lOverflowExp) == 11, "SMonitorLevel_Set.lOverflowExp offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lConsumeExp) == 15, "SMonitorLevel_Set.lConsumeExp offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Set, lConsumeSliver) == 19, "SMonitorLevel_Set.lConsumeSliver offset");
const _: () = assert!(core::mem::size_of::<SMonitorLevel_Get>() == 132, "SMonitorLevel_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Get, lReturn) == 0, "SMonitorLevel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorLevel_Get, szDes) == 4, "SMonitorLevel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorGoodsCreate_Set>() == 3604, "SMonitorGoodsCreate_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsCreate_Set, lNum) == 0, "SMonitorGoodsCreate_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsCreate_Set, GoodsBuf) == 4, "SMonitorGoodsCreate_Set.GoodsBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorGoodsCreate_Get>() == 132, "SMonitorGoodsCreate_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsCreate_Get, lReturn) == 0, "SMonitorGoodsCreate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsCreate_Get, szDes) == 4, "SMonitorGoodsCreate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorGoodsDestroy_Set>() == 3604, "SMonitorGoodsDestroy_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsDestroy_Set, lNum) == 0, "SMonitorGoodsDestroy_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsDestroy_Set, GoodsBuf) == 4, "SMonitorGoodsDestroy_Set.GoodsBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorGoodsDestroy_Get>() == 132, "SMonitorGoodsDestroy_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsDestroy_Get, lReturn) == 0, "SMonitorGoodsDestroy_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorGoodsDestroy_Get, szDes) == 4, "SMonitorGoodsDestroy_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorTask_Set>() == 3604, "SMonitorTask_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorTask_Set, lNum) == 0, "SMonitorTask_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorTask_Set, TaskBuf) == 4, "SMonitorTask_Set.TaskBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorTask_Get>() == 132, "SMonitorTask_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorTask_Get, lReturn) == 0, "SMonitorTask_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorTask_Get, szDes) == 4, "SMonitorTask_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorBattle_Set>() == 3604, "SMonitorBattle_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorBattle_Set, lNum) == 0, "SMonitorBattle_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorBattle_Set, TaskBuf) == 4, "SMonitorBattle_Set.TaskBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorBattle_Get>() == 132, "SMonitorBattle_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorBattle_Get, lReturn) == 0, "SMonitorBattle_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorBattle_Get, szDes) == 4, "SMonitorBattle_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorMoraleGoodsBuy_Set>() == 3604, "SMonitorMoraleGoodsBuy_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorMoraleGoodsBuy_Set, lNum) == 0, "SMonitorMoraleGoodsBuy_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorMoraleGoodsBuy_Set, MoraleGoodsBuf) == 4, "SMonitorMoraleGoodsBuy_Set.MoraleGoodsBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorMoraleGoodsBuy_Get>() == 132, "SMonitorMoraleGoodsBuy_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorMoraleGoodsBuy_Get, lReturn) == 0, "SMonitorMoraleGoodsBuy_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorMoraleGoodsBuy_Get, szDes) == 4, "SMonitorMoraleGoodsBuy_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorGameData_Set>() == 3970, "SMonitorGameData_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorGameData_Set, shNum) == 0, "SMonitorGameData_Set.shNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorGameData_Set, MoraleGoodsBuf) == 2, "SMonitorGameData_Set.MoraleGoodsBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorGameData_Get>() == 132, "SMonitorGameData_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorGameData_Get, lReturn) == 0, "SMonitorGameData_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorGameData_Get, szDes) == 4, "SMonitorGameData_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SSelectStatistics_Set>() == 45, "SSelectStatistics_Set size");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Set, lActorID) == 0, "SSelectStatistics_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Set, nRankType) == 4, "SSelectStatistics_Set.nRankType offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Set, lTopValue) == 5, "SSelectStatistics_Set.lTopValue offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Set, nStatDate) == 9, "SSelectStatistics_Set.nStatDate offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Set, szLuaCallback) == 13, "SSelectStatistics_Set.szLuaCallback offset");
const _: () = assert!(core::mem::size_of::<SSelectStatistics_Get>() == 136, "SSelectStatistics_Get size");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Get, lReturn) == 0, "SSelectStatistics_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Get, szDes) == 4, "SSelectStatistics_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_Get, nNum) == 132, "SSelectStatistics_Get.nNum offset");
const _: () = assert!(core::mem::size_of::<SSelectStatistics_GetSet>() == 133, "SSelectStatistics_GetSet size");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nCampID) == 0, "SSelectStatistics_GetSet.nCampID offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nExpLevel) == 1, "SSelectStatistics_GetSet.nExpLevel offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nUserID) == 5, "SSelectStatistics_GetSet.nUserID offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nActorID) == 9, "SSelectStatistics_GetSet.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, szActorName) == 13, "SSelectStatistics_GetSet.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nActiveValue) == 45, "SSelectStatistics_GetSet.nActiveValue offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nRankSerial) == 49, "SSelectStatistics_GetSet.nRankSerial offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nRankValue) == 53, "SSelectStatistics_GetSet.nRankValue offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nDynamicValue1) == 57, "SSelectStatistics_GetSet.nDynamicValue1 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nDynamicValue2) == 61, "SSelectStatistics_GetSet.nDynamicValue2 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, nDynamicValue3) == 65, "SSelectStatistics_GetSet.nDynamicValue3 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatistics_GetSet, szText) == 69, "SSelectStatistics_GetSet.szText offset");
const _: () = assert!(core::mem::size_of::<SGetInfoByActorName_Set>() == 18, "SGetInfoByActorName_Set size");
const _: () = assert!(core::mem::offset_of!(SGetInfoByActorName_Set, szActorName) == 0, "SGetInfoByActorName_Set.szActorName offset");
const _: () = assert!(core::mem::size_of::<SGetInfoByActorName_Get>() == 160, "SGetInfoByActorName_Get size");
const _: () = assert!(core::mem::offset_of!(SGetInfoByActorName_Get, lReturn) == 0, "SGetInfoByActorName_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SGetInfoByActorName_Get, szDes) == 4, "SGetInfoByActorName_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SGetInfoByActorName_Get, lUserID) == 132, "SGetInfoByActorName_Get.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SGetInfoByActorName_Get, lActorID) == 136, "SGetInfoByActorName_Get.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SGetInfoByActorName_Get, Buff) == 140, "SGetInfoByActorName_Get.Buff offset");
const _: () = assert!(core::mem::size_of::<SMonitorActorValue_Set>() == 51, "SMonitorActorValue_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lActorId) == 0, "SMonitorActorValue_Set.lActorId offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lReserveId) == 4, "SMonitorActorValue_Set.lReserveId offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lValueType) == 8, "SMonitorActorValue_Set.lValueType offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lNum) == 9, "SMonitorActorValue_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lOpType) == 13, "SMonitorActorValue_Set.lOpType offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lApproach) == 14, "SMonitorActorValue_Set.lApproach offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, lReserveTime) == 15, "SMonitorActorValue_Set.lReserveTime offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Set, szDesc) == 19, "SMonitorActorValue_Set.szDesc offset");
const _: () = assert!(core::mem::size_of::<SMonitorActorValue_Get>() == 132, "SMonitorActorValue_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Get, lReturn) == 0, "SMonitorActorValue_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorValue_Get, szDes) == 4, "SMonitorActorValue_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorActorGoods_Set>() == 150, "SMonitorActorGoods_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lGoodsId) == 0, "SMonitorActorGoods_Set.lGoodsId offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lGoodsNum) == 4, "SMonitorActorGoods_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, szExclusiveId) == 8, "SMonitorActorGoods_Set.szExclusiveId offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lMapID) == 24, "SMonitorActorGoods_Set.lMapID offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lLocX) == 26, "SMonitorActorGoods_Set.lLocX offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lLocY) == 28, "SMonitorActorGoods_Set.lLocY offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lFrom) == 30, "SMonitorActorGoods_Set.lFrom offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lFromType) == 34, "SMonitorActorGoods_Set.lFromType offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lTo) == 35, "SMonitorActorGoods_Set.lTo offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lToType) == 39, "SMonitorActorGoods_Set.lToType offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lApproach) == 40, "SMonitorActorGoods_Set.lApproach offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, aAssoc) == 41, "SMonitorActorGoods_Set.aAssoc offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lCurEndure) == 57, "SMonitorActorGoods_Set.lCurEndure offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lMaxCurEndure) == 59, "SMonitorActorGoods_Set.lMaxCurEndure offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lEffectbuffer) == 61, "SMonitorActorGoods_Set.lEffectbuffer offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lSmeltLevel) == 87, "SMonitorActorGoods_Set.lSmeltLevel offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lReserve) == 88, "SMonitorActorGoods_Set.lReserve offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lFlag) == 90, "SMonitorActorGoods_Set.lFlag offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lTradeCount) == 91, "SMonitorActorGoods_Set.lTradeCount offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lTime) == 92, "SMonitorActorGoods_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, szDesc) == 96, "SMonitorActorGoods_Set.szDesc offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, lTradeMoneyNum) == 112, "SMonitorActorGoods_Set.lTradeMoneyNum offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, szMaker) == 116, "SMonitorActorGoods_Set.szMaker offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Set, AdditionalBuf) == 134, "SMonitorActorGoods_Set.AdditionalBuf offset");
const _: () = assert!(core::mem::size_of::<SMonitorActorGoods_Get>() == 132, "SMonitorActorGoods_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Get, lReturn) == 0, "SMonitorActorGoods_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorActorGoods_Get, szDes) == 4, "SMonitorActorGoods_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMonitorWarning_Set>() == 133, "SMonitorWarning_Set size");
const _: () = assert!(core::mem::offset_of!(SMonitorWarning_Set, lType) == 0, "SMonitorWarning_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SMonitorWarning_Set, lActorID) == 1, "SMonitorWarning_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMonitorWarning_Set, szErrMsg) == 5, "SMonitorWarning_Set.szErrMsg offset");
const _: () = assert!(core::mem::size_of::<SMonitorWarning_Get>() == 132, "SMonitorWarning_Get size");
const _: () = assert!(core::mem::offset_of!(SMonitorWarning_Get, lReturn) == 0, "SMonitorWarning_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMonitorWarning_Get, szDes) == 4, "SMonitorWarning_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SManageForbidAccount_Set>() == 460, "SManageForbidAccount_Set size");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lActorID) == 0, "SManageForbidAccount_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lUserID) == 4, "SManageForbidAccount_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lGMActorID) == 8, "SManageForbidAccount_Set.lGMActorID offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lGMUserID) == 12, "SManageForbidAccount_Set.lGMUserID offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lPeriod) == 16, "SManageForbidAccount_Set.lPeriod offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, szWorldName) == 20, "SManageForbidAccount_Set.szWorldName offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, szDes) == 52, "SManageForbidAccount_Set.szDes offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lUserType) == 452, "SManageForbidAccount_Set.lUserType offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Set, lPeriodType) == 456, "SManageForbidAccount_Set.lPeriodType offset");
const _: () = assert!(core::mem::size_of::<SManageForbidAccount_Get>() == 132, "SManageForbidAccount_Get size");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Get, lReturn) == 0, "SManageForbidAccount_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SManageForbidAccount_Get, szDes) == 4, "SManageForbidAccount_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SPlayerGMCommand_Set>() == 488, "SPlayerGMCommand_Set size");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, lActorID) == 0, "SPlayerGMCommand_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, lUserID) == 4, "SPlayerGMCommand_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, lGMActorID) == 8, "SPlayerGMCommand_Set.lGMActorID offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, lGMUserID) == 12, "SPlayerGMCommand_Set.lGMUserID offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, szWorldName) == 16, "SPlayerGMCommand_Set.szWorldName offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, lOperationID) == 48, "SPlayerGMCommand_Set.lOperationID offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, lPeriod) == 52, "SPlayerGMCommand_Set.lPeriod offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, szGMName) == 56, "SPlayerGMCommand_Set.szGMName offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Set, szDes) == 88, "SPlayerGMCommand_Set.szDes offset");
const _: () = assert!(core::mem::size_of::<SPlayerGMCommand_Get>() == 132, "SPlayerGMCommand_Get size");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Get, lReturn) == 0, "SPlayerGMCommand_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPlayerGMCommand_Get, szDes) == 4, "SPlayerGMCommand_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<DB_S_Head>() == 8, "DB_S_Head size");
const _: () = assert!(core::mem::offset_of!(DB_S_Head, lServerID) == 0, "DB_S_Head.lServerID offset");
const _: () = assert!(core::mem::offset_of!(DB_S_Head, lMsgMain) == 4, "DB_S_Head.lMsgMain offset");
const _: () = assert!(core::mem::size_of::<SDomainLoad_Set>() == 2, "SDomainLoad_Set size");
const _: () = assert!(core::mem::offset_of!(SDomainLoad_Set, lMap) == 0, "SDomainLoad_Set.lMap offset");
const _: () = assert!(core::mem::size_of::<SDomainLoad_Get>() == 3933, "SDomainLoad_Get size");
const _: () = assert!(core::mem::offset_of!(SDomainLoad_Get, lReturn) == 0, "SDomainLoad_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SDomainLoad_Get, szDes) == 4, "SDomainLoad_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SDomainLoad_Get, lUsedDomainNum) == 132, "SDomainLoad_Get.lUsedDomainNum offset");
const _: () = assert!(core::mem::offset_of!(SDomainLoad_Get, DomainBuf) == 133, "SDomainLoad_Get.DomainBuf offset");
const _: () = assert!(core::mem::size_of::<SDomainSave_Set>() == 3803, "SDomainSave_Set size");
const _: () = assert!(core::mem::offset_of!(SDomainSave_Set, lMap) == 0, "SDomainSave_Set.lMap offset");
const _: () = assert!(core::mem::offset_of!(SDomainSave_Set, lUsedDomainNum) == 2, "SDomainSave_Set.lUsedDomainNum offset");
const _: () = assert!(core::mem::offset_of!(SDomainSave_Set, DomainBuf) == 3, "SDomainSave_Set.DomainBuf offset");
const _: () = assert!(core::mem::size_of::<SDomainSave_Get>() == 132, "SDomainSave_Get size");
const _: () = assert!(core::mem::offset_of!(SDomainSave_Get, lReturn) == 0, "SDomainSave_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SDomainSave_Get, szDes) == 4, "SDomainSave_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddAppl_Set>() == 17, "SConsortiaAddAppl_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Set, lConsortiaID) == 0, "SConsortiaAddAppl_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Set, lApplicantID) == 4, "SConsortiaAddAppl_Set.lApplicantID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Set, lTime) == 8, "SConsortiaAddAppl_Set.lTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Set, lLevel) == 12, "SConsortiaAddAppl_Set.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Set, lActivity) == 13, "SConsortiaAddAppl_Set.lActivity offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddAppl_Get>() == 136, "SConsortiaAddAppl_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Get, lReturn) == 0, "SConsortiaAddAppl_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Get, IsExist) == 4, "SConsortiaAddAppl_Get.IsExist offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddAppl_Get, szDes) == 8, "SConsortiaAddAppl_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelAppl_Set>() == 8, "SConsortiaDelAppl_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelAppl_Set, lConsortiaID) == 0, "SConsortiaDelAppl_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelAppl_Set, lApplicantID) == 4, "SConsortiaDelAppl_Set.lApplicantID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelAppl_Get>() == 132, "SConsortiaDelAppl_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelAppl_Get, lReturn) == 0, "SConsortiaDelAppl_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelAppl_Get, szDes) == 4, "SConsortiaDelAppl_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaApplList_Set>() == 4, "SConsortiaApplList_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_Set, lConsortiaID) == 0, "SConsortiaApplList_Set.lConsortiaID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaApplList_Get>() == 136, "SConsortiaApplList_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_Get, lReturn) == 0, "SConsortiaApplList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_Get, szDes) == 4, "SConsortiaApplList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_Get, lNum) == 132, "SConsortiaApplList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaApplList_GetSet>() == 32, "SConsortiaApplList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_GetSet, lApplicantID) == 0, "SConsortiaApplList_GetSet.lApplicantID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_GetSet, lTime) == 4, "SConsortiaApplList_GetSet.lTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_GetSet, szActorName) == 8, "SConsortiaApplList_GetSet.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_GetSet, lLevel) == 26, "SConsortiaApplList_GetSet.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_GetSet, lActivity) == 27, "SConsortiaApplList_GetSet.lActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaApplList_GetSet, lCamp) == 31, "SConsortiaApplList_GetSet.lCamp offset");
const _: () = assert!(core::mem::size_of::<SFeeQQPayLogGame_Set>() == 140, "SFeeQQPayLogGame_Set size");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, lUserID) == 0, "SFeeQQPayLogGame_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, lActorID) == 4, "SFeeQQPayLogGame_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, lQQ) == 8, "SFeeQQPayLogGame_Set.lQQ offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, lDeduct) == 12, "SFeeQQPayLogGame_Set.lDeduct offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, lBalance) == 16, "SFeeQQPayLogGame_Set.lBalance offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, szIndex) == 20, "SFeeQQPayLogGame_Set.szIndex offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, szIP) == 60, "SFeeQQPayLogGame_Set.szIP offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Set, szDesc) == 76, "SFeeQQPayLogGame_Set.szDesc offset");
const _: () = assert!(core::mem::size_of::<SFeeQQPayLogGame_Get>() == 136, "SFeeQQPayLogGame_Get size");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Get, lReturn) == 0, "SFeeQQPayLogGame_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Get, szDes) == 4, "SFeeQQPayLogGame_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SFeeQQPayLogGame_Get, lPointNum) == 132, "SFeeQQPayLogGame_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SAuctionAddGoods_Set>() == 212, "SAuctionAddGoods_Set size");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, byteAuctionID) == 0, "SAuctionAddGoods_Set.byteAuctionID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, szSellorName) == 16, "SAuctionAddGoods_Set.szSellorName offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwSellGoodsID) == 48, "SAuctionAddGoods_Set.dwSellGoodsID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwSellActorID) == 52, "SAuctionAddGoods_Set.dwSellActorID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwSellBaseMoney) == 56, "SAuctionAddGoods_Set.dwSellBaseMoney offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, byteRebootMode) == 60, "SAuctionAddGoods_Set.byteRebootMode offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, bytePayMode) == 61, "SAuctionAddGoods_Set.bytePayMode offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, byteSellMode) == 62, "SAuctionAddGoods_Set.byteSellMode offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, wBuyLowestLevel) == 63, "SAuctionAddGoods_Set.wBuyLowestLevel offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, wRiseMinRange) == 65, "SAuctionAddGoods_Set.wRiseMinRange offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, byteThingBuff) == 67, "SAuctionAddGoods_Set.byteThingBuff offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwSellLeftTime) == 164, "SAuctionAddGoods_Set.dwSellLeftTime offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwLastBuyerActorID) == 168, "SAuctionAddGoods_Set.dwLastBuyerActorID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwLastBuyerPayment) == 172, "SAuctionAddGoods_Set.dwLastBuyerPayment offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, dwLastBuyerServerID) == 176, "SAuctionAddGoods_Set.dwLastBuyerServerID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Set, szLastBuyerName) == 180, "SAuctionAddGoods_Set.szLastBuyerName offset");
const _: () = assert!(core::mem::size_of::<SAuctionAddGoods_Get>() == 132, "SAuctionAddGoods_Get size");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Get, lReturn) == 0, "SAuctionAddGoods_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SAuctionAddGoods_Get, szDes) == 4, "SAuctionAddGoods_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SAuctionDelGoods_Set>() == 16, "SAuctionDelGoods_Set size");
const _: () = assert!(core::mem::offset_of!(SAuctionDelGoods_Set, byteAuctionID) == 0, "SAuctionDelGoods_Set.byteAuctionID offset");
const _: () = assert!(core::mem::size_of::<SAuctionDelGoods_Get>() == 132, "SAuctionDelGoods_Get size");
const _: () = assert!(core::mem::offset_of!(SAuctionDelGoods_Get, lReturn) == 0, "SAuctionDelGoods_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SAuctionDelGoods_Get, szDes) == 4, "SAuctionDelGoods_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SAuctionUpdateGoods_Set>() == 64, "SAuctionUpdateGoods_Set size");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Set, byteAuctionID) == 0, "SAuctionUpdateGoods_Set.byteAuctionID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Set, dwSellLeftTime) == 16, "SAuctionUpdateGoods_Set.dwSellLeftTime offset");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Set, dwLastBuyerActorID) == 20, "SAuctionUpdateGoods_Set.dwLastBuyerActorID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Set, dwLastBuyerPayment) == 24, "SAuctionUpdateGoods_Set.dwLastBuyerPayment offset");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Set, dwLastBuyerServerID) == 28, "SAuctionUpdateGoods_Set.dwLastBuyerServerID offset");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Set, szLastBuyerName) == 32, "SAuctionUpdateGoods_Set.szLastBuyerName offset");
const _: () = assert!(core::mem::size_of::<SAuctionUpdateGoods_Get>() == 132, "SAuctionUpdateGoods_Get size");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Get, lReturn) == 0, "SAuctionUpdateGoods_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SAuctionUpdateGoods_Get, szDes) == 4, "SAuctionUpdateGoods_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SAuctionGetGoods_Set>() == 4, "SAuctionGetGoods_Set size");
const _: () = assert!(core::mem::offset_of!(SAuctionGetGoods_Set, dwParam) == 0, "SAuctionGetGoods_Set.dwParam offset");
const _: () = assert!(core::mem::size_of::<SAuctionGetGoods_Get>() == 136, "SAuctionGetGoods_Get size");
const _: () = assert!(core::mem::offset_of!(SAuctionGetGoods_Get, lReturn) == 0, "SAuctionGetGoods_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SAuctionGetGoods_Get, szDes) == 4, "SAuctionGetGoods_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SAuctionGetGoods_Get, dwGoodsNum) == 132, "SAuctionGetGoods_Get.dwGoodsNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddEnemy_Set>() == 8, "SConsortiaAddEnemy_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddEnemy_Set, lConsortiaID) == 0, "SConsortiaAddEnemy_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddEnemy_Set, lEnemyConID) == 4, "SConsortiaAddEnemy_Set.lEnemyConID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddEnemy_Get>() == 132, "SConsortiaAddEnemy_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddEnemy_Get, lReturn) == 0, "SConsortiaAddEnemy_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddEnemy_Get, szDes) == 4, "SConsortiaAddEnemy_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelEnemy_Set>() == 8, "SConsortiaDelEnemy_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelEnemy_Set, lConsortiaID) == 0, "SConsortiaDelEnemy_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelEnemy_Set, lEnemyConID) == 4, "SConsortiaDelEnemy_Set.lEnemyConID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelEnemy_Get>() == 132, "SConsortiaDelEnemy_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelEnemy_Get, lReturn) == 0, "SConsortiaDelEnemy_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelEnemy_Get, szDes) == 4, "SConsortiaDelEnemy_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaEnemyList_Set>() == 4, "SConsortiaEnemyList_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaEnemyList_Set, lParam) == 0, "SConsortiaEnemyList_Set.lParam offset");
const _: () = assert!(core::mem::size_of::<SConsortiaEnemyList_Get>() == 136, "SConsortiaEnemyList_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaEnemyList_Get, lReturn) == 0, "SConsortiaEnemyList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaEnemyList_Get, szDes) == 4, "SConsortiaEnemyList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaEnemyList_Get, lNum) == 132, "SConsortiaEnemyList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaEnemyList_GetSet>() == 8, "SConsortiaEnemyList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaEnemyList_GetSet, lConsortiaID) == 0, "SConsortiaEnemyList_GetSet.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaEnemyList_GetSet, lEnemyConID) == 4, "SConsortiaEnemyList_GetSet.lEnemyConID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddBattleInfo_Set>() == 33, "SConsortiaAddBattleInfo_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, lConsortiaBattleID) == 0, "SConsortiaAddBattleInfo_Set.lConsortiaBattleID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, lChallengeConsortiaID) == 4, "SConsortiaAddBattleInfo_Set.lChallengeConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, lAcceptedConsortiaID) == 8, "SConsortiaAddBattleInfo_Set.lAcceptedConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, lStartTime) == 12, "SConsortiaAddBattleInfo_Set.lStartTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, nKillEnemeyNum) == 16, "SConsortiaAddBattleInfo_Set.nKillEnemeyNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, nKilledNum) == 20, "SConsortiaAddBattleInfo_Set.nKilledNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, nChalllengeScore) == 24, "SConsortiaAddBattleInfo_Set.nChalllengeScore offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, nAcceptedScore) == 28, "SConsortiaAddBattleInfo_Set.nAcceptedScore offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Set, nResult) == 32, "SConsortiaAddBattleInfo_Set.nResult offset");
const _: () = assert!(core::mem::size_of::<SConsortiaAddBattleInfo_Get>() == 136, "SConsortiaAddBattleInfo_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Get, lReturn) == 0, "SConsortiaAddBattleInfo_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Get, szDes) == 4, "SConsortiaAddBattleInfo_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaAddBattleInfo_Get, lConsortiaBattleID) == 132, "SConsortiaAddBattleInfo_Get.lConsortiaBattleID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelBattleInfo_Set>() == 4, "SConsortiaDelBattleInfo_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelBattleInfo_Set, lConsortiaBattleID) == 0, "SConsortiaDelBattleInfo_Set.lConsortiaBattleID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaDelBattleInfo_Get>() == 132, "SConsortiaDelBattleInfo_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelBattleInfo_Get, lReturn) == 0, "SConsortiaDelBattleInfo_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaDelBattleInfo_Get, szDes) == 4, "SConsortiaDelBattleInfo_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaBattleInfoList_Set>() == 4, "SConsortiaBattleInfoList_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_Set, nBattleNum) == 0, "SConsortiaBattleInfoList_Set.nBattleNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaBattleInfoList_Get>() == 136, "SConsortiaBattleInfoList_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_Get, lReturn) == 0, "SConsortiaBattleInfoList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_Get, szDes) == 4, "SConsortiaBattleInfoList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_Get, lNum) == 132, "SConsortiaBattleInfoList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaBattleInfoList_GetSet>() == 33, "SConsortiaBattleInfoList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, lConsortiaBattleID) == 0, "SConsortiaBattleInfoList_GetSet.lConsortiaBattleID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, lChallengeConsortiaID) == 4, "SConsortiaBattleInfoList_GetSet.lChallengeConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, lAcceptedConsortiaID) == 8, "SConsortiaBattleInfoList_GetSet.lAcceptedConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, lStartTime) == 12, "SConsortiaBattleInfoList_GetSet.lStartTime offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, nKillEnemeyNum) == 16, "SConsortiaBattleInfoList_GetSet.nKillEnemeyNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, nKilledNum) == 20, "SConsortiaBattleInfoList_GetSet.nKilledNum offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, nChalllengeScore) == 24, "SConsortiaBattleInfoList_GetSet.nChalllengeScore offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, nAcceptedScore) == 28, "SConsortiaBattleInfoList_GetSet.nAcceptedScore offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaBattleInfoList_GetSet, nResult) == 32, "SConsortiaBattleInfoList_GetSet.nResult offset");
const _: () = assert!(core::mem::size_of::<SResControlLoad_Set>() == 4, "SResControlLoad_Set size");
const _: () = assert!(core::mem::offset_of!(SResControlLoad_Set, dwParam) == 0, "SResControlLoad_Set.dwParam offset");
const _: () = assert!(core::mem::size_of::<SResControlLoad_Get>() == 472, "SResControlLoad_Get size");
const _: () = assert!(core::mem::offset_of!(SResControlLoad_Get, lReturn) == 0, "SResControlLoad_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SResControlLoad_Get, szDes) == 4, "SResControlLoad_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SResControlLoad_Get, nData) == 132, "SResControlLoad_Get.nData offset");
const _: () = assert!(core::mem::size_of::<SResControlSave_Set>() == 340, "SResControlSave_Set size");
const _: () = assert!(core::mem::offset_of!(SResControlSave_Set, nData) == 0, "SResControlSave_Set.nData offset");
const _: () = assert!(core::mem::size_of::<SResControlSave_Get>() == 132, "SResControlSave_Get size");
const _: () = assert!(core::mem::offset_of!(SResControlSave_Get, lReturn) == 0, "SResControlSave_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SResControlSave_Get, szDes) == 4, "SResControlSave_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoAdd_Set>() == 8, "SNickNameInfoAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoAdd_Set, lNickNameID) == 0, "SNickNameInfoAdd_Set.lNickNameID offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoAdd_Set, nOwnedUserNum) == 4, "SNickNameInfoAdd_Set.nOwnedUserNum offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoAdd_Get>() == 132, "SNickNameInfoAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoAdd_Get, lReturn) == 0, "SNickNameInfoAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoAdd_Get, szDes) == 4, "SNickNameInfoAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoDel_Set>() == 4, "SNickNameInfoDel_Set size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoDel_Set, lNickNameID) == 0, "SNickNameInfoDel_Set.lNickNameID offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoDel_Get>() == 132, "SNickNameInfoDel_Get size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoDel_Get, lReturn) == 0, "SNickNameInfoDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoDel_Get, szDes) == 4, "SNickNameInfoDel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoUpdate_Set>() == 8, "SNickNameInfoUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoUpdate_Set, lNickNameID) == 0, "SNickNameInfoUpdate_Set.lNickNameID offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoUpdate_Set, nOwnedUserNum) == 4, "SNickNameInfoUpdate_Set.nOwnedUserNum offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoUpdate_Get>() == 132, "SNickNameInfoUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoUpdate_Get, lReturn) == 0, "SNickNameInfoUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoUpdate_Get, szDes) == 4, "SNickNameInfoUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoList_Set>() == 4, "SNickNameInfoList_Set size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoList_Set, lParam) == 0, "SNickNameInfoList_Set.lParam offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoList_Get>() == 136, "SNickNameInfoList_Get size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoList_Get, lReturn) == 0, "SNickNameInfoList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoList_Get, szDes) == 4, "SNickNameInfoList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoList_Get, lNum) == 132, "SNickNameInfoList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SNickNameInfoList_GetSet>() == 8, "SNickNameInfoList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoList_GetSet, lNickNameID) == 0, "SNickNameInfoList_GetSet.lNickNameID offset");
const _: () = assert!(core::mem::offset_of!(SNickNameInfoList_GetSet, nOwnedUserNum) == 4, "SNickNameInfoList_GetSet.nOwnedUserNum offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfoAdd_Set>() == 1416, "SActorNickNameInfoAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Set, lActorID) == 0, "SActorNickNameInfoAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Set, lCurNickNameID) == 4, "SActorNickNameInfoAdd_Set.lCurNickNameID offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Set, lNum) == 8, "SActorNickNameInfoAdd_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Set, lKnownNum) == 12, "SActorNickNameInfoAdd_Set.lKnownNum offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Set, BufData) == 16, "SActorNickNameInfoAdd_Set.BufData offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfoAdd_Get>() == 132, "SActorNickNameInfoAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Get, lReturn) == 0, "SActorNickNameInfoAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoAdd_Get, szDes) == 4, "SActorNickNameInfoAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfoDel_Set>() == 4, "SActorNickNameInfoDel_Set size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoDel_Set, lActorID) == 0, "SActorNickNameInfoDel_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfoDel_Get>() == 132, "SActorNickNameInfoDel_Get size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoDel_Get, lReturn) == 0, "SActorNickNameInfoDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoDel_Get, szDes) == 4, "SActorNickNameInfoDel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfoUpdate_Set>() == 1416, "SActorNickNameInfoUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Set, lActorID) == 0, "SActorNickNameInfoUpdate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Set, lCurNickNameID) == 4, "SActorNickNameInfoUpdate_Set.lCurNickNameID offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Set, lNum) == 8, "SActorNickNameInfoUpdate_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Set, lKnownNum) == 12, "SActorNickNameInfoUpdate_Set.lKnownNum offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Set, BufData) == 16, "SActorNickNameInfoUpdate_Set.BufData offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfoUpdate_Get>() == 132, "SActorNickNameInfoUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Get, lReturn) == 0, "SActorNickNameInfoUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfoUpdate_Get, szDes) == 4, "SActorNickNameInfoUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfo_Set>() == 4, "SActorNickNameInfo_Set size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Set, lActorID) == 0, "SActorNickNameInfo_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SActorNickNameInfo_Get>() == 1544, "SActorNickNameInfo_Get size");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Get, lReturn) == 0, "SActorNickNameInfo_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Get, szDes) == 4, "SActorNickNameInfo_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Get, lCurNickNameID) == 132, "SActorNickNameInfo_Get.lCurNickNameID offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Get, lNum) == 136, "SActorNickNameInfo_Get.lNum offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Get, lKnownNum) == 140, "SActorNickNameInfo_Get.lKnownNum offset");
const _: () = assert!(core::mem::offset_of!(SActorNickNameInfo_Get, BufData) == 144, "SActorNickNameInfo_Get.BufData offset");
const _: () = assert!(core::mem::size_of::<SCDKEYCheck_Set>() == 136, "SCDKEYCheck_Set size");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, lUserID) == 0, "SCDKEYCheck_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, lActorID) == 4, "SCDKEYCheck_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, lLevel) == 8, "SCDKEYCheck_Set.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, szUserIP) == 12, "SCDKEYCheck_Set.szUserIP offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, szUserMac) == 44, "SCDKEYCheck_Set.szUserMac offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, szServName) == 76, "SCDKEYCheck_Set.szServName offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, lType) == 108, "SCDKEYCheck_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, lParam) == 112, "SCDKEYCheck_Set.lParam offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, szCDKEY) == 116, "SCDKEYCheck_Set.szCDKEY offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Set, lUsed) == 132, "SCDKEYCheck_Set.lUsed offset");
const _: () = assert!(core::mem::size_of::<SCDKEYCheck_Get>() == 136, "SCDKEYCheck_Get size");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Get, lReturn) == 0, "SCDKEYCheck_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Get, szDes) == 4, "SCDKEYCheck_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SCDKEYCheck_Get, lDBRetType) == 132, "SCDKEYCheck_Get.lDBRetType offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodAdd_Set>() == 22, "SBrotherHoodAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Set, szBrotherHoodName) == 0, "SBrotherHoodAdd_Set.szBrotherHoodName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Set, lBrotherHoodScore) == 10, "SBrotherHoodAdd_Set.lBrotherHoodScore offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Set, lBrotherHoodLevel) == 14, "SBrotherHoodAdd_Set.lBrotherHoodLevel offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Set, lMasterID) == 18, "SBrotherHoodAdd_Set.lMasterID offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodAdd_Get>() == 136, "SBrotherHoodAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Get, lReturn) == 0, "SBrotherHoodAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Get, szDes) == 4, "SBrotherHoodAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAdd_Get, lBrotherHoodId) == 132, "SBrotherHoodAdd_Get.lBrotherHoodId offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodDelete_Set>() == 4, "SBrotherHoodDelete_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodDelete_Set, lBrotherHoodId) == 0, "SBrotherHoodDelete_Set.lBrotherHoodId offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodDelete_Get>() == 132, "SBrotherHoodDelete_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodDelete_Get, lReturn) == 0, "SBrotherHoodDelete_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodDelete_Get, szDes) == 4, "SBrotherHoodDelete_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodGetList_Set>() == 1, "SBrotherHoodGetList_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_Set, byDummy) == 0, "SBrotherHoodGetList_Set.byDummy offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodGetList_Get>() == 136, "SBrotherHoodGetList_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_Get, lReturn) == 0, "SBrotherHoodGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_Get, szDes) == 4, "SBrotherHoodGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_Get, lNum) == 132, "SBrotherHoodGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodGetList_GetSet>() == 45, "SBrotherHoodGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, lBrotherHoodID) == 0, "SBrotherHoodGetList_GetSet.lBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, szBrotherHoodName) == 4, "SBrotherHoodGetList_GetSet.szBrotherHoodName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, lBrotherHoodScore) == 14, "SBrotherHoodGetList_GetSet.lBrotherHoodScore offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, lBrotherHoodLevel) == 18, "SBrotherHoodGetList_GetSet.lBrotherHoodLevel offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, lMasterID) == 22, "SBrotherHoodGetList_GetSet.lMasterID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, cCampID) == 26, "SBrotherHoodGetList_GetSet.cCampID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetList_GetSet, szMasterName) == 27, "SBrotherHoodGetList_GetSet.szMasterName offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodAddMember_Set>() == 45, "SBrotherHoodAddMember_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, lActorID) == 0, "SBrotherHoodAddMember_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, lBrotherHoodID) == 4, "SBrotherHoodAddMember_Set.lBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, szNickName) == 8, "SBrotherHoodAddMember_Set.szNickName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, cRights) == 18, "SBrotherHoodAddMember_Set.cRights offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, lFriendValue) == 19, "SBrotherHoodAddMember_Set.lFriendValue offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, szName) == 23, "SBrotherHoodAddMember_Set.szName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Set, lHeadPic) == 41, "SBrotherHoodAddMember_Set.lHeadPic offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodAddMember_Get>() == 132, "SBrotherHoodAddMember_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Get, lReturn) == 0, "SBrotherHoodAddMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodAddMember_Get, szDes) == 4, "SBrotherHoodAddMember_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodDelMember_Set>() == 4, "SBrotherHoodDelMember_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodDelMember_Set, lActorID) == 0, "SBrotherHoodDelMember_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodDelMember_Get>() == 132, "SBrotherHoodDelMember_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodDelMember_Get, lReturn) == 0, "SBrotherHoodDelMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodDelMember_Get, szDes) == 4, "SBrotherHoodDelMember_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodGetMember_Set>() == 4, "SBrotherHoodGetMember_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_Set, lBrotherHoodID) == 0, "SBrotherHoodGetMember_Set.lBrotherHoodID offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodGetMember_Get>() == 136, "SBrotherHoodGetMember_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_Get, lReturn) == 0, "SBrotherHoodGetMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_Get, szDes) == 4, "SBrotherHoodGetMember_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_Get, lNum) == 132, "SBrotherHoodGetMember_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodGetMember_GetSet>() == 45, "SBrotherHoodGetMember_GetSet size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, lActorID) == 0, "SBrotherHoodGetMember_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, lBrotherHoodID) == 4, "SBrotherHoodGetMember_GetSet.lBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, szActorName) == 8, "SBrotherHoodGetMember_GetSet.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, szNickName) == 26, "SBrotherHoodGetMember_GetSet.szNickName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, cRights) == 36, "SBrotherHoodGetMember_GetSet.cRights offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, lFriendValue) == 37, "SBrotherHoodGetMember_GetSet.lFriendValue offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodGetMember_GetSet, lHeadPic) == 41, "SBrotherHoodGetMember_GetSet.lHeadPic offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodUpdate_Set>() == 26, "SBrotherHoodUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Set, lBrotherHoodID) == 0, "SBrotherHoodUpdate_Set.lBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Set, szBrotherHoodName) == 4, "SBrotherHoodUpdate_Set.szBrotherHoodName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Set, lBrotherHoodScore) == 14, "SBrotherHoodUpdate_Set.lBrotherHoodScore offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Set, lBrotherHoodLevel) == 18, "SBrotherHoodUpdate_Set.lBrotherHoodLevel offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Set, lMasterID) == 22, "SBrotherHoodUpdate_Set.lMasterID offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodUpdate_Get>() == 132, "SBrotherHoodUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Get, lReturn) == 0, "SBrotherHoodUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdate_Get, szDes) == 4, "SBrotherHoodUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodUpdateMem_Set>() == 23, "SBrotherHoodUpdateMem_Set size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Set, lActorID) == 0, "SBrotherHoodUpdateMem_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Set, lBrotherHoodID) == 4, "SBrotherHoodUpdateMem_Set.lBrotherHoodID offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Set, szNickName) == 8, "SBrotherHoodUpdateMem_Set.szNickName offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Set, cRights) == 18, "SBrotherHoodUpdateMem_Set.cRights offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Set, lFriendValue) == 19, "SBrotherHoodUpdateMem_Set.lFriendValue offset");
const _: () = assert!(core::mem::size_of::<SBrotherHoodUpdateMem_Get>() == 132, "SBrotherHoodUpdateMem_Get size");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Get, lReturn) == 0, "SBrotherHoodUpdateMem_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBrotherHoodUpdateMem_Get, szDes) == 4, "SBrotherHoodUpdateMem_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SInvestigate_Set>() == 1324, "SInvestigate_Set size");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lActorID) == 0, "SInvestigate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lInvestigateID) == 4, "SInvestigate_Set.lInvestigateID offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lParam1) == 8, "SInvestigate_Set.lParam1 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lParam2) == 12, "SInvestigate_Set.lParam2 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lUserID) == 16, "SInvestigate_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lLevel) == 20, "SInvestigate_Set.lLevel offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, BufData) == 24, "SInvestigate_Set.BufData offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, BufData_2) == 264, "SInvestigate_Set.BufData_2 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lSubjectID_1) == 544, "SInvestigate_Set.lSubjectID_1 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, szAnswer_1) == 548, "SInvestigate_Set.szAnswer_1 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lSubjectID_2) == 804, "SInvestigate_Set.lSubjectID_2 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, szAnswer_2) == 808, "SInvestigate_Set.szAnswer_2 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, lSubjectID_3) == 1064, "SInvestigate_Set.lSubjectID_3 offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Set, szAnswer_3) == 1068, "SInvestigate_Set.szAnswer_3 offset");
const _: () = assert!(core::mem::size_of::<SInvestigate_Get>() == 132, "SInvestigate_Get size");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Get, lReturn) == 0, "SInvestigate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SInvestigate_Get, szDes) == 4, "SInvestigate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMasterGetList_Set>() == 4, "SMasterGetList_Set size");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_Set, lActorID) == 0, "SMasterGetList_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SMasterGetList_Get>() == 172, "SMasterGetList_Get size");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_Get, lReturn) == 0, "SMasterGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_Get, szDes) == 4, "SMasterGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_Get, dwRegMasterTime) == 132, "SMasterGetList_Get.dwRegMasterTime offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_Get, szMasterDeclar) == 136, "SMasterGetList_Get.szMasterDeclar offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_Get, lNum) == 168, "SMasterGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SMasterGetList_GetSet>() == 33, "SMasterGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, lActorID) == 0, "SMasterGetList_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, szName) == 4, "SMasterGetList_GetSet.szName offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, byteFaceID) == 22, "SMasterGetList_GetSet.byteFaceID offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, byteDismissFlag) == 23, "SMasterGetList_GetSet.byteDismissFlag offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, dwContribution) == 24, "SMasterGetList_GetSet.dwContribution offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, dwDismissTime) == 28, "SMasterGetList_GetSet.dwDismissTime offset");
const _: () = assert!(core::mem::offset_of!(SMasterGetList_GetSet, lType) == 32, "SMasterGetList_GetSet.lType offset");
const _: () = assert!(core::mem::size_of::<SMasterAdd_Set>() == 18, "SMasterAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Set, lActorID) == 0, "SMasterAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Set, lRelationID) == 4, "SMasterAdd_Set.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Set, byteDismissFlag) == 8, "SMasterAdd_Set.byteDismissFlag offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Set, dwContribution) == 9, "SMasterAdd_Set.dwContribution offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Set, dwDismissTime) == 13, "SMasterAdd_Set.dwDismissTime offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Set, lType) == 17, "SMasterAdd_Set.lType offset");
const _: () = assert!(core::mem::size_of::<SMasterAdd_Get>() == 152, "SMasterAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Get, lReturn) == 0, "SMasterAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Get, szDes) == 4, "SMasterAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Get, szName) == 132, "SMasterAdd_Get.szName offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Get, lFaceID) == 150, "SMasterAdd_Get.lFaceID offset");
const _: () = assert!(core::mem::offset_of!(SMasterAdd_Get, byLevel) == 151, "SMasterAdd_Get.byLevel offset");
const _: () = assert!(core::mem::size_of::<SMasterDelete_Set>() == 8, "SMasterDelete_Set size");
const _: () = assert!(core::mem::offset_of!(SMasterDelete_Set, lActorID) == 0, "SMasterDelete_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMasterDelete_Set, lRelationID) == 4, "SMasterDelete_Set.lRelationID offset");
const _: () = assert!(core::mem::size_of::<SMasterDelete_Get>() == 132, "SMasterDelete_Get size");
const _: () = assert!(core::mem::offset_of!(SMasterDelete_Get, lReturn) == 0, "SMasterDelete_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMasterDelete_Get, szDes) == 4, "SMasterDelete_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMasterUpdate_Set>() == 18, "SMasterUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Set, lActorID) == 0, "SMasterUpdate_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Set, lRelationID) == 4, "SMasterUpdate_Set.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Set, byteDismissFlag) == 8, "SMasterUpdate_Set.byteDismissFlag offset");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Set, dwContribution) == 9, "SMasterUpdate_Set.dwContribution offset");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Set, dwDismissTime) == 13, "SMasterUpdate_Set.dwDismissTime offset");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Set, lType) == 17, "SMasterUpdate_Set.lType offset");
const _: () = assert!(core::mem::size_of::<SMasterUpdate_Get>() == 132, "SMasterUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Get, lReturn) == 0, "SMasterUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMasterUpdate_Get, szDes) == 4, "SMasterUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SMasterReg_Set>() == 40, "SMasterReg_Set size");
const _: () = assert!(core::mem::offset_of!(SMasterReg_Set, lActorID) == 0, "SMasterReg_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SMasterReg_Set, dwRegMasterTime) == 4, "SMasterReg_Set.dwRegMasterTime offset");
const _: () = assert!(core::mem::offset_of!(SMasterReg_Set, szMasterDeclar) == 8, "SMasterReg_Set.szMasterDeclar offset");
const _: () = assert!(core::mem::size_of::<SMasterReg_Get>() == 132, "SMasterReg_Get size");
const _: () = assert!(core::mem::offset_of!(SMasterReg_Get, lReturn) == 0, "SMasterReg_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SMasterReg_Get, szDes) == 4, "SMasterReg_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsAdd_Set>() == 12, "SConsortiaRightsAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsAdd_Set, lConsortiaID) == 0, "SConsortiaRightsAdd_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsAdd_Set, nPositionID) == 4, "SConsortiaRightsAdd_Set.nPositionID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsAdd_Set, nPermission) == 8, "SConsortiaRightsAdd_Set.nPermission offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsAdd_Get>() == 132, "SConsortiaRightsAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsAdd_Get, lReturn) == 0, "SConsortiaRightsAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsAdd_Get, szDes) == 4, "SConsortiaRightsAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsDel_Set>() == 8, "SConsortiaRightsDel_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsDel_Set, lConsortiaID) == 0, "SConsortiaRightsDel_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsDel_Set, nPositionID) == 4, "SConsortiaRightsDel_Set.nPositionID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsDel_Get>() == 132, "SConsortiaRightsDel_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsDel_Get, lReturn) == 0, "SConsortiaRightsDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsDel_Get, szDes) == 4, "SConsortiaRightsDel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsUpdate_Set>() == 12, "SConsortiaRightsUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsUpdate_Set, lConsortiaID) == 0, "SConsortiaRightsUpdate_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsUpdate_Set, nPositionID) == 4, "SConsortiaRightsUpdate_Set.nPositionID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsUpdate_Set, nPermission) == 8, "SConsortiaRightsUpdate_Set.nPermission offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsUpdate_Get>() == 132, "SConsortiaRightsUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsUpdate_Get, lReturn) == 0, "SConsortiaRightsUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsUpdate_Get, szDes) == 4, "SConsortiaRightsUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsList_Set>() == 4, "SConsortiaRightsList_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_Set, lParam) == 0, "SConsortiaRightsList_Set.lParam offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsList_Get>() == 136, "SConsortiaRightsList_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_Get, lReturn) == 0, "SConsortiaRightsList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_Get, szDes) == 4, "SConsortiaRightsList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_Get, lNum) == 132, "SConsortiaRightsList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaRightsList_GetSet>() == 12, "SConsortiaRightsList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_GetSet, lConsortiaID) == 0, "SConsortiaRightsList_GetSet.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_GetSet, nPositionID) == 4, "SConsortiaRightsList_GetSet.nPositionID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaRightsList_GetSet, nPermission) == 8, "SConsortiaRightsList_GetSet.nPermission offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameAdd_Set>() == 24, "SConsortiaNameAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameAdd_Set, lConsortiaID) == 0, "SConsortiaNameAdd_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameAdd_Set, nNameID) == 4, "SConsortiaNameAdd_Set.nNameID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameAdd_Set, szName) == 8, "SConsortiaNameAdd_Set.szName offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameAdd_Get>() == 132, "SConsortiaNameAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameAdd_Get, lReturn) == 0, "SConsortiaNameAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameAdd_Get, szDes) == 4, "SConsortiaNameAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameDel_Set>() == 8, "SConsortiaNameDel_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameDel_Set, lConsortiaID) == 0, "SConsortiaNameDel_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameDel_Set, nNameID) == 4, "SConsortiaNameDel_Set.nNameID offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameDel_Get>() == 132, "SConsortiaNameDel_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameDel_Get, lReturn) == 0, "SConsortiaNameDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameDel_Get, szDes) == 4, "SConsortiaNameDel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameUpdate_Set>() == 24, "SConsortiaNameUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameUpdate_Set, lConsortiaID) == 0, "SConsortiaNameUpdate_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameUpdate_Set, nNameID) == 4, "SConsortiaNameUpdate_Set.nNameID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameUpdate_Set, szName) == 8, "SConsortiaNameUpdate_Set.szName offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameUpdate_Get>() == 132, "SConsortiaNameUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameUpdate_Get, lReturn) == 0, "SConsortiaNameUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameUpdate_Get, szDes) == 4, "SConsortiaNameUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameList_Set>() == 4, "SConsortiaNameList_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_Set, lParam) == 0, "SConsortiaNameList_Set.lParam offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameList_Get>() == 136, "SConsortiaNameList_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_Get, lReturn) == 0, "SConsortiaNameList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_Get, szDes) == 4, "SConsortiaNameList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_Get, lNum) == 132, "SConsortiaNameList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SConsortiaNameList_GetSet>() == 24, "SConsortiaNameList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_GetSet, lConsortiaID) == 0, "SConsortiaNameList_GetSet.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_GetSet, nNameID) == 4, "SConsortiaNameList_GetSet.nNameID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaNameList_GetSet, szName) == 8, "SConsortiaNameList_GetSet.szName offset");
const _: () = assert!(core::mem::size_of::<SVIPServiceReq_Set>() == 122, "SVIPServiceReq_Set size");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, lVIPID) == 0, "SVIPServiceReq_Set.lVIPID offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, lVIPStyle) == 4, "SVIPServiceReq_Set.lVIPStyle offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, lVIPPurview) == 8, "SVIPServiceReq_Set.lVIPPurview offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, lUserID) == 12, "SVIPServiceReq_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, lActorID) == 16, "SVIPServiceReq_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, lActorLevel) == 20, "SVIPServiceReq_Set.lActorLevel offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, szIPAddr) == 24, "SVIPServiceReq_Set.szIPAddr offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, szMacAddr) == 40, "SVIPServiceReq_Set.szMacAddr offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, szRegionName) == 58, "SVIPServiceReq_Set.szRegionName offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Set, szServerName) == 90, "SVIPServiceReq_Set.szServerName offset");
const _: () = assert!(core::mem::size_of::<SVIPServiceReq_Get>() == 132, "SVIPServiceReq_Get size");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Get, lReturn) == 0, "SVIPServiceReq_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceReq_Get, szDes) == 4, "SVIPServiceReq_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SVIPServiceQueueReq_Set>() == 8, "SVIPServiceQueueReq_Set size");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_Set, lUserID) == 0, "SVIPServiceQueueReq_Set.lUserID offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_Set, lActorID) == 4, "SVIPServiceQueueReq_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SVIPServiceQueueReq_Get>() == 136, "SVIPServiceQueueReq_Get size");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_Get, lReturn) == 0, "SVIPServiceQueueReq_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_Get, szDes) == 4, "SVIPServiceQueueReq_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_Get, lNums) == 132, "SVIPServiceQueueReq_Get.lNums offset");
const _: () = assert!(core::mem::size_of::<SVIPServiceQueueReq_GetSet>() == 44, "SVIPServiceQueueReq_GetSet size");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_GetSet, lVIPID) == 0, "SVIPServiceQueueReq_GetSet.lVIPID offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_GetSet, nBeginTime) == 4, "SVIPServiceQueueReq_GetSet.nBeginTime offset");
const _: () = assert!(core::mem::offset_of!(SVIPServiceQueueReq_GetSet, nEndTime) == 24, "SVIPServiceQueueReq_GetSet.nEndTime offset");
const _: () = assert!(core::mem::size_of::<SConsortiaIntroduce_Set>() == 38, "SConsortiaIntroduce_Set size");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Set, lActorID) == 0, "SConsortiaIntroduce_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Set, lConsortiaID) == 4, "SConsortiaIntroduce_Set.lConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Set, lTopConsortiaID) == 8, "SConsortiaIntroduce_Set.lTopConsortiaID offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Set, lActivity) == 12, "SConsortiaIntroduce_Set.lActivity offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Set, lContribute) == 16, "SConsortiaIntroduce_Set.lContribute offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Set, szName) == 20, "SConsortiaIntroduce_Set.szName offset");
const _: () = assert!(core::mem::size_of::<SConsortiaIntroduce_Get>() == 132, "SConsortiaIntroduce_Get size");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Get, lReturn) == 0, "SConsortiaIntroduce_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsortiaIntroduce_Get, szDes) == 4, "SConsortiaIntroduce_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SLogAdd_Set>() == 1566, "SLogAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SLogAdd_Set, lActorID) == 0, "SLogAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SLogAdd_Set, nEventType) == 4, "SLogAdd_Set.nEventType offset");
const _: () = assert!(core::mem::offset_of!(SLogAdd_Set, nCount) == 5, "SLogAdd_Set.nCount offset");
const _: () = assert!(core::mem::offset_of!(SLogAdd_Set, BufData) == 6, "SLogAdd_Set.BufData offset");
const _: () = assert!(core::mem::size_of::<SLogAdd_Get>() == 132, "SLogAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SLogAdd_Get, lReturn) == 0, "SLogAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SLogAdd_Get, szDes) == 4, "SLogAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SLogList_Set>() == 4, "SLogList_Set size");
const _: () = assert!(core::mem::offset_of!(SLogList_Set, lActorID) == 0, "SLogList_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SLogList_Get>() == 136, "SLogList_Get size");
const _: () = assert!(core::mem::offset_of!(SLogList_Get, lReturn) == 0, "SLogList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SLogList_Get, szDes) == 4, "SLogList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SLogList_Get, lNum) == 132, "SLogList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SLogList_GetSet>() == 1562, "SLogList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SLogList_GetSet, nEventType) == 0, "SLogList_GetSet.nEventType offset");
const _: () = assert!(core::mem::offset_of!(SLogList_GetSet, nCount) == 1, "SLogList_GetSet.nCount offset");
const _: () = assert!(core::mem::offset_of!(SLogList_GetSet, BufData) == 2, "SLogList_GetSet.BufData offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineAdd_Set>() == 9, "SRelationMsgOfflineAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineAdd_Set, lActorID) == 0, "SRelationMsgOfflineAdd_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineAdd_Set, lRelationID) == 4, "SRelationMsgOfflineAdd_Set.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineAdd_Set, nMsgType) == 8, "SRelationMsgOfflineAdd_Set.nMsgType offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineAdd_Get>() == 132, "SRelationMsgOfflineAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineAdd_Get, lReturn) == 0, "SRelationMsgOfflineAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineAdd_Get, szDes) == 4, "SRelationMsgOfflineAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineDel_Set>() == 8, "SRelationMsgOfflineDel_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineDel_Set, lActorID) == 0, "SRelationMsgOfflineDel_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineDel_Set, lRelationID) == 4, "SRelationMsgOfflineDel_Set.lRelationID offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineDel_Get>() == 132, "SRelationMsgOfflineDel_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineDel_Get, lReturn) == 0, "SRelationMsgOfflineDel_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineDel_Get, szDes) == 4, "SRelationMsgOfflineDel_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineList_Set>() == 4, "SRelationMsgOfflineList_Set size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_Set, lActorID) == 0, "SRelationMsgOfflineList_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineList_Get>() == 136, "SRelationMsgOfflineList_Get size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_Get, lReturn) == 0, "SRelationMsgOfflineList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_Get, szDes) == 4, "SRelationMsgOfflineList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_Get, lNum) == 132, "SRelationMsgOfflineList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SRelationMsgOfflineList_GetSet>() == 23, "SRelationMsgOfflineList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_GetSet, lRelationID) == 0, "SRelationMsgOfflineList_GetSet.lRelationID offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_GetSet, nMsgType) == 4, "SRelationMsgOfflineList_GetSet.nMsgType offset");
const _: () = assert!(core::mem::offset_of!(SRelationMsgOfflineList_GetSet, szName) == 5, "SRelationMsgOfflineList_GetSet.szName offset");
const _: () = assert!(core::mem::size_of::<SGetPoint_TW_Set>() == 4, "SGetPoint_TW_Set size");
const _: () = assert!(core::mem::offset_of!(SGetPoint_TW_Set, lAccountID) == 0, "SGetPoint_TW_Set.lAccountID offset");
const _: () = assert!(core::mem::size_of::<SGetPoint_TW_Get>() == 8, "SGetPoint_TW_Get size");
const _: () = assert!(core::mem::offset_of!(SGetPoint_TW_Get, lReturn) == 0, "SGetPoint_TW_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SGetPoint_TW_Get, lPointNum) == 4, "SGetPoint_TW_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointConsume_TW_Set>() == 76, "SPointConsume_TW_Set size");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, lAccountID) == 0, "SPointConsume_TW_Set.lAccountID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, szOrderID) == 4, "SPointConsume_TW_Set.szOrderID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, lConsumePoint) == 38, "SPointConsume_TW_Set.lConsumePoint offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, nAreaID) == 42, "SPointConsume_TW_Set.nAreaID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, nServerID) == 43, "SPointConsume_TW_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, lActorID) == 44, "SPointConsume_TW_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, szActorName) == 48, "SPointConsume_TW_Set.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, lGoodID) == 64, "SPointConsume_TW_Set.lGoodID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, lGoodsNum) == 68, "SPointConsume_TW_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Set, lType) == 72, "SPointConsume_TW_Set.lType offset");
const _: () = assert!(core::mem::size_of::<SPointConsume_TW_Get>() == 8, "SPointConsume_TW_Get size");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Get, lReturn) == 0, "SPointConsume_TW_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_TW_Get, lLeftPointNum) == 4, "SPointConsume_TW_Get.lLeftPointNum offset");
const _: () = assert!(core::mem::size_of::<SConsumePointLog_Set>() == 77, "SConsumePointLog_Set size");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, lAccountID) == 0, "SConsumePointLog_Set.lAccountID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, szOrderID) == 4, "SConsumePointLog_Set.szOrderID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, lConsumePoint) == 38, "SConsumePointLog_Set.lConsumePoint offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, nAreaID) == 42, "SConsumePointLog_Set.nAreaID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, nServerID) == 43, "SConsumePointLog_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, lType) == 44, "SConsumePointLog_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, lActorID) == 48, "SConsumePointLog_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, lGoodID) == 52, "SConsumePointLog_Set.lGoodID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, lGoodsNum) == 56, "SConsumePointLog_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, nStatus) == 60, "SConsumePointLog_Set.nStatus offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Set, szIP) == 61, "SConsumePointLog_Set.szIP offset");
const _: () = assert!(core::mem::size_of::<SConsumePointLog_Get>() == 132, "SConsumePointLog_Get size");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Get, lReturn) == 0, "SConsumePointLog_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_Get, szDes) == 4, "SConsumePointLog_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SLogOutUnLock_TW_Set>() == 4, "SLogOutUnLock_TW_Set size");
const _: () = assert!(core::mem::offset_of!(SLogOutUnLock_TW_Set, lUserID) == 0, "SLogOutUnLock_TW_Set.lUserID offset");
const _: () = assert!(core::mem::size_of::<SLogOutUnLock_TW_Get>() == 132, "SLogOutUnLock_TW_Get size");
const _: () = assert!(core::mem::offset_of!(SLogOutUnLock_TW_Get, lReturn) == 0, "SLogOutUnLock_TW_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SLogOutUnLock_TW_Get, szDes) == 4, "SLogOutUnLock_TW_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamAdd_Set>() == 36, "SBattleTeamAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAdd_Set, szBattleTeamName) == 0, "SBattleTeamAdd_Set.szBattleTeamName offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAdd_Set, lLeaderID) == 32, "SBattleTeamAdd_Set.lLeaderID offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamAdd_Get>() == 136, "SBattleTeamAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAdd_Get, lReturn) == 0, "SBattleTeamAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAdd_Get, szDes) == 4, "SBattleTeamAdd_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAdd_Get, lBattleTeamId) == 132, "SBattleTeamAdd_Get.lBattleTeamId offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamDelete_Set>() == 4, "SBattleTeamDelete_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamDelete_Set, lBattleTeamId) == 0, "SBattleTeamDelete_Set.lBattleTeamId offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamDelete_Get>() == 132, "SBattleTeamDelete_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamDelete_Get, lReturn) == 0, "SBattleTeamDelete_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamDelete_Get, szDes) == 4, "SBattleTeamDelete_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGetList_Set>() == 1, "SBattleTeamGetList_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_Set, byDummy) == 0, "SBattleTeamGetList_Set.byDummy offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGetList_Get>() == 136, "SBattleTeamGetList_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_Get, lReturn) == 0, "SBattleTeamGetList_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_Get, szDes) == 4, "SBattleTeamGetList_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_Get, lNum) == 132, "SBattleTeamGetList_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGetList_GetSet>() == 72, "SBattleTeamGetList_GetSet size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, lBattleTeamID) == 0, "SBattleTeamGetList_GetSet.lBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, szBattleTeamName) == 4, "SBattleTeamGetList_GetSet.szBattleTeamName offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, lintegral) == 36, "SBattleTeamGetList_GetSet.lintegral offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, lKillActorNum) == 40, "SBattleTeamGetList_GetSet.lKillActorNum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, lDistCastleNum) == 44, "SBattleTeamGetList_GetSet.lDistCastleNum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, bIsRun) == 48, "SBattleTeamGetList_GetSet.bIsRun offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, lLeaderID) == 49, "SBattleTeamGetList_GetSet.lLeaderID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, cCampID) == 53, "SBattleTeamGetList_GetSet.cCampID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetList_GetSet, szLeaderName) == 54, "SBattleTeamGetList_GetSet.szLeaderName offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamAddMember_Set>() == 34, "SBattleTeamAddMember_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Set, lActorID) == 0, "SBattleTeamAddMember_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Set, lBattleTeamID) == 4, "SBattleTeamAddMember_Set.lBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Set, szName) == 8, "SBattleTeamAddMember_Set.szName offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Set, lExpLevel) == 26, "SBattleTeamAddMember_Set.lExpLevel offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Set, lHeadPic) == 30, "SBattleTeamAddMember_Set.lHeadPic offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamAddMember_Get>() == 132, "SBattleTeamAddMember_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Get, lReturn) == 0, "SBattleTeamAddMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamAddMember_Get, szDes) == 4, "SBattleTeamAddMember_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamDelMember_Set>() == 4, "SBattleTeamDelMember_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamDelMember_Set, lActorID) == 0, "SBattleTeamDelMember_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamDelMember_Get>() == 132, "SBattleTeamDelMember_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamDelMember_Get, lReturn) == 0, "SBattleTeamDelMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamDelMember_Get, szDes) == 4, "SBattleTeamDelMember_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGetMember_Set>() == 4, "SBattleTeamGetMember_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_Set, lBattleTeamID) == 0, "SBattleTeamGetMember_Set.lBattleTeamID offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGetMember_Get>() == 136, "SBattleTeamGetMember_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_Get, lReturn) == 0, "SBattleTeamGetMember_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_Get, szDes) == 4, "SBattleTeamGetMember_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_Get, lNum) == 132, "SBattleTeamGetMember_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGetMember_GetSet>() == 34, "SBattleTeamGetMember_GetSet size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_GetSet, lActorID) == 0, "SBattleTeamGetMember_GetSet.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_GetSet, lBattleTeamID) == 4, "SBattleTeamGetMember_GetSet.lBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_GetSet, szActorName) == 8, "SBattleTeamGetMember_GetSet.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_GetSet, lExpLevel) == 26, "SBattleTeamGetMember_GetSet.lExpLevel offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGetMember_GetSet, lHeadPic) == 30, "SBattleTeamGetMember_GetSet.lHeadPic offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamUpdate_Set>() == 9, "SBattleTeamUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamUpdate_Set, lBattleTeamID) == 0, "SBattleTeamUpdate_Set.lBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamUpdate_Set, lLeaderID) == 4, "SBattleTeamUpdate_Set.lLeaderID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamUpdate_Set, bIsRun) == 8, "SBattleTeamUpdate_Set.bIsRun offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamUpdate_Get>() == 132, "SBattleTeamUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamUpdate_Get, lReturn) == 0, "SBattleTeamUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamUpdate_Get, szDes) == 4, "SBattleTeamUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGameUpdate_Set>() == 16, "SBattleTeamGameUpdate_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameUpdate_Set, lBattleTeamID) == 0, "SBattleTeamGameUpdate_Set.lBattleTeamID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameUpdate_Set, lintegral) == 4, "SBattleTeamGameUpdate_Set.lintegral offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameUpdate_Set, lKillActorNum) == 8, "SBattleTeamGameUpdate_Set.lKillActorNum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameUpdate_Set, lDistCastleNum) == 12, "SBattleTeamGameUpdate_Set.lDistCastleNum offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGameUpdate_Get>() == 132, "SBattleTeamGameUpdate_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameUpdate_Get, lReturn) == 0, "SBattleTeamGameUpdate_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameUpdate_Get, szDes) == 4, "SBattleTeamGameUpdate_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGameLogAdd_Set>() == 25, "SBattleTeamGameLogAdd_Set size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, lRed_BTID) == 0, "SBattleTeamGameLogAdd_Set.lRed_BTID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, lBlue_BTID) == 4, "SBattleTeamGameLogAdd_Set.lBlue_BTID offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, lRed_KANum) == 8, "SBattleTeamGameLogAdd_Set.lRed_KANum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, lRed_DCNum) == 12, "SBattleTeamGameLogAdd_Set.lRed_DCNum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, lBlue_KANum) == 16, "SBattleTeamGameLogAdd_Set.lBlue_KANum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, lBlue_DCNum) == 20, "SBattleTeamGameLogAdd_Set.lBlue_DCNum offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Set, bWiner) == 24, "SBattleTeamGameLogAdd_Set.bWiner offset");
const _: () = assert!(core::mem::size_of::<SBattleTeamGameLogAdd_Get>() == 132, "SBattleTeamGameLogAdd_Get size");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Get, lReturn) == 0, "SBattleTeamGameLogAdd_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SBattleTeamGameLogAdd_Get, szDes) == 4, "SBattleTeamGameLogAdd_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SGetPoint_JAP_Set>() == 4, "SGetPoint_JAP_Set size");
const _: () = assert!(core::mem::offset_of!(SGetPoint_JAP_Set, lAccountID) == 0, "SGetPoint_JAP_Set.lAccountID offset");
const _: () = assert!(core::mem::size_of::<SGetPoint_JAP_Get>() == 8, "SGetPoint_JAP_Get size");
const _: () = assert!(core::mem::offset_of!(SGetPoint_JAP_Get, lReturn) == 0, "SGetPoint_JAP_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SGetPoint_JAP_Get, lPointNum) == 4, "SGetPoint_JAP_Get.lPointNum offset");
const _: () = assert!(core::mem::size_of::<SPointConsume_JAP_Set>() == 76, "SPointConsume_JAP_Set size");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, lAccountID) == 0, "SPointConsume_JAP_Set.lAccountID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, szOrderID) == 4, "SPointConsume_JAP_Set.szOrderID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, lConsumePoint) == 38, "SPointConsume_JAP_Set.lConsumePoint offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, nAreaID) == 42, "SPointConsume_JAP_Set.nAreaID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, nServerID) == 43, "SPointConsume_JAP_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, lActorID) == 44, "SPointConsume_JAP_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, szActorName) == 48, "SPointConsume_JAP_Set.szActorName offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, lGoodID) == 64, "SPointConsume_JAP_Set.lGoodID offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, lGoodsNum) == 68, "SPointConsume_JAP_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Set, lType) == 72, "SPointConsume_JAP_Set.lType offset");
const _: () = assert!(core::mem::size_of::<SPointConsume_JAP_Get>() == 8, "SPointConsume_JAP_Get size");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Get, lReturn) == 0, "SPointConsume_JAP_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SPointConsume_JAP_Get, lLeftPointNum) == 4, "SPointConsume_JAP_Get.lLeftPointNum offset");
const _: () = assert!(core::mem::size_of::<SConsumePointLog_JAP_Set>() == 77, "SConsumePointLog_JAP_Set size");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, lAccountID) == 0, "SConsumePointLog_JAP_Set.lAccountID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, szOrderID) == 4, "SConsumePointLog_JAP_Set.szOrderID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, lConsumePoint) == 38, "SConsumePointLog_JAP_Set.lConsumePoint offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, nAreaID) == 42, "SConsumePointLog_JAP_Set.nAreaID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, nServerID) == 43, "SConsumePointLog_JAP_Set.nServerID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, lType) == 44, "SConsumePointLog_JAP_Set.lType offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, lActorID) == 48, "SConsumePointLog_JAP_Set.lActorID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, lGoodID) == 52, "SConsumePointLog_JAP_Set.lGoodID offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, lGoodsNum) == 56, "SConsumePointLog_JAP_Set.lGoodsNum offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, nStatus) == 60, "SConsumePointLog_JAP_Set.nStatus offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Set, szIP) == 61, "SConsumePointLog_JAP_Set.szIP offset");
const _: () = assert!(core::mem::size_of::<SConsumePointLog_JAP_Get>() == 132, "SConsumePointLog_JAP_Get size");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Get, lReturn) == 0, "SConsumePointLog_JAP_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SConsumePointLog_JAP_Get, szDes) == 4, "SConsumePointLog_JAP_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SLogOutUnLock_JAP_Set>() == 4, "SLogOutUnLock_JAP_Set size");
const _: () = assert!(core::mem::offset_of!(SLogOutUnLock_JAP_Set, lUserID) == 0, "SLogOutUnLock_JAP_Set.lUserID offset");
const _: () = assert!(core::mem::size_of::<SLogOutUnLock_JAP_Get>() == 132, "SLogOutUnLock_JAP_Get size");
const _: () = assert!(core::mem::offset_of!(SLogOutUnLock_JAP_Get, lReturn) == 0, "SLogOutUnLock_JAP_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SLogOutUnLock_JAP_Get, szDes) == 4, "SLogOutUnLock_JAP_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadIndexNew_Set>() == 4, "SReqHouseLoadIndexNew_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_Set, nPrimaryKey) == 0, "SReqHouseLoadIndexNew_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadIndexNew_Get>() == 136, "SReqHouseLoadIndexNew_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_Get, lReturn) == 0, "SReqHouseLoadIndexNew_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_Get, szDes) == 4, "SReqHouseLoadIndexNew_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_Get, lNum) == 132, "SReqHouseLoadIndexNew_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadIndexNew_GetSet>() == 60, "SReqHouseLoadIndexNew_GetSet size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nPrimaryKey) == 0, "SReqHouseLoadIndexNew_GetSet.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nParkKey) == 4, "SReqHouseLoadIndexNew_GetSet.nParkKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nHouseKey) == 8, "SReqHouseLoadIndexNew_GetSet.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nStatusKey) == 10, "SReqHouseLoadIndexNew_GetSet.nStatusKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nActorID) == 12, "SReqHouseLoadIndexNew_GetSet.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, szHouseName) == 16, "SReqHouseLoadIndexNew_GetSet.szHouseName offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nLevel) == 48, "SReqHouseLoadIndexNew_GetSet.nLevel offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nIntegral) == 50, "SReqHouseLoadIndexNew_GetSet.nIntegral offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nLastVisit) == 54, "SReqHouseLoadIndexNew_GetSet.nLastVisit offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadIndexNew_GetSet, nSexID) == 58, "SReqHouseLoadIndexNew_GetSet.nSexID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadActorDataNew_Set>() == 8, "SReqHouseLoadActorDataNew_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Set, nPrimaryKey) == 0, "SReqHouseLoadActorDataNew_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Set, nActorID) == 4, "SReqHouseLoadActorDataNew_Set.nActorID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseLoadActorDataNew_Get>() == 3794, "SReqHouseLoadActorDataNew_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, lReturn) == 0, "SReqHouseLoadActorDataNew_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, szDes) == 4, "SReqHouseLoadActorDataNew_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nPrimaryKey) == 132, "SReqHouseLoadActorDataNew_Get.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nParkKey) == 136, "SReqHouseLoadActorDataNew_Get.nParkKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nHouseKey) == 140, "SReqHouseLoadActorDataNew_Get.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nStatusKey) == 142, "SReqHouseLoadActorDataNew_Get.nStatusKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nActorID) == 144, "SReqHouseLoadActorDataNew_Get.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, szHouseName) == 148, "SReqHouseLoadActorDataNew_Get.szHouseName offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nLevel) == 180, "SReqHouseLoadActorDataNew_Get.nLevel offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nIntegral) == 182, "SReqHouseLoadActorDataNew_Get.nIntegral offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nLastVisit) == 186, "SReqHouseLoadActorDataNew_Get.nLastVisit offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nSexID) == 190, "SReqHouseLoadActorDataNew_Get.nSexID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nData) == 192, "SReqHouseLoadActorDataNew_Get.nData offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseLoadActorDataNew_Get, nActorName) == 3776, "SReqHouseLoadActorDataNew_Get.nActorName offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdatePropNew_Set>() == 62, "SReqHouseUpdatePropNew_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nPrimaryKey) == 0, "SReqHouseUpdatePropNew_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nAttchNum) == 4, "SReqHouseUpdatePropNew_Set.nAttchNum offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nActorID) == 8, "SReqHouseUpdatePropNew_Set.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nParkKey) == 12, "SReqHouseUpdatePropNew_Set.nParkKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nHouseKey) == 16, "SReqHouseUpdatePropNew_Set.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nStatusKey) == 18, "SReqHouseUpdatePropNew_Set.nStatusKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nLevel) == 20, "SReqHouseUpdatePropNew_Set.nLevel offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nIntegral) == 22, "SReqHouseUpdatePropNew_Set.nIntegral offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, nLastVisit) == 26, "SReqHouseUpdatePropNew_Set.nLastVisit offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Set, szHouseName) == 30, "SReqHouseUpdatePropNew_Set.szHouseName offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdatePropNew_Get>() == 132, "SReqHouseUpdatePropNew_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Get, lReturn) == 0, "SReqHouseUpdatePropNew_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdatePropNew_Get, szDes) == 4, "SReqHouseUpdatePropNew_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdateDataNew_Set>() == 3592, "SReqHouseUpdateDataNew_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateDataNew_Set, nPrimaryKey) == 0, "SReqHouseUpdateDataNew_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateDataNew_Set, nAttchNum) == 4, "SReqHouseUpdateDataNew_Set.nAttchNum offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateDataNew_Set, nData) == 8, "SReqHouseUpdateDataNew_Set.nData offset");
const _: () = assert!(core::mem::size_of::<SReqHouseUpdateDataNew_Get>() == 132, "SReqHouseUpdateDataNew_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateDataNew_Get, lReturn) == 0, "SReqHouseUpdateDataNew_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseUpdateDataNew_Get, szDes) == 4, "SReqHouseUpdateDataNew_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqHouseAddNewDataNew_Set>() == 14, "SReqHouseAddNewDataNew_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Set, nActorID) == 0, "SReqHouseAddNewDataNew_Set.nActorID offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Set, nHouseKey) == 4, "SReqHouseAddNewDataNew_Set.nHouseKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Set, nPayPrice) == 6, "SReqHouseAddNewDataNew_Set.nPayPrice offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Set, nFormat) == 10, "SReqHouseAddNewDataNew_Set.nFormat offset");
const _: () = assert!(core::mem::size_of::<SReqHouseAddNewDataNew_Get>() == 136, "SReqHouseAddNewDataNew_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Get, lReturn) == 0, "SReqHouseAddNewDataNew_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Get, szDes) == 4, "SReqHouseAddNewDataNew_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseAddNewDataNew_Get, nPrimaryKey) == 132, "SReqHouseAddNewDataNew_Get.nPrimaryKey offset");
const _: () = assert!(core::mem::size_of::<SReqHouseDestoryDataNew_Set>() == 8, "SReqHouseDestoryDataNew_Set size");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryDataNew_Set, nPrimaryKey) == 0, "SReqHouseDestoryDataNew_Set.nPrimaryKey offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryDataNew_Set, lActorID) == 4, "SReqHouseDestoryDataNew_Set.lActorID offset");
const _: () = assert!(core::mem::size_of::<SReqHouseDestoryDataNew_Get>() == 132, "SReqHouseDestoryDataNew_Get size");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryDataNew_Get, lReturn) == 0, "SReqHouseDestoryDataNew_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqHouseDestoryDataNew_Get, szDes) == 4, "SReqHouseDestoryDataNew_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<SReqChatInfoStore_Set>() == 2012, "SReqChatInfoStore_Set size");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Set, lGameWorld) == 0, "SReqChatInfoStore_Set.lGameWorld offset");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Set, lAccountId) == 2, "SReqChatInfoStore_Set.lAccountId offset");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Set, lActorId) == 6, "SReqChatInfoStore_Set.lActorId offset");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Set, lNum) == 10, "SReqChatInfoStore_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Set, ChatInfoBuf) == 12, "SReqChatInfoStore_Set.ChatInfoBuf offset");
const _: () = assert!(core::mem::size_of::<SReqChatInfoStore_Get>() == 132, "SReqChatInfoStore_Get size");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Get, lReturn) == 0, "SReqChatInfoStore_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SReqChatInfoStore_Get, szDes) == 4, "SReqChatInfoStore_Get.szDes offset");
const _: () = assert!(core::mem::size_of::<_SChatInfo>() == 159, "_SChatInfo size");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, lChatType) == 0, "_SChatInfo.lChatType offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, lObjId) == 1, "_SChatInfo.lObjId offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, szReceiver) == 5, "_SChatInfo.szReceiver offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, lReserveTime) == 21, "_SChatInfo.lReserveTime offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, lMapID) == 25, "_SChatInfo.lMapID offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, lLocX) == 27, "_SChatInfo.lLocX offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, lLocY) == 29, "_SChatInfo.lLocY offset");
const _: () = assert!(core::mem::offset_of!(_SChatInfo, szChat) == 31, "_SChatInfo.szChat offset");
const _: () = assert!(core::mem::size_of::<SSelectStatisticsEx_Set>() == 1, "SSelectStatisticsEx_Set size");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_Set, nRankType) == 0, "SSelectStatisticsEx_Set.nRankType offset");
const _: () = assert!(core::mem::size_of::<SSelectStatisticsEx_Get>() == 136, "SSelectStatisticsEx_Get size");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_Get, lReturn) == 0, "SSelectStatisticsEx_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_Get, szDes) == 4, "SSelectStatisticsEx_Get.szDes offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_Get, lNum) == 132, "SSelectStatisticsEx_Get.lNum offset");
const _: () = assert!(core::mem::size_of::<SSelectStatisticsEx_GetSet>() == 151, "SSelectStatisticsEx_GetSet size");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, nRankType) == 0, "SSelectStatisticsEx_GetSet.nRankType offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, lKey) == 1, "SSelectStatisticsEx_GetSet.lKey offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, lIndex) == 5, "SSelectStatisticsEx_GetSet.lIndex offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, lValue1) == 7, "SSelectStatisticsEx_GetSet.lValue1 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, lValue2) == 11, "SSelectStatisticsEx_GetSet.lValue2 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, lValue3) == 15, "SSelectStatisticsEx_GetSet.lValue3 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, lValue4) == 19, "SSelectStatisticsEx_GetSet.lValue4 offset");
const _: () = assert!(core::mem::offset_of!(SSelectStatisticsEx_GetSet, szAttInf) == 23, "SSelectStatisticsEx_GetSet.szAttInf offset");
const _: () = assert!(core::mem::size_of::<SUpdateStatisticsEx_Set>() == 3905, "SUpdateStatisticsEx_Set size");
const _: () = assert!(core::mem::offset_of!(SUpdateStatisticsEx_Set, nRankType) == 0, "SUpdateStatisticsEx_Set.nRankType offset");
const _: () = assert!(core::mem::offset_of!(SUpdateStatisticsEx_Set, lNum) == 1, "SUpdateStatisticsEx_Set.lNum offset");
const _: () = assert!(core::mem::offset_of!(SUpdateStatisticsEx_Set, RankBuf) == 5, "SUpdateStatisticsEx_Set.RankBuf offset");
const _: () = assert!(core::mem::size_of::<SUpdateStatisticsEx_Get>() == 132, "SUpdateStatisticsEx_Get size");
const _: () = assert!(core::mem::offset_of!(SUpdateStatisticsEx_Get, lReturn) == 0, "SUpdateStatisticsEx_Get.lReturn offset");
const _: () = assert!(core::mem::offset_of!(SUpdateStatisticsEx_Get, szDes) == 4, "SUpdateStatisticsEx_Get.szDes offset");
