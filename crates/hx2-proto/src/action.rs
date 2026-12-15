//! 客户端与服务端之间的动作号与根消息号。
//!
//! 来源：version.1 客户端反汇编实测，并与参考源码 `Common/DMsgKey*.h` 对照；
//! 两边不一致时以客户端为准（协议号按 version.1 的号段走）。
//! 只在协议层定义一次，服务端各层都从这里取。

pub use crate::shop::CMD_ROOT_SELECTACTOR;
pub use crate::thing::CMD_ROOT_THING;

// 根消息（Common/DMsgKeyRoot.h / DMsgKeyMain.h）。
pub const CMD_ROOT_LOGIN: u16 = 1;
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

pub const UI_SETTINGS_BODY_LEN: usize = crate::thing::UI_SETTINGS_LEN;  // 0x1064 上报的设置块长度（客户端 `sub_1007C590` 里写死 80）。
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
