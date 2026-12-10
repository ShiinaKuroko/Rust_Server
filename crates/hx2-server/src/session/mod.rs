//! 登录/选角服与场景服的会话处理。
//!
//! 客户端只建一条 TCP 走完「登录 + 选角」两段，靠内部 sink 切换（Controller.dll
//! sub_10017670 只换 vtable，不新建连接）；进游戏时它才另建一条连场景服，
//! 地址来自角色记录里的 +0x13C/+0x1BC 两个字段。
//!
//! 协议号见 Common/DMsgKeyMain.h。

use std::io;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use hx2_config::Config;
use hx2_db::{actor, user, Database};
use hx2_proto::types::POINTS;
use hx2_proto::wire::THING_ACTION_HEAD_LEN;
use hx2_world::{Thing, ThingId, World};
use hx2_proto::contracts_db::{SAreaUserAdd_Set, SGoodsGet_GetSet};
use hx2_proto::selection::{
    encode_actor_list, encode_login_failure, ActorRecord, APPEARANCE_PARTS,
};
use hx2_proto::simple_crypt::{decrypt_single_xor, LOGIN_MAC_XOR_ADD, LOGIN_MAC_XOR_START};
use hx2_proto::thing::{
    HeroPrivateContext, CLIENT_THING_ACTION_OFFSET, THING_ACTION_MAP_LOADED, THING_MAIN_ACTION,
    THING_MAIN_INTERACT,
    THING_MAIN_PRIVATE_CONTEXT, THING_MAIN_PUBLIC_CONTEXT,
};

use std::io::Write;
use std::sync::mpsc::Sender;

use crate::conn::{frame_packet, Connection};
use crate::registry::SessionRegistry;

// 根消息（Common/DMsgKeyRoot.h / DMsgKeyMain.h）。

mod combat;
mod command;
mod debug_override;
mod container;
mod dispatch;
mod ground;
mod interact;
mod item_effect;
mod login;
mod movement;
mod ride;
mod scene;
mod scene_enter;
mod session_state;
mod select;
mod shop;
mod wire_util;
mod world_loop;
mod world_state;
mod world_tick;

#[allow(unused_imports)]
pub use combat::*;
pub use command::ClientCommand;
pub use debug_override::{DebugOverride, DebugOverrides};
pub use container::*;
pub use ground::*;
pub use interact::*;
pub(crate) use item_effect::tick_statuses;
pub(crate) use item_effect::{money_message, NOTICE_TYPE_FLOAT};
pub use login::*;
pub use movement::*;
pub use scene::*;
#[allow(unused_imports)]
pub use scene_enter::*;
pub use session_state::SessionState;
#[allow(unused_imports)]
pub use select::*;
#[allow(unused_imports)]
pub use wire_util::*;
pub(crate) use world_loop::WorldLoop;
pub use world_state::WorldState;
pub use world_tick::*;

// 根消息（Common/DMsgKeyRoot.h / DMsgKeyMain.h）。
pub const CMD_ROOT_LOGIN: u16 = 1;
pub const CMD_ROOT_SELECTACTOR: u16 = 2;
pub const CMD_ROOT_THING: u16 = 5;
pub const CMD_ROOT_ERROR: u16 = 6;
pub const CMD_ROOT_INITIALIZE: u16 = 0x16;

/// 客户端请求下线（C→S）：`[6 字节动作头][u32 flag]`，包长 10。flag = 1 小退、2 离开游戏。
///
/// 实测 2026-11-20 点「返回人物选择」/「离开游戏」各发一次 0x102A；参考源码叫
/// `MAINACTION_MSGID_PLAYERLOGOUT`（46），version.1 用 0x10xx 号段，两者不能互换。
pub const ACTION_PLAYER_LOGOUT: u16 = 0x102A;

/// 客户端 PK 按钮（C→S）：`[6 头][u16 子类型][u8 模式]`，包长 9。子类型 5 切模式、3/4 查信息（不回）。
///
/// 依据 `PKClient.dll!0x1000C7E0`（`sub_1000CB90(4159)` 写头 + `v9[0]=5` + 模式）。
/// **模式是纯客户端本地状态**（`CPlayerPKManager+21`，0..=5 循环）：全模块没有任何下行设模式路径，
pub const ACTION_PK_MODE: u16 = 0x103F;  // 重登一律回 0，服务端只能记录不能恢复。

/// 客户端上报角色级 UI 设置（C→S）：`[6 头][80 字节设置]`，包长 86。
///
/// 依据 `WndMgr.dll`：上行 `sub_1007C590`（`sub_1002BE20(4196)` 写头 + `sub_1002C0B0(v50, 80)`），
/// 调用者是退出确认框（点了「是」先上报再发 4138 下线）；下行 `sub_10050F90` 末尾
/// `sub_1007BBC0(v6 + 245, 80)`，245 = 0xF5 就是 `hx2_proto::thing::UI_SETTINGS_OFFSET`。
/// 80 字节布局见 `HeroPrivateContext::ui_settings`。
pub const ACTION_UI_SETTINGS: u16 = 0x1064;

pub const UI_SETTINGS_BODY_LEN: usize = hx2_proto::thing::UI_SETTINGS_LEN;  // 0x1064 上报的设置块长度（客户端 `sub_1007C590` 里写死 80）。
/// 退出倒计时三个下行动作码（0x102A 的 body 第一个 u32）。
///
/// 0x102A 是**双向**动作：上行 8 字节 body 里服务端读 flag（1 小退 / 2 离开游戏），
/// 下行同一个动作号回 8 字节 `[u32 动作][u32 毫秒]`。客户端处理器是
/// `WndMgr!sub_10074D80`（离开游戏）/ `sub_10070230`（切图 sink 共用同一个窗）：
/// ```c
/// v4 = (*(*a2+16))(a2, &n8);  if (n8 != 8) return;   // 只认 8 字节
/// case 1: 桌面发 (245, 3, v4[1]/1000, 0);   // 窗口 245 = CLogoutCountDownWnd「您将在 %d 秒后退出游戏」
/// case 2: 桌面发 (245, 4, 0, 0);            // 「正在保存人物数据」
/// case 3: sub_100752F0(); PostMessageA(hwnd, 0x12, 0, 0); PostQuitMessage(0);   // 客户端自己退出进程
/// ```
/// 也就是说**发完 3 客户端会自己关窗退出**，服务端不需要主动断开；
/// 原来收到上行就 close_socket 的做法，会让倒计时窗一条消息都收不到。
pub const LOGOUT_COUNTDOWN_ACTION: u32 = 1;
/// 见 [`LOGOUT_COUNTDOWN_ACTION`]：窗口 245 显示「正在保存人物数据」。
pub const LOGOUT_SAVING_ACTION: u32 = 2;
/// 见 [`LOGOUT_COUNTDOWN_ACTION`]：客户端收到这条会自己 `PostQuitMessage(0)` 退出。
pub const LOGOUT_QUIT_ACTION: u32 = 3;
/// 倒计时秒数。原厂值未知，取 5 秒（客户端本地无条件路径是 6 秒后 `PostMessage(WM_CLOSE)`，
/// 见 `SrcClient/WndMgr_new/SettingWnd.cpp:126-137`；那条路径不画倒计时，只作量级参考）。
pub const LOGOUT_COUNTDOWN_SECONDS: u32 = 5;

/// 客户端右键使用背包物品（C→S）：`[6 头][20 字节 body]`，包长 26。
///
/// 依据 `MedicineClient!0x10002EF0`（虚函数，右键处理器）：`sub_100035D0(4162)` 写头 +
/// `sub_10003930(v22, 20)`，`v22[0..=4] = {a2..a6}`。实测 body（右键背包第 0 格）：
/// `+0` uid_high / `+4` uid_low（物品自己的 uid，见 `GoodsUidAllocator`）/ `+8` u32 = 16 / `+12` u32 = 0（语义未定）/
/// `+16` u32 = `(y << 16) | x` 角色所在格。
pub const ACTION_USE_ITEM: u16 = 0x1042;

/// 客户端右键点场景目标（C→S）：`[6 头][16 字节 body]`，包长 22。
///
/// 依据 `WndMgr!0x1005E8D0`，只有 `a3 == 1` 才发：`sub_1002BE20(v8, 4164)` 写头 + `sub_1002C0B0(v9, 16)`。
/// body：`+0` 8 字节目标 uid / `+8` u16 x / `+10` u16 y / `+12` u32（语义未定）。
pub const ACTION_RIGHT_CLICK_SCENE: u16 = 0x1044;

/// 客户端点地上的掉落盒（C→S）：[6 头][8 字节盒子 uid][u32 子类型]。
///
/// 依据 CBox 的 vtable（ThingClient，0x10034BB4）：
///   slot24 = sub_1000B750：sub_1000CB90(0x103B) 写 6 字节头 + 8 字节 uid + u32 常量 1
///   slot25 = sub_1000B890：同头 + u32 常量 3
/// 两个都是「点盒子」的两条路径（左键/右键），子类型 1 和 3 语义待实测。
/// 客户端收下行的槽是 slot26 = sub_1000B9C0，switch 只认子类型 1/2/3/4，
/// 分别调 sub_1000BDB0 / sub_1000BE70 / sub_1000C0F0 / sub_1000C340
/// —— 这一组就是「把盒子里有什么塞进 4×6 的物品列表窗口 135」。
pub const ACTION_OPEN_BOX: u16 = 0x103B;

/// 根消息：同步生物属性。`Common/DMsgKeyRoot.h:76` `CMD_ROOT_SYNC_PROP 0x000F`。
/// 整包 = `u16 root` + `SC_SyncProp { char chType; int nCtrID; BYTE byNum; BYTE byPropID; int nValue; }`
pub const CMD_ROOT_SYNC_PROP: u16 = 0x0F;  // = 2 + 11 = 13 字节（`Common/DMsgFormat.h:975`，`#pragma pack(1)`）。

// ROOTLOGIN_CS/SC_MAIN。
pub const LOGIN_CS_USERLOGIN: u16 = 1;
pub const LOGIN_SC_TURNSELECT: u16 = 2;
pub const LOGIN_SC_ENTERCODE: u16 = 5;

// ROOTSELECTACTOR_CS/SC_MAIN。
pub const SELECTACTOR_CS_SELECT: u16 = 1;
pub const SELECTACTOR_SC_SELECT: u16 = 1;
pub const SELECTACTOR_CS_TURNRUN: u16 = 2;

/// `ROOTTHING_SC_MAIN_CHANGEMAP`（Common/DMsgKeyMain.h）。
/// 挂载点在 `SrcClient/InteractClient/InteractClient.cpp:411`：
/// `AddReceiver(&m_ChangeMapDataReceiver, CMD_ROOT_THING, ROOTTHING_SC_MAIN_CHANGEMAP)`。
/// 客户端侧的实现是 `CChangeMapDataReceiver::OnReceived`（core_rebuilt.exe 0x4543D0）。
pub const THING_SC_MAIN_CHANGEMAP: u16 = 4;
pub const SELECTACTOR_CS_CREATEACTOR: u16 = 3;
pub const SELECTACTOR_CS_DELETEACTOR: u16 = 4;
pub const SELECTACTOR_SC_ENTERCODE: u16 = 5;
pub const SELECTACTOR_CS_MAC: u16 = 6;
pub const SELECTACTOR_SC_JUMP_START: u16 = 7;
pub const SELECTACTOR_SC_CHECK_ACTOR: u16 = 8;

// 登录包整体异或的参数（SrcLogin/LoginServer/LoginStatus.cpp 的 UnEncryptSingle_Xor 调用）。
pub const LOGIN_PACKET_XOR_START: u8 = 0x25;
pub const LOGIN_PACKET_XOR_ADD: u8 = 0x21;

// USERLOGIN 真实布局（2026-11-17 23:1x 抓到的 1007 字节包实测）：
//   [0,516)  全 0 保留区
//   [516,549) szUserName[33]，实测 "284537831" + NUL
//   [618,682) 64 字节 ASCII hex（疑似 MAC/机器码）
//   [684,687) 3 字节、[690,692) 1 个 u16、[694,716) 22 字节序列号
//   [847,868) CPU 厂商串（"AuthenticAMD" 片段）
// 包体 1007 字节，是 version.1 客户端自己的 CLoginLinkSink 登录上下文，
// 和参考源码里 518 字节的 SSUserLoginContext 不是同一个结构。
const USER_LOGIN_NAME_OFFSET: usize = 516;
const USER_LOGIN_NAME_LEN: usize = 33;

/// 登录服与选角段每次下发角色列表时贴在记录后面的公告。客户端算
/// `n0xC = 450 * 角色数 + 12`，剩下的字节当公告读，所以留空也安全。
const TURN_SELECT_NOTICE: &[u8] = b"";

/// 两个监听共用的状态。
///
/// SQLite 的 `Connection` 不是 Sync，所有访问都过这把锁；
/// 发网络包一律在锁外做，避免一个慢客户端把整服卡住。
/// 世界状态不在 AppState 里：它由世界循环线程独占持有（见 `session::WorldLoop`），
/// 任何业务代码都不加锁访问它。这里只留外部资源与只读配置。
pub struct AppState {
    pub database: Mutex<Database>,
    pub config: Config,  // 地图尺寸和怪物模板，启动时加载一次。
    pub scene_host: String,  // 下发给客户端的场景服地址，直接写进角色记录的 +0x13C / +0x1BC。
    pub scene_port: u16,
    pub registry: SessionRegistry,  // 在线会话的发包通道，广播时按 ThingId 查。
    /// 升级曲线（`actorexp.cse`），启动时建一次。
    ///
    /// 杀怪结算要按累计经验反复推等级，每次重建表格太浪费；
    /// 而这张表运行期不会变，放只读字段最省事。
    pub levels: hx2_actor::LevelTable,
    /// 世界循环的请求通道。GM 调试 API 靠它让世界循环重发主角上下文。
    ///
    /// 包一层 `Mutex` 是因为 `mpsc::Sender` 是 `Send` 但不是 `Sync`，
    /// 而 `AppState` 要跨线程共享（`Arc<AppState>`）。真正发命令的地方只有 GM 命令。
    pub commands: Mutex<Sender<ClientCommand>>,
    /// GM 调试用的下发值覆盖（内存，重启失效）。只有调试命令会写它。
    pub debug_overrides: Mutex<DebugOverrides>,
    /// 地上还没被捡走的掉落箱：实体 id → 里面装的东西。
    ///
    /// 放内存是因为掉落物只活一次进程（重启后地上清空，与参考源码 `SBoxC`
    /// 的生存时间同语义）。键就是发给客户端的那个 ThingId。
    pub drop_chests: Mutex<std::collections::HashMap<i64, DropChest>>,
    /// 开箱响应节流：客户端把 0x103B 连发（鼠标停在盒子上每帧一条），
    /// 逐条回「开窗」会让 CTreasureWnd 反复重建，表现是窗口一直在闪。
    /// 键 = (角色 id, 盒子 id)，值 = 上次响应时刻。
    pub box_open_at: Mutex<std::collections::HashMap<(i32, i64), std::time::Instant>>,
}

impl AppState {
    pub fn new(
        database: Database,
        config: Config,
        scene_host: String,
        scene_port: u16,
        commands: Sender<ClientCommand>,
    ) -> Self {
        // 移动模式要跨重启保存：玩家切到「走」以后重开客户端还得是「走」。
        // 单开一张小表，不动 actors 的 49 列契约（那是与 SActorUpdate_Set 对齐的）。
        let _ = database.connection().execute_batch(
            "CREATE TABLE IF NOT EXISTS actor_move_mode (
                 actor_id INTEGER PRIMARY KEY,
                 mode     INTEGER NOT NULL DEFAULT 0
             );",
        );
        // PK 模式**不建表、不落库**。客户端 CPlayerPKManager 的构造函数
        // （PKClient!sub_1000C350）把模式字段清零，而且全模块没有任何
        // 「收到服务端模式并设置」的路径（唯一的 4159 处理器 sub_1000B4E0
        // 只处理 0/1/2/6/7/8/10 这几个「看别人」的子类型）。
        // 所以存了也送不回去，进游戏必然回到练级模式 —— 用户 2026-11-22 拍板接受重置。
        // 角色级 UI 设置（九个显示开关 + 快捷栏，共 80 字节）。
        // 客户端只在退出时上报一次，进图时靠私有上下文 +0xF5 那段恢复，
        // 所以必须原样保存这 80 字节 —— 服务端不解析内容，只当黑盒搬运。
        let _ = database.connection().execute_batch(
            "CREATE TABLE IF NOT EXISTS actor_ui_settings (
                 actor_id INTEGER PRIMARY KEY,
                 payload  BLOB NOT NULL
             );",
        );
        // 仓库等级（1..=5）。客户端窗口 168 里是 5 个容器控件，第 N 页显示第 N 个容器
        // （TradeClient!sub_1000A750 的循环），所以「页数」就等于「仓库等级」，
        // 开窗时当 param[48] 发下去。升级按钮走 0x1047 的 cmd 3。
        let _ = database.connection().execute_batch(
            "CREATE TABLE IF NOT EXISTS actor_depot_settings (
                 actor_id    INTEGER PRIMARY KEY,
                 depot_level INTEGER NOT NULL DEFAULT 1
             );",
        );
        // 升级曲线：读不到表就是空表，那之后所有加经验都不升级（`LevelTable::apply` 空表直接返回）。
        let levels = config
            .scripts
            .table("actorexp.cse")
            .map(hx2_actor::LevelTable::from_table)
            .unwrap_or_default();
        if levels.is_empty() {
            eprintln!("[hx2-server] 升级曲线：actorexp.cse 缺失或为空，打怪不会升级");
        }

        Self {
            database: Mutex::new(database),
            config,
            scene_host,
            scene_port,
            registry: SessionRegistry::new(),
            levels,
            commands: Mutex::new(commands),
            debug_overrides: Mutex::new(DebugOverrides::new()),
            drop_chests: Mutex::new(std::collections::HashMap::new()),
            box_open_at: Mutex::new(std::collections::HashMap::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn real_config() -> Config {  // 单测跑在 crate 目录下，真实脚本目录在 ../../data/Scp。
        let directory = Path::new("../../data/Scp");
        // 缺配置表直接失败，不许静默跳过——跳过等于这条测试假装通过（审查 P2-10）。
        assert!(
            directory.is_dir(),
            r#"单测依赖真实配置表 server/data/Scp（相对 crate 目录的 ../../data/Scp），当前不在。
修复：先跑 python tools/rustgen/gen_contracts.py 之外的表导入脚本，或在完整工作区里跑测试；
如果这是 CI，请把 server/data/Scp 一起打包，别裁掉——裁掉后这 5 条测试会红（这是故意的）。"#
        );
        Config::load(directory).expect("配置表必须能读出来")
    }

    /// 取一个包的前 4 字节，即 `(root, main_action)`，用来断言「到底发了哪条包」。
    fn head(packet: &[u8]) -> (u16, u16) {
        assert!(packet.len() >= 4, "包短于 4 字节，没有动作头");
        (
            u16::from_le_bytes([packet[0], packet[1]]),
            u16::from_le_bytes([packet[2], packet[3]]),
        )
    }

    /// 装备的私有上下文必须是 108 字节，10 个效果槽落在 `0x18 + 2i`。
    ///
    /// 客户端 `CEquipment::OnSetPrivateContext`（`ThingClient!0x10011DA0`）第一句就是
    /// `if ( n108 != 108 ) return 0;` —— 长度不对整件丢掉，词条一条都进不去，
    /// 详情页就只剩客户端自己从 `Equipment.cse` 查得到的名字、档次、防御、耐久。
    #[test]
    fn equipment_context_carries_effect_slots_at_0x18() {
        let config = real_config();
        for goods_id in [11, 40, 190, 1827, 1207, 247, 1856] {
            assert_eq!(
                super::container::goods_context_len(&config, goods_id),
                108,
                "物品 {goods_id} 应该是装备类，数据区 108 字节"
            );
        }
        let (writer, reader) = std::sync::mpsc::channel();
        let effects: Vec<u8> = (0u8..26).collect();
        super::container::send_item_context(
            &config, &writer, 7, 8, 247, 1, 7, 3, 1000, 1000, &effects, true,
        )
        .expect("发装备上下文");
        let packet = reader.try_recv().expect("必须收到包");
        assert_eq!(packet.len(), 16 + 108, "整包 = 16 字节头 + 108 数据区");
        // 带绑定字样的装备必须把 `OSS_FLAG_IDENTIFY` 带出去，否则客户端不显示「已绑定」。
        let flags = u32::from_le_bytes([packet[24], packet[25], packet[26], packet[27]]);
        assert_ne!(flags & 0x2, 0, "flags 的「已绑定」位必须为 1");
        // 画「附加属性（词条）」的闸门是 bit11（`CThingClass` vtable 槽 5 = `(flags & 0x800) != 0`）。
        // 这一位漏发过很久：面板算进了词条，但详情页一条都画不出来。
        assert_ne!(flags & 0x800, 0, "flags 的词条可见位（bit11）必须为 1");
        // 精炼 / 升级等级落在 body 0x0C（包内 16 + 0x0C = 28）。
        assert_eq!(
            u32::from_le_bytes([packet[28], packet[29], packet[30], packet[31]]),
            7,
            "0x0C 必须是升级次数"
        );
        // 名字后缀 `+N` 与「剩余 N 个插槽」用的是另外两格（2026-11-24 联调实证）。
        let upgrade = 16 + hx2_proto::equipment::EQUIPMENT_OFFSET_UPGRADE_LEVEL;
        assert_eq!(
            u32::from_le_bytes([packet[upgrade], packet[upgrade + 1], packet[upgrade + 2], packet[upgrade + 3]]),
            7,
            "0x2C 是升级等级，客户端靠它画 +7 名字后缀"
        );
        // 0x30 = 剩余插槽数，真值来自 `OssEquip::slot_count()`（传进来的 3）。
        // 客户端段 21 在拿到 0 时整段不画，所以「3 孔镶满」天然就是「不显示」。
        let sockets = 16 + hx2_proto::equipment::EQUIPMENT_OFFSET_FREE_SOCKETS;
        assert_eq!(
            u32::from_le_bytes([packet[sockets], packet[sockets + 1], packet[sockets + 2], packet[sockets + 3]]),
            3,
            "0x30 必须是剩余孔位真值，客户端据此画「剩余 N 个插槽」"
        );
        for index in 0..10usize {
            let offset = 16 + 0x18 + index * 2;
            let expected = [effects[index * 2], effects[index * 2 + 1]];
            assert_eq!(&packet[offset..offset + 2], &expected[..], "第 {index} 个效果槽");
        }
    }

    /// 调试装备的 `+7` 打包字节必须被 `OssEquip` 的访问器解回「7 次升级 / 3 个凹槽」。
    ///
    /// 这个字节最终走 `OssEquip::update_count()` 落到物品私有上下文的 body 0x0C
    /// （`EQUIPMENT_OFFSET_SMELT_LEVEL`），客户端靠它给装备名加 `+7`；解错一位就成白装。
    #[test]
    fn debug_equipment_smelt_level_packs_seven_updates() {
        let mut equip = hx2_proto::goods::OssEquip::default();
        equip.smelt_level = super::DEBUG_EQUIP_SMELT_LEVEL;
        assert_eq!(equip.update_count(), 7, "升级次数（+N）");
        assert_eq!(equip.slot_count(), 3, "凹槽数");
    }

    /// 联调号的装备清单必须和真实物品表、装备容器对得上：
    /// 每件都在表里、都是装备、位置落在 16 格以内、该件的 `可装备位置` 确实收这个格子。
    #[test]
    fn debug_equipment_fits_the_real_table_and_container() {
        let config = real_config();
        for career in 1..=4u32 {
            let slots = super::debug_equipment(career);
            assert!(slots.len() >= 11, "职业 {career} 只有 {} 件", slots.len());
            for (place, goods_id) in slots {
                assert!(place < 16, "位置 {place} 超出 16 格装备容器");
                let prop = config
                    .goods
                    .get(goods_id)
                    .unwrap_or_else(|| panic!("物品 {goods_id} 不在物品表里"));
                let equip = prop
                    .equip
                    .as_ref()
                    .unwrap_or_else(|| panic!("物品 {goods_id} 不是装备"));
                assert!(
                    equip.positions.contains(&(place as i8)),
                    "物品 {goods_id} 的可装备位置 {:?} 不含 {place}",
                    equip.positions
                );
                assert!(
                    prop.level <= u16::from(super::DEBUG_ACCOUNT_LEVEL),
                    "物品 {goods_id} 要 {} 级，调试号只有 {}",
                    prop.level,
                    super::DEBUG_ACCOUNT_LEVEL
                );
            }
        }
    }

    fn goods_row(container: u8, place: u8, goods_id: i32) -> SGoodsGet_GetSet {
        let mut row = SGoodsGet_GetSet::default();
        row.lContainerID = container;
        row.lPlace = place;
        row.lGoodsID = goods_id;
        row.lNum = 1;
        row
    }

    /// 选角裸体那件事的回归：外观必须跟着装备栏走，并且按性别选模型。
    #[test]
    fn appearance_follows_equipment_and_sex() {
        let config = real_config();

        // 战士男：皮褂 1900 / 皮裙 1901 / 石刀 1902，部件槽 2 / 4 / 18。
        // 背包里的两堆药和一件备用的 1903 都在容器 2，不该进外观。
        let male = vec![
            goods_row(CONTAINER_EQUIPMENT as u8, 2, 1900),
            goods_row(CONTAINER_EQUIPMENT as u8, 3, 1901),
            goods_row(CONTAINER_EQUIPMENT as u8, 7, 1902),
            goods_row(CONTAINER_INVENTORY as u8, 0, 2000),
            goods_row(CONTAINER_INVENTORY as u8, 12, 1903),
        ];
        let appearance = appearance_from_equipment(&male, &config, 1);
        assert_eq!(appearance[2], 3352, "皮褂男外形");
        assert_eq!(appearance[4], 3386, "皮裙男外形");
        assert_eq!(appearance[18], 5005, "石刀男外形");
        assert_eq!(
            appearance.iter().filter(|model| **model > 0).count(),
            3,
            "只有装备栏的三件会上身"
        );

        // 法师女：麻衫 1903 / 麻裙 1904 / 禾杖 1905，同一批槽位换个模型。
        let female = vec![
            goods_row(CONTAINER_EQUIPMENT as u8, 2, 1903),
            goods_row(CONTAINER_EQUIPMENT as u8, 3, 1904),
            goods_row(CONTAINER_EQUIPMENT as u8, 7, 1905),
        ];
        let appearance = appearance_from_equipment(&female, &config, 2);
        assert_eq!(appearance[2], 3621, "麻衫女外形");
        assert_eq!(appearance[4], 3655, "麻裙女外形");
        assert_eq!(appearance[18], 5045, "禾杖女外形");
    }

    /// 行走按钮三态轮换：走 → 跑 → 坐 → 走。
    ///
    /// 依据 ThingClient.dll `sub_10051430` / WndMgr.dll `sub_10050330` 的实证：
    /// 属性 39 的 0/1/2 分别对应 Act_Walk / Act_Run / Act_Sit 三张图和三种 tooltip。
    /// 这条测试就是「按钮点三下必须回到原点」的最小检查。
    #[test]
    fn walk_style_cycles_through_three_states() {
        let mut style = WALK_STYLE_WALK;
        style = next_walk_style(style);
        assert_eq!(style, WALK_STYLE_RUN);
        style = next_walk_style(style);
        assert_eq!(style, WALK_STYLE_SIT);
        style = next_walk_style(style);
        assert_eq!(style, WALK_STYLE_WALK, "第三下必须绕回走，不能卡在坐");
        // 库里可能留着越界值，不能 panic 也不能原地不动。
        assert_eq!(next_walk_style(9), WALK_STYLE_WALK);
    }

    /// 移速等级：走 3 / 跑 6 / 坐 0。
    ///
    /// 动作码不再单独映射 —— 0x102C 的 4 字节直接用属性 39 的同一套编号
    /// （0 走 / 1 跑 / 2 坐），这条测试只守住档位表。
    #[test]
    fn walk_style_speed_levels() {
        assert_eq!(walk_style_speed_level(WALK_STYLE_WALK), 3);
        assert_eq!(walk_style_speed_level(WALK_STYLE_RUN), 4);
        assert_eq!(walk_style_speed_level(WALK_STYLE_SIT), 0);
    }

    /// 进图整链：建图 → 刷怪 → 进九宫格 → 下发主角上下文与两个容器。
    ///
    /// 世界状态现在由调用方独占借用，不存在「持锁再锁」的自锁路径；
    /// 这条测试守的是「进图能跑通并且真的发包」。
    #[test]
    fn enter_world_builds_map_and_sends_context() {
        let (_state, receiver, _world_state, _thing) = session_for_test();
        let packets: Vec<Vec<u8>> = receiver.try_iter().collect();
        assert!(!packets.is_empty(), "进图必须下发主角上下文，一个包都没发");
        // 只数包数是假绿：必须真的看到 (5,1) 和两个容器（审查 P2-10）。
        assert!(
            packets
                .iter()
                .any(|packet| head(packet) == (CMD_ROOT_THING, THING_MAIN_PRIVATE_CONTEXT)),
            "进图必须下发 (5,1) 主角私有上下文，实际收到 {} 个包：{:?}",
            packets.len(),
            packets.iter().map(|packet| head(packet)).collect::<Vec<_>>()
        );
        assert!(
            packets
                .iter()
                .filter(|packet| head(packet) == (CMD_ROOT_THING, THING_SC_CONTAINER))
                .count()
                >= 2,
            "装备栏和背包是两个独立容器，必须各发一次 (5,7)"
        );
    }

    /// 没穿装备时 32 个槽必须全 0，客户端会拿默认部件拼，不能留垃圾值。
    #[test]
    fn naked_actor_leaves_every_appearance_slot_zero() {
        let config = real_config();
        let appearance = appearance_from_equipment(&[], &config, 1);
        assert_eq!(appearance, [0u32; APPEARANCE_PARTS]);
    }

    /// 起一个真实会话：内存库 + 真实配置表 + 存活的接收端 + 已进图。
    ///
    /// 返回的 `WorldState` 就是世界循环手里那一份，测试直接借用它调业务函数，
    /// 和线上调用方式一致（没有锁、没有子线程）。
    #[allow(clippy::type_complexity)]
    fn session_for_test() -> (
        Arc<AppState>,
        std::sync::mpsc::Receiver<Vec<u8>>,
        WorldState,
        ThingId,
    ) {
        let config = real_config();
        let database = Database::open_in_memory().expect("内存库");
        {
            let mut record = actor::new_actor(1, 5001, "测试角色", 1, 8, 175, 337);
            record.lCampID = 1;
            actor::save(&database, &record).expect("存角色");
        }
        // 命令通道的接收端必须活到测试结束：断开后 `commands.send()` 会返回 Err，
        // 将来若有测试覆盖 GM 的 `RefreshHero` 就会无故失败。
        let (command_sender, _command_receiver) =
            std::sync::mpsc::channel::<ClientCommand>();
        let state = Arc::new(AppState::new(
            database,
            config,
            "127.0.0.1".into(),
            6101,
            command_sender,
        ));
        // 接收端必须活着：通道断开时 send_via 返回 BrokenPipe，进图会半途失败。
        let (writer, receiver) = std::sync::mpsc::channel::<Vec<u8>>();
        let mut world_state = WorldState::new();
        let mut published = std::collections::HashSet::new();
        let thing = enter_world(
            &state,
            &mut world_state,
            "[test]",
            5001,
            &writer,
            &mut published,
        )
        .expect("进图不该报错")
        .expect("进图必须返回实体句柄");
        (state, receiver, world_state, thing)
    }

    /// 下线路径：从九宫格摘掉 + 清运行时状态 + 发 0x1002 销毁包。
    #[test]
    fn leave_world_removes_entity_and_runtime() {
        let (state, _receiver, mut world_state, thing) = session_for_test();
        leave_world(&state, &mut world_state, "[test]", Some(thing));
        assert!(
            world_state.world.all_things().all(|other| other.id != thing),
            "下线后九宫格里不能留幽灵实体"
        );
        assert!(
            !world_state.actors.contains_key(&thing.0),
            "下线必须清掉运行时状态，否则重登会读到上次的血量和冷却"
        );
    }

    /// 切行走模式会重发整包主角现场，而且真的投进了写队列。
    ///
    /// 发的是 `(5,2)` 而不是 `(5,1)`：两者 body 完全一样（345 字节），
    /// 只差 m_wKeyMain，客户端走同一个处理器（见 `send_hero_context` 的 main 选择）。
    /// 只断言 `move_modes` 变了是假绿：即使一个包都没发（客户端按钮不变），
    /// 测试照样通过（审查 P2-10）。
    #[test]
    fn move_mode_sends_public_context() {
        let (state, receiver, mut world_state, thing) = session_for_test();
        // 先丢掉进图那批包，后面收到的才是切模式引起的。
        receiver.try_iter().for_each(drop);
        let Some(writer) = state.registry.sender_of(thing.0) else {
            panic!("进图后必须能借到写通道");
        };
        handle_move_mode(
            &state,
            &mut world_state,
            "[test]",
            Some(thing),
            Some(thing.0 as u32),
            &writer,
        )
        .expect("切移动模式不该报错");
        assert_eq!(
            world_state.move_modes.get(&thing.0).copied(),
            Some(WALK_STYLE_RUN),
            "走 → 跑"
        );
        let packets: Vec<Vec<u8>> = receiver.try_iter().collect();
        let context = packets
            .iter()
            .find(|packet| {
        head(packet) == (CMD_ROOT_THING, hx2_proto::thing::THING_MAIN_PUBLIC_CONTEXT)
    });
        let Some(context) = context else {
            panic!("切行走模式必须重发 (5,2) 主角现场，实际收到：{:?}",
                packets.iter().map(|packet| head(packet)).collect::<Vec<_>>());
        };
        assert!(context.len() > 300, "重发的必须是整包（body 329 字节），实际 {} 字节", context.len());
    }

    /// 切行走模式会重发整包私有上下文，**不能**顺手重建 `ActorRuntime`：
    /// 改前每次调用都 insert 满血满蓝，战斗中按一下走/跑/坐就回满、冷却清空，
    /// 还会把满值写进存档（2026-11-22 审查 P0-1）。
    #[test]
    fn move_mode_does_not_reset_actor_runtime() {
        let (state, _receiver, mut world_state, thing) = session_for_test();
        // 造一个「已经被打残、而且刚放过技能」的状态。
        {
            let runtime = world_state
                .actors
                .get_mut(&thing.0)
                .expect("进图后必须有运行时状态");
            runtime.hp = 1;
            runtime.mp = 2;
        }
        let Some(writer) = state.registry.sender_of(thing.0) else {
            panic!("进图后必须能借到写通道");
        };
        handle_move_mode(
            &state,
            &mut world_state,
            "[test]",
            Some(thing),
            Some(thing.0 as u32),
            &writer,
        )
        .expect("切移动模式不该报错");

        let runtime = world_state.actors.get(&thing.0).expect("运行时状态必须还在");
        assert_eq!((runtime.hp, runtime.mp), (1, 2), "切行走模式不能重置血量和法力");
    }

    /// 定时器整链：存盘节拍推进 → 在线坐标落库 → 耐久结算 → 怪物节拍推进。
    ///
    /// 用「库里坐标跟着世界里的新坐标变」当判据，比数包数可靠：出生点附近不一定有怪，
    /// 数包会假红；而这条路径必须把玩家的实时位置写回存档。
    #[test]
    fn tick_saves_online_position_and_advances_clocks() {
        let (state, _receiver, mut world_state, thing) = session_for_test();
        world_state
            .world
            .move_along(thing, &[POINTS::new(176, 338)])
            .expect("先挪一格");
        let before_save = world_state.last_save_ms;
        let before_monster = world_state.last_monster_tick_ms;
        tick(&state, &mut world_state, 10_000_000);
        assert!(
            world_state.last_save_ms > before_save,
            "10 秒后存盘节拍必须推进"
        );
        assert!(
            world_state.last_monster_tick_ms > before_monster,
            "10 秒后怪物节拍必须推进"
        );
        let database = state.database.lock().expect("库不能毒化");
        let record = actor::load(&database, 5001)
            .expect("读角色")
            .expect("角色必须存在");
        assert_eq!(
            (record.lCurMapLocX, record.lCurMapLocY),
            (176, 338),
            "tick 必须把在线坐标写回库"
        );
    }
}

