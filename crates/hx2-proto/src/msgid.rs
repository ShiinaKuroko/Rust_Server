//! 由 tools/rustgen/gen_contracts.py 从 Common/DMsgSubAction.h 生成，请勿手改。
//! MAKE_MSGID(CIRCULTYPE, ACTIONID) = (CIRCULTYPE << 8) | ACTIONID（DMsgSubAction.h:37）
//! 8 个流通类型 / 197 个 MAINACTION_MSGID / 源码里实际构造的 259 条消息键。
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

/// 消息流通类型（DMsgSubAction.h:52-73）。
pub mod circultype {
    pub const CSC: u16 = 1;
    pub const BCM: u16 = 2;
    pub const SS: u16 = 3;
    pub const CC: u16 = 4;
    pub const IC: u16 = 5;
    pub const CSC_S: u16 = 6;
    pub const CSC_C: u16 = 7;
    pub const IC_C: u16 = 8;
}

/// MAINACTION_MSGID 枚举（DMsgSubAction.h:78-1347）。
pub mod action {
    pub const SKILL_ATTACK: u16 = 1;
    pub const SKILL_SET_DATA: u16 = 2;
    pub const SKILL_PRE_OVER: u16 = 3;
    pub const SKILL_BREAK: u16 = 4;
    pub const SKILL_PRE_START: u16 = 5;
    pub const SKILL_PRE_ATTACK_START: u16 = 6;
    pub const SKILL_NOPRE_ATTACK_START: u16 = 7;
    pub const PRE_ATTACK: u16 = 8;
    pub const ATTACK: u16 = 9;
    pub const STOP_ATTACK: u16 = 10;
    pub const STOP_PRE_ATTACK: u16 = 11;
    pub const SKILL_USESKILL: u16 = 12;
    pub const SKILL_BE_USESKILL: u16 = 13;
    pub const SKILL_FAIL: u16 = 14;
    pub const SKILL_UPGRADE: u16 = 15;
    pub const DAMAGE: u16 = 16;
    pub const DAMAGE_REHEARSAL: u16 = 17;
    pub const MAKE_DAMAGE_REHEARSAL: u16 = 18;
    pub const CURE: u16 = 19;
    pub const CURE_REHEARSAL: u16 = 20;
    pub const CREATE: u16 = 21;
    pub const DESTROY: u16 = 22;
    pub const MOVE: u16 = 23;
    pub const REGARDMOVE: u16 = 24;
    pub const CHANGELOCATION: u16 = 25;
    pub const CHANGELOCATION_FOR_SKILL: u16 = 26;
    pub const STAND: u16 = 27;
    pub const CHANGEMOVESTYLE: u16 = 28;
    pub const BORN: u16 = 29;
    pub const CLEAN_SHOW: u16 = 30;
    pub const SENDDATA: u16 = 31;
    pub const SYNC_SINGLE_PROP: u16 = 32;
    pub const SYNC_PUB: u16 = 33;
    pub const SYNC_PROP: u16 = 34;
    pub const HURTFUL: u16 = 35;
    pub const MURDEROUS: u16 = 36;
    pub const RELEASE: u16 = 37;
    pub const DIE: u16 = 38;
    pub const DIESTATE: u16 = 39;
    pub const MAGIC_RELIVE: u16 = 40;
    pub const RELIVE: u16 = 41;
    pub const RELIVE_TIME: u16 = 42;
    pub const STATUS: u16 = 43;
    pub const TRANSMAP: u16 = 44;
    pub const PLAYERLOGIN: u16 = 45;
    pub const PLAYERLOGOUT: u16 = 46;
    pub const WORKSKILL: u16 = 47;
    pub const NEXTMAP: u16 = 48;
    pub const COLD_TIME: u16 = 49;
    pub const SYSTEMMESSAGE: u16 = 50;
    pub const LOOK_ACTOR_EQUIP: u16 = 51;
    pub const HIDE: u16 = 52;
    pub const USEMEDICAMENT: u16 = 53;
    pub const CONJURE: u16 = 54;
    pub const START_OK: u16 = 55;
    pub const BEGIN_STOP: u16 = 56;
    pub const NPCTRADE: u16 = 57;
    pub const VIRTUALTRADE: u16 = 58;
    pub const CHANGE_FIGHT_STATUS: u16 = 59;
    pub const PEERAGE: u16 = 60;
    pub const MEETMONSTER: u16 = 61;
    pub const BATTLE: u16 = 62;
    pub const OPENBOX: u16 = 63;
    pub const RESBOX: u16 = 64;
    pub const ACTORTRADE: u16 = 65;
    pub const BATTLE_CRT_SOLDIER: u16 = 66;
    pub const BATTLE_MSG: u16 = 67;
    pub const CONTAINER: u16 = 68;
    pub const SALE: u16 = 69;
    pub const ONSALE: u16 = 70;
    pub const BTSALE: u16 = 71;
    pub const SYSTEMSALE: u16 = 72;
    pub const ENMITY: u16 = 73;
    pub const AMITY: u16 = 74;
    pub const BE_ENMITY: u16 = 75;
    pub const BE_AMITY: u16 = 76;
    pub const SHORTCUT: u16 = 77;
    pub const UPGRADE_EL: u16 = 78;
    pub const SKILL_ENABLE: u16 = 79;
    pub const WARSHOP: u16 = 80;
    pub const BATTLE_SETDATA: u16 = 81;
    pub const BATTLE_UPDATE: u16 = 82;
    pub const CMD_BP: u16 = 83;
    pub const CHUNNEL: u16 = 84;
    pub const RELATION: u16 = 85;
    pub const STATUS_SPECIAL_COMMOND: u16 = 86;
    pub const TASK: u16 = 87;
    pub const LAND: u16 = 88;
    pub const OPEN_LAND: u16 = 89;
    pub const WORLDMAP: u16 = 90;
    pub const WORLDMAP_SETDATE: u16 = 91;
    pub const WORLDMAP_UPDATE: u16 = 92;
    pub const WORLDMAP_UPDATE_DIGUO: u16 = 93;
    pub const WORLDMAP_UPDATE_LIANBANG: u16 = 94;
    pub const WORLDMAP_ACTOR: u16 = 95;
    pub const WORLDMAP_ACTOR_DIGUO: u16 = 96;
    pub const WORLDMAP_ACTOR_LIANBANG: u16 = 97;
    pub const WORLDMAP_MST: u16 = 98;
    pub const WORLDMAP_MST_DIGUO: u16 = 99;
    pub const WORLDMAP_MST_LIANBANG: u16 = 100;
    pub const THROWGOODS: u16 = 101;
    pub const REBUILD_EQUIP: u16 = 102;
    pub const REBUILD_EQUIP_COMM: u16 = 103;
    pub const HERO_LEARN: u16 = 104;
    pub const ADD_SKILL_EXP: u16 = 105;
    pub const ENDURE: u16 = 106;
    pub const REPAIR_EQUIP: u16 = 107;
    pub const GIVEMONEY: u16 = 108;
    pub const LOOK_ACTOR_DATA: u16 = 109;
    pub const CHIEF_CHANGE: u16 = 110;
    pub const CHANGE_SKILL_USE_STATUS: u16 = 111;
    pub const SUIT_INFO: u16 = 112;
    pub const STOREKIT: u16 = 113;
    pub const WORLDMAP_BUILD: u16 = 114;
    pub const TEAM_PRIZE: u16 = 115;
    pub const WORKSKILL_LEARN: u16 = 116;
    pub const HERO_BORN: u16 = 117;
    pub const LUA_LABLE: u16 = 118;
    pub const POINT_CENTER: u16 = 119;
    pub const BATTLE_CLEAR_SD: u16 = 120;
    pub const FLOWTEXT: u16 = 121;
    pub const TASK_STATUS: u16 = 122;
    pub const OSS_TASK: u16 = 123;
    pub const VIRTUAL_STATUS: u16 = 124;
    pub const GET_USER_DATA: u16 = 125;
    pub const LOADING: u16 = 126;
    pub const GOODSUSE_LUA: u16 = 127;
    pub const OBSERVER_LOC: u16 = 128;
    pub const USE_MATERIAL: u16 = 129;
    pub const SYNC_LOC: u16 = 130;
    pub const MONITOR: u16 = 131;
    pub const COLD_SYNC: u16 = 132;
    pub const CS_LOGINOUT: u16 = 133;
    pub const PRISE_SHOW: u16 = 134;
    pub const JUMP_ATTACK: u16 = 135;
    pub const BAGS_CHG: u16 = 136;
    pub const MSG_EX: u16 = 137;
    pub const CLIENT_TRACE: u16 = 138;
    pub const BAG_VALIDE: u16 = 139;
    pub const BATTLE_UNREGOLDACTOR: u16 = 140;
    pub const EFFECT: u16 = 141;
    pub const MOVE_OVER: u16 = 142;
    pub const PET_CHANGE_AIMODE: u16 = 143;
    pub const PET_NUM: u16 = 144;
    pub const SYNC_MULTI_PROP: u16 = 145;
    pub const SET_PRIZE_ACTOR: u16 = 146;
    pub const SET_NAME_EFFECT: u16 = 147;
    pub const SET_HERO: u16 = 148;
    pub const BROAD_RAIN: u16 = 149;
    pub const ADD_MAGIC_TOMAP: u16 = 150;
    pub const HOUSE: u16 = 151;
    pub const SVR_RESPONSE: u16 = 152;
    pub const WORLDMAP_BEACHHEAD: u16 = 153;
    pub const UNHIDE: u16 = 154;
    pub const WATCH_CREATURE: u16 = 155;
    pub const SyncData: u16 = 156;
    pub const CHANGE_WEATHER: u16 = 157;
    pub const MAP_CAMP_INFO: u16 = 158;
    pub const PET: u16 = 159;
    pub const HOUSETRADE: u16 = 160;
    pub const CLEARYESTDATA: u16 = 161;
    pub const EXPER: u16 = 162;
    pub const SNEER: u16 = 163;
    pub const AUCTION: u16 = 164;
    pub const QQPAYTRANSFER: u16 = 165;
    pub const QQPAYQUERY: u16 = 166;
    pub const STARTWAR: u16 = 167;
    pub const GOODSDROP: u16 = 168;
    pub const PET_AUTO_COLLECT: u16 = 169;
    pub const PET_PICKUP_SWITCH: u16 = 170;
    pub const PET_PICKUP_OVER: u16 = 171;
    pub const CONJED_PET_PROP_CHAG: u16 = 172;
    pub const CONJED_PET_CONJURING_CHAG: u16 = 173;
    pub const SKILLEXP_RECAL: u16 = 174;
    pub const FORBIDDEN_MAKETEAM: u16 = 175;
    pub const PK: u16 = 176;
    pub const HIDE_SCOPE: u16 = 177;
    pub const LOOK_ACTOR_PET: u16 = 178;
    pub const CHIEF_HIDE: u16 = 179;
    pub const VEHICAL: u16 = 180;
    pub const MASTER: u16 = 181;
    pub const NICKNAME: u16 = 182;
    pub const SENDEMAIL: u16 = 183;
    pub const HAIR_CHANGE: u16 = 184;
    pub const BENEFIT_TRAN: u16 = 185;
    pub const TRAN_MSG: u16 = 186;
    pub const SET_SLEEP_INFO: u16 = 187;
    pub const PK_MODE: u16 = 188;
    pub const PK_MODECHG: u16 = 189;
    pub const SKILL_FREE_LEVELUP: u16 = 190;
    pub const PK_STATECHG: u16 = 191;
    pub const LOOK_ACTOR_BATTLEACH: u16 = 192;
    pub const UPDATE_ACTOR_BATTLEACH: u16 = 193;
    pub const LUA_LOAD_FINISH: u16 = 194;
    pub const GOODS_INFO_REFRESH: u16 = 195;
    pub const SET_AUTO_POS: u16 = 196;
    pub const SHOWCAP: u16 = 197;
}

/// 组合消息键：高 8 位流通类型，低 8 位行为码。
#[inline]
pub const fn make_msgid(circultype: u16, actionid: u16) -> u16 {
    (circultype << 8) | actionid
}

#[inline]
pub const fn parse_circultype(msgid: u16) -> u16 {
    msgid >> 8
}

#[inline]
pub const fn parse_actionid(msgid: u16) -> u16 {
    msgid & 0xFF
}

/// 最大消息码（DMsgSubAction.h:46）。
pub const MAIN_ACTION_MSG_MAX: u16 = 0x1000;

/// 源码里实际构造的消息键（去重后），名字是 流通类型_行为码。
pub mod msgid {
    pub const CSC_SKILL_SET_DATA: u16 = 0x0102;
    pub const CSC_SKILL_PRE_OVER: u16 = 0x0103;
    pub const CSC_SKILL_BREAK: u16 = 0x0104;
    pub const CSC_SKILL_PRE_START: u16 = 0x0105;
    pub const CSC_SKILL_PRE_ATTACK_START: u16 = 0x0106;
    pub const CSC_SKILL_NOPRE_ATTACK_START: u16 = 0x0107;
    pub const CSC_PRE_ATTACK: u16 = 0x0108;
    pub const CSC_ATTACK: u16 = 0x0109;
    pub const CSC_STOP_ATTACK: u16 = 0x010A;
    pub const CSC_STOP_PRE_ATTACK: u16 = 0x010B;
    pub const CSC_SKILL_USESKILL: u16 = 0x010C;
    pub const CSC_SKILL_FAIL: u16 = 0x010E;
    pub const CSC_SKILL_UPGRADE: u16 = 0x010F;
    pub const CSC_DAMAGE: u16 = 0x0110;
    pub const CSC_CREATE: u16 = 0x0115;
    pub const CSC_DESTROY: u16 = 0x0116;
    pub const CSC_MOVE: u16 = 0x0117;
    pub const CSC_CHANGELOCATION: u16 = 0x0119;
    pub const CSC_CHANGELOCATION_FOR_SKILL: u16 = 0x011A;
    pub const CSC_STAND: u16 = 0x011B;
    pub const CSC_CHANGEMOVESTYLE: u16 = 0x011C;
    pub const CSC_CLEAN_SHOW: u16 = 0x011E;
    pub const CSC_SYNC_SINGLE_PROP: u16 = 0x0120;
    pub const CSC_SYNC_PUB: u16 = 0x0121;
    pub const CSC_SYNC_PROP: u16 = 0x0122;
    pub const CSC_DIE: u16 = 0x0126;
    pub const CSC_MAGIC_RELIVE: u16 = 0x0128;
    pub const CSC_RELIVE: u16 = 0x0129;
    pub const CSC_PLAYERLOGOUT: u16 = 0x012E;
    pub const CSC_WORKSKILL: u16 = 0x012F;
    pub const CSC_NEXTMAP: u16 = 0x0130;
    pub const CSC_COLD_TIME: u16 = 0x0131;
    pub const CSC_LOOK_ACTOR_EQUIP: u16 = 0x0133;
    pub const CSC_HIDE: u16 = 0x0134;
    pub const CSC_USEMEDICAMENT: u16 = 0x0135;
    pub const CSC_NPCTRADE: u16 = 0x0139;
    pub const CSC_VIRTUALTRADE: u16 = 0x013A;
    pub const CSC_CHANGE_FIGHT_STATUS: u16 = 0x013B;
    pub const CSC_MEETMONSTER: u16 = 0x013D;
    pub const CSC_BATTLE: u16 = 0x013E;
    pub const CSC_OPENBOX: u16 = 0x013F;
    pub const CSC_RESBOX: u16 = 0x0140;
    pub const CSC_ACTORTRADE: u16 = 0x0141;
    pub const CSC_CONTAINER: u16 = 0x0144;
    pub const CSC_SALE: u16 = 0x0145;
    pub const CSC_ONSALE: u16 = 0x0146;
    pub const CSC_BTSALE: u16 = 0x0147;
    pub const CSC_SYSTEMSALE: u16 = 0x0148;
    pub const CSC_SHORTCUT: u16 = 0x014D;
    pub const CSC_UPGRADE_EL: u16 = 0x014E;
    pub const CSC_SKILL_ENABLE: u16 = 0x014F;
    pub const CSC_WARSHOP: u16 = 0x0150;
    pub const CSC_BATTLE_SETDATA: u16 = 0x0151;
    pub const CSC_BATTLE_UPDATE: u16 = 0x0152;
    pub const CSC_CHUNNEL: u16 = 0x0154;
    pub const CSC_TASK: u16 = 0x0157;
    pub const CSC_LAND: u16 = 0x0158;
    pub const CSC_WORLDMAP_SETDATE: u16 = 0x015B;
    pub const CSC_WORLDMAP_UPDATE: u16 = 0x015C;
    pub const CSC_WORLDMAP_ACTOR: u16 = 0x015F;
    pub const CSC_WORLDMAP_MST: u16 = 0x0162;
    pub const CSC_THROWGOODS: u16 = 0x0165;
    pub const CSC_REBUILD_EQUIP_COMM: u16 = 0x0167;
    pub const CSC_HERO_LEARN: u16 = 0x0168;
    pub const CSC_ADD_SKILL_EXP: u16 = 0x0169;
    pub const CSC_ENDURE: u16 = 0x016A;
    pub const CSC_REPAIR_EQUIP: u16 = 0x016B;
    pub const CSC_GIVEMONEY: u16 = 0x016C;
    pub const CSC_LOOK_ACTOR_DATA: u16 = 0x016D;
    pub const CSC_CHANGE_SKILL_USE_STATUS: u16 = 0x016F;
    pub const CSC_STOREKIT: u16 = 0x0171;
    pub const CSC_WORLDMAP_BUILD: u16 = 0x0172;
    pub const CSC_LUA_LABLE: u16 = 0x0176;
    pub const CSC_POINT_CENTER: u16 = 0x0177;
    pub const CSC_FLOWTEXT: u16 = 0x0179;
    pub const CSC_TASK_STATUS: u16 = 0x017A;
    pub const CSC_VIRTUAL_STATUS: u16 = 0x017C;
    pub const CSC_LOADING: u16 = 0x017E;
    pub const CSC_GOODSUSE_LUA: u16 = 0x017F;
    pub const CSC_OBSERVER_LOC: u16 = 0x0180;
    pub const CSC_SYNC_LOC: u16 = 0x0182;
    pub const CSC_MONITOR: u16 = 0x0183;
    pub const CSC_COLD_SYNC: u16 = 0x0184;
    pub const CSC_PRISE_SHOW: u16 = 0x0186;
    pub const CSC_JUMP_ATTACK: u16 = 0x0187;
    pub const CSC_MSG_EX: u16 = 0x0189;
    pub const CSC_CLIENT_TRACE: u16 = 0x018A;
    pub const CSC_BAG_VALIDE: u16 = 0x018B;
    pub const CSC_PET_CHANGE_AIMODE: u16 = 0x018F;
    pub const CSC_PET_NUM: u16 = 0x0190;
    pub const CSC_SYNC_MULTI_PROP: u16 = 0x0191;
    pub const CSC_SET_PRIZE_ACTOR: u16 = 0x0192;
    pub const CSC_SET_NAME_EFFECT: u16 = 0x0193;
    pub const CSC_SET_HERO: u16 = 0x0194;
    pub const CSC_BROAD_RAIN: u16 = 0x0195;
    pub const CSC_ADD_MAGIC_TOMAP: u16 = 0x0196;
    pub const CSC_HOUSE: u16 = 0x0197;
    pub const CSC_SVR_RESPONSE: u16 = 0x0198;
    pub const CSC_WATCH_CREATURE: u16 = 0x019B;
    pub const CSC_SyncData: u16 = 0x019C;
    pub const CSC_CHANGE_WEATHER: u16 = 0x019D;
    pub const CSC_MAP_CAMP_INFO: u16 = 0x019E;
    pub const CSC_PET: u16 = 0x019F;
    pub const CSC_HOUSETRADE: u16 = 0x01A0;
    pub const CSC_SNEER: u16 = 0x01A3;
    pub const CSC_AUCTION: u16 = 0x01A4;
    pub const CSC_QQPAYTRANSFER: u16 = 0x01A5;
    pub const CSC_QQPAYQUERY: u16 = 0x01A6;
    pub const CSC_STARTWAR: u16 = 0x01A7;
    pub const CSC_PET_AUTO_COLLECT: u16 = 0x01A9;
    pub const CSC_PET_PICKUP_SWITCH: u16 = 0x01AA;
    pub const CSC_PET_PICKUP_OVER: u16 = 0x01AB;
    pub const CSC_PK: u16 = 0x01B0;
    pub const CSC_LOOK_ACTOR_PET: u16 = 0x01B2;
    pub const CSC_VEHICAL: u16 = 0x01B4;
    pub const CSC_MASTER: u16 = 0x01B5;
    pub const CSC_NICKNAME: u16 = 0x01B6;
    pub const CSC_HAIR_CHANGE: u16 = 0x01B8;
    pub const CSC_TRAN_MSG: u16 = 0x01BA;
    pub const CSC_SET_SLEEP_INFO: u16 = 0x01BB;
    pub const CSC_PK_MODE: u16 = 0x01BC;
    pub const CSC_PK_MODECHG: u16 = 0x01BD;
    pub const CSC_SKILL_FREE_LEVELUP: u16 = 0x01BE;
    pub const CSC_PK_STATECHG: u16 = 0x01BF;
    pub const CSC_LOOK_ACTOR_BATTLEACH: u16 = 0x01C0;
    pub const CSC_UPDATE_ACTOR_BATTLEACH: u16 = 0x01C1;
    pub const CSC_SET_AUTO_POS: u16 = 0x01C4;
    pub const CSC_SHOWCAP: u16 = 0x01C5;
    pub const BCM_PRE_ATTACK: u16 = 0x0208;
    pub const BCM_ATTACK: u16 = 0x0209;
    pub const BCM_STOP_ATTACK: u16 = 0x020A;
    pub const BCM_STOP_PRE_ATTACK: u16 = 0x020B;
    pub const BCM_SKILL_USESKILL: u16 = 0x020C;
    pub const BCM_CREATE: u16 = 0x0215;
    pub const BCM_DESTROY: u16 = 0x0216;
    pub const BCM_MOVE: u16 = 0x0217;
    pub const BCM_CHANGELOCATION: u16 = 0x0219;
    pub const BCM_CHANGELOCATION_FOR_SKILL: u16 = 0x021A;
    pub const BCM_STAND: u16 = 0x021B;
    pub const BCM_SENDDATA: u16 = 0x021F;
    pub const BCM_SYNC_PUB: u16 = 0x0221;
    pub const BCM_DIE: u16 = 0x0226;
    pub const BCM_HIDE: u16 = 0x0234;
    pub const BCM_FLOWTEXT: u16 = 0x0279;
    pub const BCM_JUMP_ATTACK: u16 = 0x0287;
    pub const BCM_UNHIDE: u16 = 0x029A;
    pub const BCM_GOODSDROP: u16 = 0x02A8;
    pub const SS_SKILL_ATTACK: u16 = 0x0301;
    pub const SS_SKILL_BREAK: u16 = 0x0304;
    pub const SS_SKILL_PRE_START: u16 = 0x0305;
    pub const SS_SKILL_PRE_ATTACK_START: u16 = 0x0306;
    pub const SS_SKILL_NOPRE_ATTACK_START: u16 = 0x0307;
    pub const SS_SKILL_USESKILL: u16 = 0x030C;
    pub const SS_SKILL_BE_USESKILL: u16 = 0x030D;
    pub const SS_DAMAGE: u16 = 0x0310;
    pub const SS_DAMAGE_REHEARSAL: u16 = 0x0311;
    pub const SS_MAKE_DAMAGE_REHEARSAL: u16 = 0x0312;
    pub const SS_CURE: u16 = 0x0313;
    pub const SS_CURE_REHEARSAL: u16 = 0x0314;
    pub const SS_CREATE: u16 = 0x0315;
    pub const SS_DESTROY: u16 = 0x0316;
    pub const SS_MOVE: u16 = 0x0317;
    pub const SS_REGARDMOVE: u16 = 0x0318;
    pub const SS_CHANGELOCATION: u16 = 0x0319;
    pub const SS_CHANGELOCATION_FOR_SKILL: u16 = 0x031A;
    pub const SS_STAND: u16 = 0x031B;
    pub const SS_CHANGEMOVESTYLE: u16 = 0x031C;
    pub const SS_BORN: u16 = 0x031D;
    pub const SS_SENDDATA: u16 = 0x031F;
    pub const SS_MURDEROUS: u16 = 0x0324;
    pub const SS_RELEASE: u16 = 0x0325;
    pub const SS_DIE: u16 = 0x0326;
    pub const SS_DIESTATE: u16 = 0x0327;
    pub const SS_RELIVE: u16 = 0x0329;
    pub const SS_STATUS: u16 = 0x032B;
    pub const SS_TRANSMAP: u16 = 0x032C;
    pub const SS_PLAYERLOGIN: u16 = 0x032D;
    pub const SS_PLAYERLOGOUT: u16 = 0x032E;
    pub const SS_NEXTMAP: u16 = 0x0330;
    pub const SS_SYSTEMMESSAGE: u16 = 0x0332;
    pub const SS_USEMEDICAMENT: u16 = 0x0335;
    pub const SS_START_OK: u16 = 0x0337;
    pub const SS_BEGIN_STOP: u16 = 0x0338;
    pub const SS_NPCTRADE: u16 = 0x0339;
    pub const SS_VIRTUALTRADE: u16 = 0x033A;
    pub const SS_MEETMONSTER: u16 = 0x033D;
    pub const SS_BATTLE: u16 = 0x033E;
    pub const SS_OPENBOX: u16 = 0x033F;
    pub const SS_ACTORTRADE: u16 = 0x0341;
    pub const SS_BATTLE_MSG: u16 = 0x0343;
    pub const SS_BTSALE: u16 = 0x0347;
    pub const SS_SYSTEMSALE: u16 = 0x0348;
    pub const SS_ENMITY: u16 = 0x0349;
    pub const SS_BE_ENMITY: u16 = 0x034B;
    pub const SS_UPGRADE_EL: u16 = 0x034E;
    pub const SS_WARSHOP: u16 = 0x0350;
    pub const SS_BATTLE_UPDATE: u16 = 0x0352;
    pub const SS_STATUS_SPECIAL_COMMOND: u16 = 0x0356;
    pub const SS_OPEN_LAND: u16 = 0x0359;
    pub const SS_WORLDMAP_UPDATE_DIGUO: u16 = 0x035D;
    pub const SS_WORLDMAP_UPDATE_LIANBANG: u16 = 0x035E;
    pub const SS_WORLDMAP_ACTOR_DIGUO: u16 = 0x0360;
    pub const SS_WORLDMAP_ACTOR_LIANBANG: u16 = 0x0361;
    pub const SS_WORLDMAP_MST_DIGUO: u16 = 0x0363;
    pub const SS_WORLDMAP_MST_LIANBANG: u16 = 0x0364;
    pub const SS_REBUILD_EQUIP: u16 = 0x0366;
    pub const SS_HERO_LEARN: u16 = 0x0368;
    pub const SS_CHIEF_CHANGE: u16 = 0x036E;
    pub const SS_STOREKIT: u16 = 0x0371;
    pub const SS_WORLDMAP_BUILD: u16 = 0x0372;
    pub const SS_TEAM_PRIZE: u16 = 0x0373;
    pub const SS_WORKSKILL_LEARN: u16 = 0x0374;
    pub const SS_BATTLE_CLEAR_SD: u16 = 0x0378;
    pub const SS_OSS_TASK: u16 = 0x037B;
    pub const SS_GET_USER_DATA: u16 = 0x037D;
    pub const SS_CS_LOGINOUT: u16 = 0x0385;
    pub const SS_BAGS_CHG: u16 = 0x0388;
    pub const SS_EFFECT: u16 = 0x038D;
    pub const SS_HOUSE: u16 = 0x0397;
    pub const SS_UNHIDE: u16 = 0x039A;
    pub const SS_HOUSETRADE: u16 = 0x03A0;
    pub const SS_CLEARYESTDATA: u16 = 0x03A1;
    pub const SS_EXPER: u16 = 0x03A2;
    pub const SS_SNEER: u16 = 0x03A3;
    pub const SS_STARTWAR: u16 = 0x03A7;
    pub const SS_SKILLEXP_RECAL: u16 = 0x03AE;
    pub const SS_FORBIDDEN_MAKETEAM: u16 = 0x03AF;
    pub const SS_CHIEF_HIDE: u16 = 0x03B3;
    pub const SS_SENDEMAIL: u16 = 0x03B7;
    pub const SS_BENEFIT_TRAN: u16 = 0x03B9;
    pub const SS_LUA_LOAD_FINISH: u16 = 0x03C2;
    pub const CC_PRE_ATTACK: u16 = 0x0408;
    pub const CC_ATTACK: u16 = 0x0409;
    pub const CC_STOP_ATTACK: u16 = 0x040A;
    pub const CC_STOP_PRE_ATTACK: u16 = 0x040B;
    pub const CC_SKILL_UPGRADE: u16 = 0x040F;
    pub const CC_MOVE: u16 = 0x0417;
    pub const CC_STAND: u16 = 0x041B;
    pub const CC_CHANGEMOVESTYLE: u16 = 0x041C;
    pub const CC_BORN: u16 = 0x041D;
    pub const CC_SYNC_PROP: u16 = 0x0422;
    pub const CC_RELEASE: u16 = 0x0425;
    pub const CC_DIE: u16 = 0x0426;
    pub const CC_RELIVE: u16 = 0x0429;
    pub const CC_WORKSKILL: u16 = 0x042F;
    pub const CC_SYSTEMMESSAGE: u16 = 0x0432;
    pub const CC_HERO_BORN: u16 = 0x0475;
    pub const CC_USE_MATERIAL: u16 = 0x0481;
    pub const CC_MOVE_OVER: u16 = 0x048E;
    pub const CC_SNEER: u16 = 0x04A3;
    pub const CC_CONJED_PET_PROP_CHAG: u16 = 0x04AC;
    pub const CC_CONJED_PET_CONJURING_CHAG: u16 = 0x04AD;
    pub const CC_HIDE_SCOPE: u16 = 0x04B1;
    pub const CC_GOODS_INFO_REFRESH: u16 = 0x04C3;
    pub const IC_SKILL_ATTACK: u16 = 0x0501;
    pub const IC_MOVE: u16 = 0x0517;
    pub const CSC_S_MOVE: u16 = 0x0617;
    /// 不是源码的 MAKE_MSGID(CSC, STATUS) = 0x012B。version.1 客户端
    /// StatusClient!0x10007330（状态 OnAction）用 pEvent->vtable[1]() != 0x103D
    /// 硬编码过滤自己的事件，发 0x012B 时一个订阅者都匹配不上，包被静默丢弃。
    /// （2026-11-27 实测：喝药时服务端全链路正常、面板也重算了，客户端却毫无反应。）
    pub const CSC_STATUS: u16 = 0x103D;
    /// 不是源码的 MAKE_MSGID(CSC, SYSTEMMESSAGE) = 0x0132。version.1 客户端
    /// ChatClient!0x10004402（Create）里第一条 AddListener 就是
    /// AddListener(&this+0x8C, 0x103E, 3, 0)，接收器 = CSysMsgReceiver；
    /// 它紧挨着状态号 0x103D。root=6 那条通道是断线错误框，不能用来做业务提示。
    pub const CSC_SYSTEMMESSAGE: u16 = 0x103E;
}

/// 全部消息键表：(值, 名字)，按值排序，运行时查表用。
pub const ALL_MSGIDS: [(u16, &'static str); 259] = [
    (0x0102, "CSC_SKILL_SET_DATA"),
    (0x0103, "CSC_SKILL_PRE_OVER"),
    (0x0104, "CSC_SKILL_BREAK"),
    (0x0105, "CSC_SKILL_PRE_START"),
    (0x0106, "CSC_SKILL_PRE_ATTACK_START"),
    (0x0107, "CSC_SKILL_NOPRE_ATTACK_START"),
    (0x0108, "CSC_PRE_ATTACK"),
    (0x0109, "CSC_ATTACK"),
    (0x010A, "CSC_STOP_ATTACK"),
    (0x010B, "CSC_STOP_PRE_ATTACK"),
    (0x010C, "CSC_SKILL_USESKILL"),
    (0x010E, "CSC_SKILL_FAIL"),
    (0x010F, "CSC_SKILL_UPGRADE"),
    (0x0110, "CSC_DAMAGE"),
    (0x0115, "CSC_CREATE"),
    (0x0116, "CSC_DESTROY"),
    (0x0117, "CSC_MOVE"),
    (0x0119, "CSC_CHANGELOCATION"),
    (0x011A, "CSC_CHANGELOCATION_FOR_SKILL"),
    (0x011B, "CSC_STAND"),
    (0x011C, "CSC_CHANGEMOVESTYLE"),
    (0x011E, "CSC_CLEAN_SHOW"),
    (0x0120, "CSC_SYNC_SINGLE_PROP"),
    (0x0121, "CSC_SYNC_PUB"),
    (0x0122, "CSC_SYNC_PROP"),
    (0x0126, "CSC_DIE"),
    (0x0128, "CSC_MAGIC_RELIVE"),
    (0x0129, "CSC_RELIVE"),
    (0x012E, "CSC_PLAYERLOGOUT"),
    (0x012F, "CSC_WORKSKILL"),
    (0x0130, "CSC_NEXTMAP"),
    (0x0131, "CSC_COLD_TIME"),
    (0x0133, "CSC_LOOK_ACTOR_EQUIP"),
    (0x0134, "CSC_HIDE"),
    (0x0135, "CSC_USEMEDICAMENT"),
    (0x0139, "CSC_NPCTRADE"),
    (0x013A, "CSC_VIRTUALTRADE"),
    (0x013B, "CSC_CHANGE_FIGHT_STATUS"),
    (0x013D, "CSC_MEETMONSTER"),
    (0x013E, "CSC_BATTLE"),
    (0x013F, "CSC_OPENBOX"),
    (0x0140, "CSC_RESBOX"),
    (0x0141, "CSC_ACTORTRADE"),
    (0x0144, "CSC_CONTAINER"),
    (0x0145, "CSC_SALE"),
    (0x0146, "CSC_ONSALE"),
    (0x0147, "CSC_BTSALE"),
    (0x0148, "CSC_SYSTEMSALE"),
    (0x014D, "CSC_SHORTCUT"),
    (0x014E, "CSC_UPGRADE_EL"),
    (0x014F, "CSC_SKILL_ENABLE"),
    (0x0150, "CSC_WARSHOP"),
    (0x0151, "CSC_BATTLE_SETDATA"),
    (0x0152, "CSC_BATTLE_UPDATE"),
    (0x0154, "CSC_CHUNNEL"),
    (0x0157, "CSC_TASK"),
    (0x0158, "CSC_LAND"),
    (0x015B, "CSC_WORLDMAP_SETDATE"),
    (0x015C, "CSC_WORLDMAP_UPDATE"),
    (0x015F, "CSC_WORLDMAP_ACTOR"),
    (0x0162, "CSC_WORLDMAP_MST"),
    (0x0165, "CSC_THROWGOODS"),
    (0x0167, "CSC_REBUILD_EQUIP_COMM"),
    (0x0168, "CSC_HERO_LEARN"),
    (0x0169, "CSC_ADD_SKILL_EXP"),
    (0x016A, "CSC_ENDURE"),
    (0x016B, "CSC_REPAIR_EQUIP"),
    (0x016C, "CSC_GIVEMONEY"),
    (0x016D, "CSC_LOOK_ACTOR_DATA"),
    (0x016F, "CSC_CHANGE_SKILL_USE_STATUS"),
    (0x0171, "CSC_STOREKIT"),
    (0x0172, "CSC_WORLDMAP_BUILD"),
    (0x0176, "CSC_LUA_LABLE"),
    (0x0177, "CSC_POINT_CENTER"),
    (0x0179, "CSC_FLOWTEXT"),
    (0x017A, "CSC_TASK_STATUS"),
    (0x017C, "CSC_VIRTUAL_STATUS"),
    (0x017E, "CSC_LOADING"),
    (0x017F, "CSC_GOODSUSE_LUA"),
    (0x0180, "CSC_OBSERVER_LOC"),
    (0x0182, "CSC_SYNC_LOC"),
    (0x0183, "CSC_MONITOR"),
    (0x0184, "CSC_COLD_SYNC"),
    (0x0186, "CSC_PRISE_SHOW"),
    (0x0187, "CSC_JUMP_ATTACK"),
    (0x0189, "CSC_MSG_EX"),
    (0x018A, "CSC_CLIENT_TRACE"),
    (0x018B, "CSC_BAG_VALIDE"),
    (0x018F, "CSC_PET_CHANGE_AIMODE"),
    (0x0190, "CSC_PET_NUM"),
    (0x0191, "CSC_SYNC_MULTI_PROP"),
    (0x0192, "CSC_SET_PRIZE_ACTOR"),
    (0x0193, "CSC_SET_NAME_EFFECT"),
    (0x0194, "CSC_SET_HERO"),
    (0x0195, "CSC_BROAD_RAIN"),
    (0x0196, "CSC_ADD_MAGIC_TOMAP"),
    (0x0197, "CSC_HOUSE"),
    (0x0198, "CSC_SVR_RESPONSE"),
    (0x019B, "CSC_WATCH_CREATURE"),
    (0x019C, "CSC_SyncData"),
    (0x019D, "CSC_CHANGE_WEATHER"),
    (0x019E, "CSC_MAP_CAMP_INFO"),
    (0x019F, "CSC_PET"),
    (0x01A0, "CSC_HOUSETRADE"),
    (0x01A3, "CSC_SNEER"),
    (0x01A4, "CSC_AUCTION"),
    (0x01A5, "CSC_QQPAYTRANSFER"),
    (0x01A6, "CSC_QQPAYQUERY"),
    (0x01A7, "CSC_STARTWAR"),
    (0x01A9, "CSC_PET_AUTO_COLLECT"),
    (0x01AA, "CSC_PET_PICKUP_SWITCH"),
    (0x01AB, "CSC_PET_PICKUP_OVER"),
    (0x01B0, "CSC_PK"),
    (0x01B2, "CSC_LOOK_ACTOR_PET"),
    (0x01B4, "CSC_VEHICAL"),
    (0x01B5, "CSC_MASTER"),
    (0x01B6, "CSC_NICKNAME"),
    (0x01B8, "CSC_HAIR_CHANGE"),
    (0x01BA, "CSC_TRAN_MSG"),
    (0x01BB, "CSC_SET_SLEEP_INFO"),
    (0x01BC, "CSC_PK_MODE"),
    (0x01BD, "CSC_PK_MODECHG"),
    (0x01BE, "CSC_SKILL_FREE_LEVELUP"),
    (0x01BF, "CSC_PK_STATECHG"),
    (0x01C0, "CSC_LOOK_ACTOR_BATTLEACH"),
    (0x01C1, "CSC_UPDATE_ACTOR_BATTLEACH"),
    (0x01C4, "CSC_SET_AUTO_POS"),
    (0x01C5, "CSC_SHOWCAP"),
    (0x0208, "BCM_PRE_ATTACK"),
    (0x0209, "BCM_ATTACK"),
    (0x020A, "BCM_STOP_ATTACK"),
    (0x020B, "BCM_STOP_PRE_ATTACK"),
    (0x020C, "BCM_SKILL_USESKILL"),
    (0x0215, "BCM_CREATE"),
    (0x0216, "BCM_DESTROY"),
    (0x0217, "BCM_MOVE"),
    (0x0219, "BCM_CHANGELOCATION"),
    (0x021A, "BCM_CHANGELOCATION_FOR_SKILL"),
    (0x021B, "BCM_STAND"),
    (0x021F, "BCM_SENDDATA"),
    (0x0221, "BCM_SYNC_PUB"),
    (0x0226, "BCM_DIE"),
    (0x0234, "BCM_HIDE"),
    (0x0279, "BCM_FLOWTEXT"),
    (0x0287, "BCM_JUMP_ATTACK"),
    (0x029A, "BCM_UNHIDE"),
    (0x02A8, "BCM_GOODSDROP"),
    (0x0301, "SS_SKILL_ATTACK"),
    (0x0304, "SS_SKILL_BREAK"),
    (0x0305, "SS_SKILL_PRE_START"),
    (0x0306, "SS_SKILL_PRE_ATTACK_START"),
    (0x0307, "SS_SKILL_NOPRE_ATTACK_START"),
    (0x030C, "SS_SKILL_USESKILL"),
    (0x030D, "SS_SKILL_BE_USESKILL"),
    (0x0310, "SS_DAMAGE"),
    (0x0311, "SS_DAMAGE_REHEARSAL"),
    (0x0312, "SS_MAKE_DAMAGE_REHEARSAL"),
    (0x0313, "SS_CURE"),
    (0x0314, "SS_CURE_REHEARSAL"),
    (0x0315, "SS_CREATE"),
    (0x0316, "SS_DESTROY"),
    (0x0317, "SS_MOVE"),
    (0x0318, "SS_REGARDMOVE"),
    (0x0319, "SS_CHANGELOCATION"),
    (0x031A, "SS_CHANGELOCATION_FOR_SKILL"),
    (0x031B, "SS_STAND"),
    (0x031C, "SS_CHANGEMOVESTYLE"),
    (0x031D, "SS_BORN"),
    (0x031F, "SS_SENDDATA"),
    (0x0324, "SS_MURDEROUS"),
    (0x0325, "SS_RELEASE"),
    (0x0326, "SS_DIE"),
    (0x0327, "SS_DIESTATE"),
    (0x0329, "SS_RELIVE"),
    (0x032B, "SS_STATUS"),
    (0x032C, "SS_TRANSMAP"),
    (0x032D, "SS_PLAYERLOGIN"),
    (0x032E, "SS_PLAYERLOGOUT"),
    (0x0330, "SS_NEXTMAP"),
    (0x0332, "SS_SYSTEMMESSAGE"),
    (0x0335, "SS_USEMEDICAMENT"),
    (0x0337, "SS_START_OK"),
    (0x0338, "SS_BEGIN_STOP"),
    (0x0339, "SS_NPCTRADE"),
    (0x033A, "SS_VIRTUALTRADE"),
    (0x033D, "SS_MEETMONSTER"),
    (0x033E, "SS_BATTLE"),
    (0x033F, "SS_OPENBOX"),
    (0x0341, "SS_ACTORTRADE"),
    (0x0343, "SS_BATTLE_MSG"),
    (0x0347, "SS_BTSALE"),
    (0x0348, "SS_SYSTEMSALE"),
    (0x0349, "SS_ENMITY"),
    (0x034B, "SS_BE_ENMITY"),
    (0x034E, "SS_UPGRADE_EL"),
    (0x0350, "SS_WARSHOP"),
    (0x0352, "SS_BATTLE_UPDATE"),
    (0x0356, "SS_STATUS_SPECIAL_COMMOND"),
    (0x0359, "SS_OPEN_LAND"),
    (0x035D, "SS_WORLDMAP_UPDATE_DIGUO"),
    (0x035E, "SS_WORLDMAP_UPDATE_LIANBANG"),
    (0x0360, "SS_WORLDMAP_ACTOR_DIGUO"),
    (0x0361, "SS_WORLDMAP_ACTOR_LIANBANG"),
    (0x0363, "SS_WORLDMAP_MST_DIGUO"),
    (0x0364, "SS_WORLDMAP_MST_LIANBANG"),
    (0x0366, "SS_REBUILD_EQUIP"),
    (0x0368, "SS_HERO_LEARN"),
    (0x036E, "SS_CHIEF_CHANGE"),
    (0x0371, "SS_STOREKIT"),
    (0x0372, "SS_WORLDMAP_BUILD"),
    (0x0373, "SS_TEAM_PRIZE"),
    (0x0374, "SS_WORKSKILL_LEARN"),
    (0x0378, "SS_BATTLE_CLEAR_SD"),
    (0x037B, "SS_OSS_TASK"),
    (0x037D, "SS_GET_USER_DATA"),
    (0x0385, "SS_CS_LOGINOUT"),
    (0x0388, "SS_BAGS_CHG"),
    (0x038D, "SS_EFFECT"),
    (0x0397, "SS_HOUSE"),
    (0x039A, "SS_UNHIDE"),
    (0x03A0, "SS_HOUSETRADE"),
    (0x03A1, "SS_CLEARYESTDATA"),
    (0x03A2, "SS_EXPER"),
    (0x03A3, "SS_SNEER"),
    (0x03A7, "SS_STARTWAR"),
    (0x03AE, "SS_SKILLEXP_RECAL"),
    (0x03AF, "SS_FORBIDDEN_MAKETEAM"),
    (0x03B3, "SS_CHIEF_HIDE"),
    (0x03B7, "SS_SENDEMAIL"),
    (0x03B9, "SS_BENEFIT_TRAN"),
    (0x03C2, "SS_LUA_LOAD_FINISH"),
    (0x0408, "CC_PRE_ATTACK"),
    (0x0409, "CC_ATTACK"),
    (0x040A, "CC_STOP_ATTACK"),
    (0x040B, "CC_STOP_PRE_ATTACK"),
    (0x040F, "CC_SKILL_UPGRADE"),
    (0x0417, "CC_MOVE"),
    (0x041B, "CC_STAND"),
    (0x041C, "CC_CHANGEMOVESTYLE"),
    (0x041D, "CC_BORN"),
    (0x0422, "CC_SYNC_PROP"),
    (0x0425, "CC_RELEASE"),
    (0x0426, "CC_DIE"),
    (0x0429, "CC_RELIVE"),
    (0x042F, "CC_WORKSKILL"),
    (0x0432, "CC_SYSTEMMESSAGE"),
    (0x0475, "CC_HERO_BORN"),
    (0x0481, "CC_USE_MATERIAL"),
    (0x048E, "CC_MOVE_OVER"),
    (0x04A3, "CC_SNEER"),
    (0x04AC, "CC_CONJED_PET_PROP_CHAG"),
    (0x04AD, "CC_CONJED_PET_CONJURING_CHAG"),
    (0x04B1, "CC_HIDE_SCOPE"),
    (0x04C3, "CC_GOODS_INFO_REFRESH"),
    (0x0501, "IC_SKILL_ATTACK"),
    (0x0517, "IC_MOVE"),
    (0x0617, "CSC_S_MOVE"),
    (0x103D, "CSC_STATUS"),
    (0x103E, "CSC_SYSTEMMESSAGE"),
];

// ===== 编译期断言：每个消息键都必须等于 make_msgid(流通类型, 行为码) =====
const _: () = assert!(msgid::CSC_SKILL_SET_DATA == make_msgid(circultype::CSC, action::SKILL_SET_DATA));
const _: () = assert!(msgid::CSC_SKILL_PRE_OVER == make_msgid(circultype::CSC, action::SKILL_PRE_OVER));
const _: () = assert!(msgid::CSC_SKILL_BREAK == make_msgid(circultype::CSC, action::SKILL_BREAK));
const _: () = assert!(msgid::CSC_SKILL_PRE_START == make_msgid(circultype::CSC, action::SKILL_PRE_START));
const _: () = assert!(msgid::CSC_SKILL_PRE_ATTACK_START == make_msgid(circultype::CSC, action::SKILL_PRE_ATTACK_START));
const _: () = assert!(msgid::CSC_SKILL_NOPRE_ATTACK_START == make_msgid(circultype::CSC, action::SKILL_NOPRE_ATTACK_START));
const _: () = assert!(msgid::CSC_PRE_ATTACK == make_msgid(circultype::CSC, action::PRE_ATTACK));
const _: () = assert!(msgid::CSC_ATTACK == make_msgid(circultype::CSC, action::ATTACK));
const _: () = assert!(msgid::CSC_STOP_ATTACK == make_msgid(circultype::CSC, action::STOP_ATTACK));
const _: () = assert!(msgid::CSC_STOP_PRE_ATTACK == make_msgid(circultype::CSC, action::STOP_PRE_ATTACK));
const _: () = assert!(msgid::CSC_SKILL_USESKILL == make_msgid(circultype::CSC, action::SKILL_USESKILL));
const _: () = assert!(msgid::CSC_SKILL_FAIL == make_msgid(circultype::CSC, action::SKILL_FAIL));
const _: () = assert!(msgid::CSC_SKILL_UPGRADE == make_msgid(circultype::CSC, action::SKILL_UPGRADE));
const _: () = assert!(msgid::CSC_DAMAGE == make_msgid(circultype::CSC, action::DAMAGE));
const _: () = assert!(msgid::CSC_CREATE == make_msgid(circultype::CSC, action::CREATE));
const _: () = assert!(msgid::CSC_DESTROY == make_msgid(circultype::CSC, action::DESTROY));
const _: () = assert!(msgid::CSC_MOVE == make_msgid(circultype::CSC, action::MOVE));
const _: () = assert!(msgid::CSC_CHANGELOCATION == make_msgid(circultype::CSC, action::CHANGELOCATION));
const _: () = assert!(msgid::CSC_CHANGELOCATION_FOR_SKILL == make_msgid(circultype::CSC, action::CHANGELOCATION_FOR_SKILL));
const _: () = assert!(msgid::CSC_STAND == make_msgid(circultype::CSC, action::STAND));
const _: () = assert!(msgid::CSC_CHANGEMOVESTYLE == make_msgid(circultype::CSC, action::CHANGEMOVESTYLE));
const _: () = assert!(msgid::CSC_CLEAN_SHOW == make_msgid(circultype::CSC, action::CLEAN_SHOW));
const _: () = assert!(msgid::CSC_SYNC_SINGLE_PROP == make_msgid(circultype::CSC, action::SYNC_SINGLE_PROP));
const _: () = assert!(msgid::CSC_SYNC_PUB == make_msgid(circultype::CSC, action::SYNC_PUB));
const _: () = assert!(msgid::CSC_SYNC_PROP == make_msgid(circultype::CSC, action::SYNC_PROP));
const _: () = assert!(msgid::CSC_DIE == make_msgid(circultype::CSC, action::DIE));
const _: () = assert!(msgid::CSC_MAGIC_RELIVE == make_msgid(circultype::CSC, action::MAGIC_RELIVE));
const _: () = assert!(msgid::CSC_RELIVE == make_msgid(circultype::CSC, action::RELIVE));
const _: () = assert!(msgid::CSC_PLAYERLOGOUT == make_msgid(circultype::CSC, action::PLAYERLOGOUT));
const _: () = assert!(msgid::CSC_WORKSKILL == make_msgid(circultype::CSC, action::WORKSKILL));
const _: () = assert!(msgid::CSC_NEXTMAP == make_msgid(circultype::CSC, action::NEXTMAP));
const _: () = assert!(msgid::CSC_COLD_TIME == make_msgid(circultype::CSC, action::COLD_TIME));
const _: () = assert!(msgid::CSC_LOOK_ACTOR_EQUIP == make_msgid(circultype::CSC, action::LOOK_ACTOR_EQUIP));
const _: () = assert!(msgid::CSC_HIDE == make_msgid(circultype::CSC, action::HIDE));
const _: () = assert!(msgid::CSC_USEMEDICAMENT == make_msgid(circultype::CSC, action::USEMEDICAMENT));
const _: () = assert!(msgid::CSC_NPCTRADE == make_msgid(circultype::CSC, action::NPCTRADE));
const _: () = assert!(msgid::CSC_VIRTUALTRADE == make_msgid(circultype::CSC, action::VIRTUALTRADE));
const _: () = assert!(msgid::CSC_CHANGE_FIGHT_STATUS == make_msgid(circultype::CSC, action::CHANGE_FIGHT_STATUS));
const _: () = assert!(msgid::CSC_MEETMONSTER == make_msgid(circultype::CSC, action::MEETMONSTER));
const _: () = assert!(msgid::CSC_BATTLE == make_msgid(circultype::CSC, action::BATTLE));
const _: () = assert!(msgid::CSC_OPENBOX == make_msgid(circultype::CSC, action::OPENBOX));
const _: () = assert!(msgid::CSC_RESBOX == make_msgid(circultype::CSC, action::RESBOX));
const _: () = assert!(msgid::CSC_ACTORTRADE == make_msgid(circultype::CSC, action::ACTORTRADE));
const _: () = assert!(msgid::CSC_CONTAINER == make_msgid(circultype::CSC, action::CONTAINER));
const _: () = assert!(msgid::CSC_SALE == make_msgid(circultype::CSC, action::SALE));
const _: () = assert!(msgid::CSC_ONSALE == make_msgid(circultype::CSC, action::ONSALE));
const _: () = assert!(msgid::CSC_BTSALE == make_msgid(circultype::CSC, action::BTSALE));
const _: () = assert!(msgid::CSC_SYSTEMSALE == make_msgid(circultype::CSC, action::SYSTEMSALE));
const _: () = assert!(msgid::CSC_SHORTCUT == make_msgid(circultype::CSC, action::SHORTCUT));
const _: () = assert!(msgid::CSC_UPGRADE_EL == make_msgid(circultype::CSC, action::UPGRADE_EL));
const _: () = assert!(msgid::CSC_SKILL_ENABLE == make_msgid(circultype::CSC, action::SKILL_ENABLE));
const _: () = assert!(msgid::CSC_WARSHOP == make_msgid(circultype::CSC, action::WARSHOP));
const _: () = assert!(msgid::CSC_BATTLE_SETDATA == make_msgid(circultype::CSC, action::BATTLE_SETDATA));
const _: () = assert!(msgid::CSC_BATTLE_UPDATE == make_msgid(circultype::CSC, action::BATTLE_UPDATE));
const _: () = assert!(msgid::CSC_CHUNNEL == make_msgid(circultype::CSC, action::CHUNNEL));
const _: () = assert!(msgid::CSC_TASK == make_msgid(circultype::CSC, action::TASK));
const _: () = assert!(msgid::CSC_LAND == make_msgid(circultype::CSC, action::LAND));
const _: () = assert!(msgid::CSC_WORLDMAP_SETDATE == make_msgid(circultype::CSC, action::WORLDMAP_SETDATE));
const _: () = assert!(msgid::CSC_WORLDMAP_UPDATE == make_msgid(circultype::CSC, action::WORLDMAP_UPDATE));
const _: () = assert!(msgid::CSC_WORLDMAP_ACTOR == make_msgid(circultype::CSC, action::WORLDMAP_ACTOR));
const _: () = assert!(msgid::CSC_WORLDMAP_MST == make_msgid(circultype::CSC, action::WORLDMAP_MST));
const _: () = assert!(msgid::CSC_THROWGOODS == make_msgid(circultype::CSC, action::THROWGOODS));
const _: () = assert!(msgid::CSC_REBUILD_EQUIP_COMM == make_msgid(circultype::CSC, action::REBUILD_EQUIP_COMM));
const _: () = assert!(msgid::CSC_HERO_LEARN == make_msgid(circultype::CSC, action::HERO_LEARN));
const _: () = assert!(msgid::CSC_ADD_SKILL_EXP == make_msgid(circultype::CSC, action::ADD_SKILL_EXP));
const _: () = assert!(msgid::CSC_ENDURE == make_msgid(circultype::CSC, action::ENDURE));
const _: () = assert!(msgid::CSC_REPAIR_EQUIP == make_msgid(circultype::CSC, action::REPAIR_EQUIP));
const _: () = assert!(msgid::CSC_GIVEMONEY == make_msgid(circultype::CSC, action::GIVEMONEY));
const _: () = assert!(msgid::CSC_LOOK_ACTOR_DATA == make_msgid(circultype::CSC, action::LOOK_ACTOR_DATA));
const _: () = assert!(msgid::CSC_CHANGE_SKILL_USE_STATUS == make_msgid(circultype::CSC, action::CHANGE_SKILL_USE_STATUS));
const _: () = assert!(msgid::CSC_STOREKIT == make_msgid(circultype::CSC, action::STOREKIT));
const _: () = assert!(msgid::CSC_WORLDMAP_BUILD == make_msgid(circultype::CSC, action::WORLDMAP_BUILD));
const _: () = assert!(msgid::CSC_LUA_LABLE == make_msgid(circultype::CSC, action::LUA_LABLE));
const _: () = assert!(msgid::CSC_POINT_CENTER == make_msgid(circultype::CSC, action::POINT_CENTER));
const _: () = assert!(msgid::CSC_FLOWTEXT == make_msgid(circultype::CSC, action::FLOWTEXT));
const _: () = assert!(msgid::CSC_TASK_STATUS == make_msgid(circultype::CSC, action::TASK_STATUS));
const _: () = assert!(msgid::CSC_VIRTUAL_STATUS == make_msgid(circultype::CSC, action::VIRTUAL_STATUS));
const _: () = assert!(msgid::CSC_LOADING == make_msgid(circultype::CSC, action::LOADING));
const _: () = assert!(msgid::CSC_GOODSUSE_LUA == make_msgid(circultype::CSC, action::GOODSUSE_LUA));
const _: () = assert!(msgid::CSC_OBSERVER_LOC == make_msgid(circultype::CSC, action::OBSERVER_LOC));
const _: () = assert!(msgid::CSC_SYNC_LOC == make_msgid(circultype::CSC, action::SYNC_LOC));
const _: () = assert!(msgid::CSC_MONITOR == make_msgid(circultype::CSC, action::MONITOR));
const _: () = assert!(msgid::CSC_COLD_SYNC == make_msgid(circultype::CSC, action::COLD_SYNC));
const _: () = assert!(msgid::CSC_PRISE_SHOW == make_msgid(circultype::CSC, action::PRISE_SHOW));
const _: () = assert!(msgid::CSC_JUMP_ATTACK == make_msgid(circultype::CSC, action::JUMP_ATTACK));
const _: () = assert!(msgid::CSC_MSG_EX == make_msgid(circultype::CSC, action::MSG_EX));
const _: () = assert!(msgid::CSC_CLIENT_TRACE == make_msgid(circultype::CSC, action::CLIENT_TRACE));
const _: () = assert!(msgid::CSC_BAG_VALIDE == make_msgid(circultype::CSC, action::BAG_VALIDE));
const _: () = assert!(msgid::CSC_PET_CHANGE_AIMODE == make_msgid(circultype::CSC, action::PET_CHANGE_AIMODE));
const _: () = assert!(msgid::CSC_PET_NUM == make_msgid(circultype::CSC, action::PET_NUM));
const _: () = assert!(msgid::CSC_SYNC_MULTI_PROP == make_msgid(circultype::CSC, action::SYNC_MULTI_PROP));
const _: () = assert!(msgid::CSC_SET_PRIZE_ACTOR == make_msgid(circultype::CSC, action::SET_PRIZE_ACTOR));
const _: () = assert!(msgid::CSC_SET_NAME_EFFECT == make_msgid(circultype::CSC, action::SET_NAME_EFFECT));
const _: () = assert!(msgid::CSC_SET_HERO == make_msgid(circultype::CSC, action::SET_HERO));
const _: () = assert!(msgid::CSC_BROAD_RAIN == make_msgid(circultype::CSC, action::BROAD_RAIN));
const _: () = assert!(msgid::CSC_ADD_MAGIC_TOMAP == make_msgid(circultype::CSC, action::ADD_MAGIC_TOMAP));
const _: () = assert!(msgid::CSC_HOUSE == make_msgid(circultype::CSC, action::HOUSE));
const _: () = assert!(msgid::CSC_SVR_RESPONSE == make_msgid(circultype::CSC, action::SVR_RESPONSE));
const _: () = assert!(msgid::CSC_WATCH_CREATURE == make_msgid(circultype::CSC, action::WATCH_CREATURE));
const _: () = assert!(msgid::CSC_SyncData == make_msgid(circultype::CSC, action::SyncData));
const _: () = assert!(msgid::CSC_CHANGE_WEATHER == make_msgid(circultype::CSC, action::CHANGE_WEATHER));
const _: () = assert!(msgid::CSC_MAP_CAMP_INFO == make_msgid(circultype::CSC, action::MAP_CAMP_INFO));
const _: () = assert!(msgid::CSC_PET == make_msgid(circultype::CSC, action::PET));
const _: () = assert!(msgid::CSC_HOUSETRADE == make_msgid(circultype::CSC, action::HOUSETRADE));
const _: () = assert!(msgid::CSC_SNEER == make_msgid(circultype::CSC, action::SNEER));
const _: () = assert!(msgid::CSC_AUCTION == make_msgid(circultype::CSC, action::AUCTION));
const _: () = assert!(msgid::CSC_QQPAYTRANSFER == make_msgid(circultype::CSC, action::QQPAYTRANSFER));
const _: () = assert!(msgid::CSC_QQPAYQUERY == make_msgid(circultype::CSC, action::QQPAYQUERY));
const _: () = assert!(msgid::CSC_STARTWAR == make_msgid(circultype::CSC, action::STARTWAR));
const _: () = assert!(msgid::CSC_PET_AUTO_COLLECT == make_msgid(circultype::CSC, action::PET_AUTO_COLLECT));
const _: () = assert!(msgid::CSC_PET_PICKUP_SWITCH == make_msgid(circultype::CSC, action::PET_PICKUP_SWITCH));
const _: () = assert!(msgid::CSC_PET_PICKUP_OVER == make_msgid(circultype::CSC, action::PET_PICKUP_OVER));
const _: () = assert!(msgid::CSC_PK == make_msgid(circultype::CSC, action::PK));
const _: () = assert!(msgid::CSC_LOOK_ACTOR_PET == make_msgid(circultype::CSC, action::LOOK_ACTOR_PET));
const _: () = assert!(msgid::CSC_VEHICAL == make_msgid(circultype::CSC, action::VEHICAL));
const _: () = assert!(msgid::CSC_MASTER == make_msgid(circultype::CSC, action::MASTER));
const _: () = assert!(msgid::CSC_NICKNAME == make_msgid(circultype::CSC, action::NICKNAME));
const _: () = assert!(msgid::CSC_HAIR_CHANGE == make_msgid(circultype::CSC, action::HAIR_CHANGE));
const _: () = assert!(msgid::CSC_TRAN_MSG == make_msgid(circultype::CSC, action::TRAN_MSG));
const _: () = assert!(msgid::CSC_SET_SLEEP_INFO == make_msgid(circultype::CSC, action::SET_SLEEP_INFO));
const _: () = assert!(msgid::CSC_PK_MODE == make_msgid(circultype::CSC, action::PK_MODE));
const _: () = assert!(msgid::CSC_PK_MODECHG == make_msgid(circultype::CSC, action::PK_MODECHG));
const _: () = assert!(msgid::CSC_SKILL_FREE_LEVELUP == make_msgid(circultype::CSC, action::SKILL_FREE_LEVELUP));
const _: () = assert!(msgid::CSC_PK_STATECHG == make_msgid(circultype::CSC, action::PK_STATECHG));
const _: () = assert!(msgid::CSC_LOOK_ACTOR_BATTLEACH == make_msgid(circultype::CSC, action::LOOK_ACTOR_BATTLEACH));
const _: () = assert!(msgid::CSC_UPDATE_ACTOR_BATTLEACH == make_msgid(circultype::CSC, action::UPDATE_ACTOR_BATTLEACH));
const _: () = assert!(msgid::CSC_SET_AUTO_POS == make_msgid(circultype::CSC, action::SET_AUTO_POS));
const _: () = assert!(msgid::CSC_SHOWCAP == make_msgid(circultype::CSC, action::SHOWCAP));
const _: () = assert!(msgid::BCM_PRE_ATTACK == make_msgid(circultype::BCM, action::PRE_ATTACK));
const _: () = assert!(msgid::BCM_ATTACK == make_msgid(circultype::BCM, action::ATTACK));
const _: () = assert!(msgid::BCM_STOP_ATTACK == make_msgid(circultype::BCM, action::STOP_ATTACK));
const _: () = assert!(msgid::BCM_STOP_PRE_ATTACK == make_msgid(circultype::BCM, action::STOP_PRE_ATTACK));
const _: () = assert!(msgid::BCM_SKILL_USESKILL == make_msgid(circultype::BCM, action::SKILL_USESKILL));
const _: () = assert!(msgid::BCM_CREATE == make_msgid(circultype::BCM, action::CREATE));
const _: () = assert!(msgid::BCM_DESTROY == make_msgid(circultype::BCM, action::DESTROY));
const _: () = assert!(msgid::BCM_MOVE == make_msgid(circultype::BCM, action::MOVE));
const _: () = assert!(msgid::BCM_CHANGELOCATION == make_msgid(circultype::BCM, action::CHANGELOCATION));
const _: () = assert!(msgid::BCM_CHANGELOCATION_FOR_SKILL == make_msgid(circultype::BCM, action::CHANGELOCATION_FOR_SKILL));
const _: () = assert!(msgid::BCM_STAND == make_msgid(circultype::BCM, action::STAND));
const _: () = assert!(msgid::BCM_SENDDATA == make_msgid(circultype::BCM, action::SENDDATA));
const _: () = assert!(msgid::BCM_SYNC_PUB == make_msgid(circultype::BCM, action::SYNC_PUB));
const _: () = assert!(msgid::BCM_DIE == make_msgid(circultype::BCM, action::DIE));
const _: () = assert!(msgid::BCM_HIDE == make_msgid(circultype::BCM, action::HIDE));
const _: () = assert!(msgid::BCM_FLOWTEXT == make_msgid(circultype::BCM, action::FLOWTEXT));
const _: () = assert!(msgid::BCM_JUMP_ATTACK == make_msgid(circultype::BCM, action::JUMP_ATTACK));
const _: () = assert!(msgid::BCM_UNHIDE == make_msgid(circultype::BCM, action::UNHIDE));
const _: () = assert!(msgid::BCM_GOODSDROP == make_msgid(circultype::BCM, action::GOODSDROP));
const _: () = assert!(msgid::SS_SKILL_ATTACK == make_msgid(circultype::SS, action::SKILL_ATTACK));
const _: () = assert!(msgid::SS_SKILL_BREAK == make_msgid(circultype::SS, action::SKILL_BREAK));
const _: () = assert!(msgid::SS_SKILL_PRE_START == make_msgid(circultype::SS, action::SKILL_PRE_START));
const _: () = assert!(msgid::SS_SKILL_PRE_ATTACK_START == make_msgid(circultype::SS, action::SKILL_PRE_ATTACK_START));
const _: () = assert!(msgid::SS_SKILL_NOPRE_ATTACK_START == make_msgid(circultype::SS, action::SKILL_NOPRE_ATTACK_START));
const _: () = assert!(msgid::SS_SKILL_USESKILL == make_msgid(circultype::SS, action::SKILL_USESKILL));
const _: () = assert!(msgid::SS_SKILL_BE_USESKILL == make_msgid(circultype::SS, action::SKILL_BE_USESKILL));
const _: () = assert!(msgid::SS_DAMAGE == make_msgid(circultype::SS, action::DAMAGE));
const _: () = assert!(msgid::SS_DAMAGE_REHEARSAL == make_msgid(circultype::SS, action::DAMAGE_REHEARSAL));
const _: () = assert!(msgid::SS_MAKE_DAMAGE_REHEARSAL == make_msgid(circultype::SS, action::MAKE_DAMAGE_REHEARSAL));
const _: () = assert!(msgid::SS_CURE == make_msgid(circultype::SS, action::CURE));
const _: () = assert!(msgid::SS_CURE_REHEARSAL == make_msgid(circultype::SS, action::CURE_REHEARSAL));
const _: () = assert!(msgid::SS_CREATE == make_msgid(circultype::SS, action::CREATE));
const _: () = assert!(msgid::SS_DESTROY == make_msgid(circultype::SS, action::DESTROY));
const _: () = assert!(msgid::SS_MOVE == make_msgid(circultype::SS, action::MOVE));
const _: () = assert!(msgid::SS_REGARDMOVE == make_msgid(circultype::SS, action::REGARDMOVE));
const _: () = assert!(msgid::SS_CHANGELOCATION == make_msgid(circultype::SS, action::CHANGELOCATION));
const _: () = assert!(msgid::SS_CHANGELOCATION_FOR_SKILL == make_msgid(circultype::SS, action::CHANGELOCATION_FOR_SKILL));
const _: () = assert!(msgid::SS_STAND == make_msgid(circultype::SS, action::STAND));
const _: () = assert!(msgid::SS_CHANGEMOVESTYLE == make_msgid(circultype::SS, action::CHANGEMOVESTYLE));
const _: () = assert!(msgid::SS_BORN == make_msgid(circultype::SS, action::BORN));
const _: () = assert!(msgid::SS_SENDDATA == make_msgid(circultype::SS, action::SENDDATA));
const _: () = assert!(msgid::SS_MURDEROUS == make_msgid(circultype::SS, action::MURDEROUS));
const _: () = assert!(msgid::SS_RELEASE == make_msgid(circultype::SS, action::RELEASE));
const _: () = assert!(msgid::SS_DIE == make_msgid(circultype::SS, action::DIE));
const _: () = assert!(msgid::SS_DIESTATE == make_msgid(circultype::SS, action::DIESTATE));
const _: () = assert!(msgid::SS_RELIVE == make_msgid(circultype::SS, action::RELIVE));
const _: () = assert!(msgid::SS_STATUS == make_msgid(circultype::SS, action::STATUS));
const _: () = assert!(msgid::SS_TRANSMAP == make_msgid(circultype::SS, action::TRANSMAP));
const _: () = assert!(msgid::SS_PLAYERLOGIN == make_msgid(circultype::SS, action::PLAYERLOGIN));
const _: () = assert!(msgid::SS_PLAYERLOGOUT == make_msgid(circultype::SS, action::PLAYERLOGOUT));
const _: () = assert!(msgid::SS_NEXTMAP == make_msgid(circultype::SS, action::NEXTMAP));
const _: () = assert!(msgid::SS_SYSTEMMESSAGE == make_msgid(circultype::SS, action::SYSTEMMESSAGE));
const _: () = assert!(msgid::SS_USEMEDICAMENT == make_msgid(circultype::SS, action::USEMEDICAMENT));
const _: () = assert!(msgid::SS_START_OK == make_msgid(circultype::SS, action::START_OK));
const _: () = assert!(msgid::SS_BEGIN_STOP == make_msgid(circultype::SS, action::BEGIN_STOP));
const _: () = assert!(msgid::SS_NPCTRADE == make_msgid(circultype::SS, action::NPCTRADE));
const _: () = assert!(msgid::SS_VIRTUALTRADE == make_msgid(circultype::SS, action::VIRTUALTRADE));
const _: () = assert!(msgid::SS_MEETMONSTER == make_msgid(circultype::SS, action::MEETMONSTER));
const _: () = assert!(msgid::SS_BATTLE == make_msgid(circultype::SS, action::BATTLE));
const _: () = assert!(msgid::SS_OPENBOX == make_msgid(circultype::SS, action::OPENBOX));
const _: () = assert!(msgid::SS_ACTORTRADE == make_msgid(circultype::SS, action::ACTORTRADE));
const _: () = assert!(msgid::SS_BATTLE_MSG == make_msgid(circultype::SS, action::BATTLE_MSG));
const _: () = assert!(msgid::SS_BTSALE == make_msgid(circultype::SS, action::BTSALE));
const _: () = assert!(msgid::SS_SYSTEMSALE == make_msgid(circultype::SS, action::SYSTEMSALE));
const _: () = assert!(msgid::SS_ENMITY == make_msgid(circultype::SS, action::ENMITY));
const _: () = assert!(msgid::SS_BE_ENMITY == make_msgid(circultype::SS, action::BE_ENMITY));
const _: () = assert!(msgid::SS_UPGRADE_EL == make_msgid(circultype::SS, action::UPGRADE_EL));
const _: () = assert!(msgid::SS_WARSHOP == make_msgid(circultype::SS, action::WARSHOP));
const _: () = assert!(msgid::SS_BATTLE_UPDATE == make_msgid(circultype::SS, action::BATTLE_UPDATE));
const _: () = assert!(msgid::SS_STATUS_SPECIAL_COMMOND == make_msgid(circultype::SS, action::STATUS_SPECIAL_COMMOND));
const _: () = assert!(msgid::SS_OPEN_LAND == make_msgid(circultype::SS, action::OPEN_LAND));
const _: () = assert!(msgid::SS_WORLDMAP_UPDATE_DIGUO == make_msgid(circultype::SS, action::WORLDMAP_UPDATE_DIGUO));
const _: () = assert!(msgid::SS_WORLDMAP_UPDATE_LIANBANG == make_msgid(circultype::SS, action::WORLDMAP_UPDATE_LIANBANG));
const _: () = assert!(msgid::SS_WORLDMAP_ACTOR_DIGUO == make_msgid(circultype::SS, action::WORLDMAP_ACTOR_DIGUO));
const _: () = assert!(msgid::SS_WORLDMAP_ACTOR_LIANBANG == make_msgid(circultype::SS, action::WORLDMAP_ACTOR_LIANBANG));
const _: () = assert!(msgid::SS_WORLDMAP_MST_DIGUO == make_msgid(circultype::SS, action::WORLDMAP_MST_DIGUO));
const _: () = assert!(msgid::SS_WORLDMAP_MST_LIANBANG == make_msgid(circultype::SS, action::WORLDMAP_MST_LIANBANG));
const _: () = assert!(msgid::SS_REBUILD_EQUIP == make_msgid(circultype::SS, action::REBUILD_EQUIP));
const _: () = assert!(msgid::SS_HERO_LEARN == make_msgid(circultype::SS, action::HERO_LEARN));
const _: () = assert!(msgid::SS_CHIEF_CHANGE == make_msgid(circultype::SS, action::CHIEF_CHANGE));
const _: () = assert!(msgid::SS_STOREKIT == make_msgid(circultype::SS, action::STOREKIT));
const _: () = assert!(msgid::SS_WORLDMAP_BUILD == make_msgid(circultype::SS, action::WORLDMAP_BUILD));
const _: () = assert!(msgid::SS_TEAM_PRIZE == make_msgid(circultype::SS, action::TEAM_PRIZE));
const _: () = assert!(msgid::SS_WORKSKILL_LEARN == make_msgid(circultype::SS, action::WORKSKILL_LEARN));
const _: () = assert!(msgid::SS_BATTLE_CLEAR_SD == make_msgid(circultype::SS, action::BATTLE_CLEAR_SD));
const _: () = assert!(msgid::SS_OSS_TASK == make_msgid(circultype::SS, action::OSS_TASK));
const _: () = assert!(msgid::SS_GET_USER_DATA == make_msgid(circultype::SS, action::GET_USER_DATA));
const _: () = assert!(msgid::SS_CS_LOGINOUT == make_msgid(circultype::SS, action::CS_LOGINOUT));
const _: () = assert!(msgid::SS_BAGS_CHG == make_msgid(circultype::SS, action::BAGS_CHG));
const _: () = assert!(msgid::SS_EFFECT == make_msgid(circultype::SS, action::EFFECT));
const _: () = assert!(msgid::SS_HOUSE == make_msgid(circultype::SS, action::HOUSE));
const _: () = assert!(msgid::SS_UNHIDE == make_msgid(circultype::SS, action::UNHIDE));
const _: () = assert!(msgid::SS_HOUSETRADE == make_msgid(circultype::SS, action::HOUSETRADE));
const _: () = assert!(msgid::SS_CLEARYESTDATA == make_msgid(circultype::SS, action::CLEARYESTDATA));
const _: () = assert!(msgid::SS_EXPER == make_msgid(circultype::SS, action::EXPER));
const _: () = assert!(msgid::SS_SNEER == make_msgid(circultype::SS, action::SNEER));
const _: () = assert!(msgid::SS_STARTWAR == make_msgid(circultype::SS, action::STARTWAR));
const _: () = assert!(msgid::SS_SKILLEXP_RECAL == make_msgid(circultype::SS, action::SKILLEXP_RECAL));
const _: () = assert!(msgid::SS_FORBIDDEN_MAKETEAM == make_msgid(circultype::SS, action::FORBIDDEN_MAKETEAM));
const _: () = assert!(msgid::SS_CHIEF_HIDE == make_msgid(circultype::SS, action::CHIEF_HIDE));
const _: () = assert!(msgid::SS_SENDEMAIL == make_msgid(circultype::SS, action::SENDEMAIL));
const _: () = assert!(msgid::SS_BENEFIT_TRAN == make_msgid(circultype::SS, action::BENEFIT_TRAN));
const _: () = assert!(msgid::SS_LUA_LOAD_FINISH == make_msgid(circultype::SS, action::LUA_LOAD_FINISH));
const _: () = assert!(msgid::CC_PRE_ATTACK == make_msgid(circultype::CC, action::PRE_ATTACK));
const _: () = assert!(msgid::CC_ATTACK == make_msgid(circultype::CC, action::ATTACK));
const _: () = assert!(msgid::CC_STOP_ATTACK == make_msgid(circultype::CC, action::STOP_ATTACK));
const _: () = assert!(msgid::CC_STOP_PRE_ATTACK == make_msgid(circultype::CC, action::STOP_PRE_ATTACK));
const _: () = assert!(msgid::CC_SKILL_UPGRADE == make_msgid(circultype::CC, action::SKILL_UPGRADE));
const _: () = assert!(msgid::CC_MOVE == make_msgid(circultype::CC, action::MOVE));
const _: () = assert!(msgid::CC_STAND == make_msgid(circultype::CC, action::STAND));
const _: () = assert!(msgid::CC_CHANGEMOVESTYLE == make_msgid(circultype::CC, action::CHANGEMOVESTYLE));
const _: () = assert!(msgid::CC_BORN == make_msgid(circultype::CC, action::BORN));
const _: () = assert!(msgid::CC_SYNC_PROP == make_msgid(circultype::CC, action::SYNC_PROP));
const _: () = assert!(msgid::CC_RELEASE == make_msgid(circultype::CC, action::RELEASE));
const _: () = assert!(msgid::CC_DIE == make_msgid(circultype::CC, action::DIE));
const _: () = assert!(msgid::CC_RELIVE == make_msgid(circultype::CC, action::RELIVE));
const _: () = assert!(msgid::CC_WORKSKILL == make_msgid(circultype::CC, action::WORKSKILL));
const _: () = assert!(msgid::CC_SYSTEMMESSAGE == make_msgid(circultype::CC, action::SYSTEMMESSAGE));
const _: () = assert!(msgid::CC_HERO_BORN == make_msgid(circultype::CC, action::HERO_BORN));
const _: () = assert!(msgid::CC_USE_MATERIAL == make_msgid(circultype::CC, action::USE_MATERIAL));
const _: () = assert!(msgid::CC_MOVE_OVER == make_msgid(circultype::CC, action::MOVE_OVER));
const _: () = assert!(msgid::CC_SNEER == make_msgid(circultype::CC, action::SNEER));
const _: () = assert!(msgid::CC_CONJED_PET_PROP_CHAG == make_msgid(circultype::CC, action::CONJED_PET_PROP_CHAG));
const _: () = assert!(msgid::CC_CONJED_PET_CONJURING_CHAG == make_msgid(circultype::CC, action::CONJED_PET_CONJURING_CHAG));
const _: () = assert!(msgid::CC_HIDE_SCOPE == make_msgid(circultype::CC, action::HIDE_SCOPE));
const _: () = assert!(msgid::CC_GOODS_INFO_REFRESH == make_msgid(circultype::CC, action::GOODS_INFO_REFRESH));
const _: () = assert!(msgid::IC_SKILL_ATTACK == make_msgid(circultype::IC, action::SKILL_ATTACK));
const _: () = assert!(msgid::IC_MOVE == make_msgid(circultype::IC, action::MOVE));
const _: () = assert!(msgid::CSC_S_MOVE == make_msgid(circultype::CSC_S, action::MOVE));
// CSC_STATUS 按 .1 客户端改过，不走 make_msgid
const _: () = assert!(msgid::CSC_STATUS == 0x103D);
// CSC_SYSTEMMESSAGE 按 .1 客户端改过，不走 make_msgid
const _: () = assert!(msgid::CSC_SYSTEMMESSAGE == 0x103E);
