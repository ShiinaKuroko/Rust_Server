-- HX2 持久化表结构（SQLite）
--
-- 列名一律 snake_case；来源是 Common/DBStruct.h 里的结构体字段（VC6 Hungarian 命名）。
-- 映射关系：
--   users   <- SAreaUserAdd_Set            （账号，DBStruct.h:532，370 字节）
--   actors  <- SActorUpdate_Set / SActorLogin_Get（角色，:838 / :761）
--   goods   <- SGoodsGet_GetSet            （单件物品，:953，97 字节）
--
-- 三条设计原则：
--   1. 所有 char[] / BYTE[] 一律存 BLOB。契约的真相是字节，GBK 不在这里做任何转换；
--      名字想给人看时由上层解码，不做“入库即 UTF-8”这种不可逆的猜测。
--   2. 一列对一字段，不把 308 字节的技能区揉成一个 JSON —— 否则以后加字段就得改序列化代码。
--   3. 物品一物一行，位置由 (actor_id, container_id, place) 唯一确定。
--      C 的 SGoodsGet_Get 是“133 字节头 + lGoodsNum 个 97 字节元素”的变长包，
--      那种形态是网络/DB 传输格式，不是存储格式。

CREATE TABLE IF NOT EXISTS users (
    user_id         INTEGER PRIMARY KEY,          -- SAreaUserAdd_Set.lUserID
    user_name       TEXT    NOT NULL UNIQUE,      -- .UserName[33]，账号是 ASCII
    password        TEXT    NOT NULL,             -- .szPermitPwd[41]，sha1 十六进制串
    qq              TEXT    NOT NULL DEFAULT '',  -- .QQ[32]
    sure_code       TEXT    NOT NULL DEFAULT '',  -- .szSureCode[41]
    reg_ip          TEXT    NOT NULL DEFAULT '',  -- .szIP[16]
    reg_time        TEXT    NOT NULL DEFAULT '',  -- .RegTime[20]
    is_safe_flag    INTEGER NOT NULL DEFAULT 0,   -- .IsSafeFlag
    media_id        INTEGER NOT NULL DEFAULT 0,   -- .MediaID
    media_ad_id     INTEGER NOT NULL DEFAULT 0,   -- .MediaAdID
    user_status     INTEGER NOT NULL DEFAULT 0,   -- .UserStatus（位：1 通行证封停 / 2 QQ 封停 / 4 都封）
    user_matrix     INTEGER NOT NULL DEFAULT 0,   -- .lUserMatrix
    is_steal_find   INTEGER NOT NULL DEFAULT 0,   -- .lIsStealFind
    steal_find_time TEXT    NOT NULL DEFAULT '',  -- .StealFindTime[20]
    act_txz_time    TEXT    NOT NULL DEFAULT '',  -- .ActTXZTime[20]
    reserve_buff    BLOB    NOT NULL DEFAULT (x'') -- .ReserveBuff[128]
);

CREATE TABLE IF NOT EXISTS actors (
    actor_id          INTEGER PRIMARY KEY,
    user_id           INTEGER NOT NULL,
    name              BLOB    NOT NULL,              -- szName[18]，GBK 字节
    sex               INTEGER NOT NULL DEFAULT 0,
    camp_id           INTEGER NOT NULL DEFAULT 0,
    face_id           INTEGER NOT NULL DEFAULT 0,
    hair_style        INTEGER NOT NULL DEFAULT 0,
    clan_id           INTEGER NOT NULL DEFAULT 0,
    cur_map_id        INTEGER NOT NULL DEFAULT 0,
    cur_map_loc_x     INTEGER NOT NULL DEFAULT 0,
    cur_map_loc_y     INTEGER NOT NULL DEFAULT 0,
    back_map_id       INTEGER NOT NULL DEFAULT 0,
    back_map_loc_x    INTEGER NOT NULL DEFAULT 0,
    back_map_loc_y    INTEGER NOT NULL DEFAULT 0,
    hold_money        INTEGER NOT NULL DEFAULT 0,
    ware_money        INTEGER NOT NULL DEFAULT 0,
    home_money        INTEGER NOT NULL DEFAULT 0,
    cur_hp            INTEGER NOT NULL DEFAULT 0,
    cur_pw            INTEGER NOT NULL DEFAULT 0,
    cur_je            INTEGER NOT NULL DEFAULT 0,
    exploit_level     INTEGER NOT NULL DEFAULT 0,
    exploit_all       INTEGER NOT NULL DEFAULT 0,
    batt_skill_buffer BLOB    NOT NULL DEFAULT (x''), -- [308]
    live_skill_buffer BLOB    NOT NULL DEFAULT (x''), -- [410]
    status_buffer     BLOB    NOT NULL DEFAULT (x''), -- [148]
    cold_time_buffer  BLOB    NOT NULL DEFAULT (x''), -- [84]
    shortcut_buffer   BLOB    NOT NULL DEFAULT (x''), -- [138]
    bags_buffer       BLOB    NOT NULL DEFAULT (x''), -- [14]
    con_skill_buffer  BLOB    NOT NULL DEFAULT (x''), -- [120]
    check_buffer      BLOB    NOT NULL DEFAULT (x''), -- [8]
    pet_buffer        BLOB    NOT NULL DEFAULT (x''), -- [250]
    bag_goods_buffer  BLOB    NOT NULL DEFAULT (x''), -- [388]
    vehical_buffer    BLOB    NOT NULL DEFAULT (x''), -- [210]
    key_prop_buffer   BLOB    NOT NULL DEFAULT (x''), -- [60]
    config            INTEGER NOT NULL DEFAULT 0,     -- lConfig，位图
    gm_purview        INTEGER NOT NULL DEFAULT 0,     -- lGMPurview，位图
    last_time         INTEGER NOT NULL DEFAULT 0,
    new_mail          INTEGER NOT NULL DEFAULT 0,
    appear_res        BLOB    NOT NULL DEFAULT (x''), -- [88]
    other_buff        BLOB    NOT NULL DEFAULT (x''), -- [16]
    point             INTEGER NOT NULL DEFAULT 0,
    land_num          INTEGER NOT NULL DEFAULT 0,
    level_time        INTEGER NOT NULL DEFAULT 0,
    battle_power      INTEGER NOT NULL DEFAULT 0,
    reserve_buff      BLOB    NOT NULL DEFAULT (x''), -- [128]
    shopping_money    INTEGER NOT NULL DEFAULT 0,
    create_time       INTEGER NOT NULL DEFAULT 0,
    pay_flag          INTEGER NOT NULL DEFAULT 0,
    rank_buff         BLOB    NOT NULL DEFAULT (x'')  -- [60]
);

CREATE INDEX IF NOT EXISTS idx_actors_user ON actors(user_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_actors_name ON actors(name);

CREATE TABLE IF NOT EXISTS goods (
    actor_id        INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    container_id    INTEGER NOT NULL,               -- SGoodsGet_GetSet.lContainerID（见 IThingPart.h 的 EHOLDER_C）
    place           INTEGER NOT NULL,               -- .lPlace，容器内位置
    goods_id        INTEGER NOT NULL,               -- .lGoodsID
    num             INTEGER NOT NULL DEFAULT 0,
    reserve         INTEGER NOT NULL DEFAULT 0,     -- 熟练度 8 + 保留 2 + 卡片槽 2 + 精炼 4
    stored_time     INTEGER NOT NULL DEFAULT 0,     -- .lTime（列名避开 SQL 关键字）
    trade_count     INTEGER NOT NULL DEFAULT 0,
    flag            INTEGER NOT NULL DEFAULT 0,     -- 位：1 绑定 / 2 鉴定 / 4 激活 / 8 可卖 NPC
    cur_endure      INTEGER NOT NULL DEFAULT 0,
    cur_max_endure  INTEGER NOT NULL DEFAULT 0,
    smelt_level     INTEGER NOT NULL DEFAULT 0,     -- 凹槽数量 2 + 升级次数 6
    effect_buf      BLOB    NOT NULL DEFAULT (x''), -- [26] 制造6+升级4+精炼4+宝石6+卡片6
    item_name       BLOB    NOT NULL DEFAULT (x''), -- [16] 唯一 ID
    maker           BLOB    NOT NULL DEFAULT (x''), -- szMaker[18]，GBK 字节
    additional_buf  BLOB    NOT NULL DEFAULT (x''), -- [16]
    PRIMARY KEY (actor_id, container_id, place)
);

CREATE INDEX IF NOT EXISTS idx_goods_container ON goods(actor_id, container_id);

-- 坐骑（灵珠解封后存档）。
--
-- 原厂 2009 版没有坐骑系统，这里是自定义表：一个角色一只坐骑，
-- 字段只放玩家能感知的玩法数值（职业/等级/寿命/饥饿/经验/亲密度/技能）。
-- 外观不存：外观组由「职业 + 角色等级」在 Horse.cse 里现算，见 hx2_config::ride_group_for_character。
CREATE TABLE IF NOT EXISTS actor_mounts (
    actor_id     INTEGER PRIMARY KEY REFERENCES actors(actor_id) ON DELETE CASCADE,
    occupation   INTEGER NOT NULL DEFAULT 1,   -- 1 逐日 / 2 水云 / 3 灵犀 / 4 遁血
    ride_level   INTEGER NOT NULL DEFAULT 1,   -- 骑灵等级 1..5
    lifespan     INTEGER NOT NULL DEFAULT 50,  -- 寿命
    hunger       INTEGER NOT NULL DEFAULT 0,   -- 饥饿度 0..100，**0 = 饱腹，100 = 饿昏**
    exp          INTEGER NOT NULL DEFAULT 0,
    intimacy     INTEGER NOT NULL DEFAULT 0,
    -- 亲密度已结算到的档位：跨过 1000/2000/4000/8000/16000/32000 各记一档（0..=6）。
    -- 单独存一列是为了「跨档才鉴定一次」，不靠 intimacy 反推 —— 丹顶红降档会
    -- 把 intimacy 改小，反推会把已经鉴定过的档位又算一遍。
    intimacy_tier INTEGER NOT NULL DEFAULT 0,
    skills       BLOB    NOT NULL DEFAULT (x''), -- 已领悟技能，GBK 字节串
    unsealed_at  INTEGER NOT NULL DEFAULT 0,
    orb_template INTEGER NOT NULL DEFAULT 0,
    -- 亲密度「零头」：本次骑乘之外已经攒下、还不够一个 5 分钟结算格的毫秒数。
    -- 饥饿度按单次骑乘结算、下马作废；亲密度要跨上下马累计，所以余数必须落库。
    riding_ms    INTEGER NOT NULL DEFAULT 0
);

-- 灵兽识途记录的传送点。
--
-- 普通坐骑 1 个槽（slot 0），学会「强化识途」后 2 个槽（slot 0/1）。
-- 地图名按 GBK 存：面板要原样显示「天圣原」，Rust 侧没有内置 GBK 编码器，
-- 存字节串和 skills 同一套做法。
CREATE TABLE IF NOT EXISTS actor_mount_waypoints (
    actor_id   INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    slot       INTEGER NOT NULL,
    map_id     INTEGER NOT NULL,
    map_name   BLOB    NOT NULL DEFAULT (x''),
    x          INTEGER NOT NULL,
    y          INTEGER NOT NULL,
    PRIMARY KEY (actor_id, slot)
);

-- 角色已学技能（由技能导师学习或 GM 赋予，进图与升级时通过 0x1007 同步给客户端）。
CREATE TABLE IF NOT EXISTS actor_skills (
    actor_id   INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    skill_id   INTEGER NOT NULL,
    level      INTEGER NOT NULL DEFAULT 1,
    use_count  INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (actor_id, skill_id)
);

CREATE INDEX IF NOT EXISTS idx_actor_skills_actor ON actor_skills(actor_id);

-- 角色已通过技能卷轴解锁学习的终极技能（100 级技能 91..=98）。
CREATE TABLE IF NOT EXISTS actor_skill_unlocks (
    actor_id  INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    skill_id  INTEGER NOT NULL,
    PRIMARY KEY (actor_id, skill_id)
);

-- 离线私聊留言箱。
CREATE TABLE IF NOT EXISTS chat_offline_inbox (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    receiver_id INTEGER NOT NULL,
    sender_id   INTEGER NOT NULL,
    sender_name TEXT    NOT NULL,
    chat_type   INTEGER NOT NULL DEFAULT 2,
    message     TEXT    NOT NULL,
    created_at  INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_chat_inbox_receiver ON chat_offline_inbox(receiver_id, id);

-- 角色禁言状态。
CREATE TABLE IF NOT EXISTS actor_chat_mute (
    actor_id   INTEGER PRIMARY KEY REFERENCES actors(actor_id) ON DELETE CASCADE,
    mute_until INTEGER NOT NULL DEFAULT 0,
    reason     TEXT    NOT NULL DEFAULT ''
);

-- 角色聊天黑名单。
CREATE TABLE IF NOT EXISTS actor_chat_blacklist (
    actor_id     INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    blocked_name TEXT    NOT NULL,
    created_at   INTEGER NOT NULL,
    PRIMARY KEY (actor_id, blocked_name)
);

-- 角色神魔修验主表。
CREATE TABLE IF NOT EXISTS actor_shenmo (
    actor_id          INTEGER PRIMARY KEY REFERENCES actors(actor_id) ON DELETE CASCADE,
    side              INTEGER NOT NULL DEFAULT 0,
    train_level       INTEGER NOT NULL DEFAULT 0,
    train_exp         INTEGER NOT NULL DEFAULT 0,
    transform_until   INTEGER NOT NULL DEFAULT 0,
    weekly_quota_secs INTEGER NOT NULL DEFAULT 0,
    weekly_bonus_secs INTEGER NOT NULL DEFAULT 0,
    weekly_reset_key  INTEGER NOT NULL DEFAULT 0
);

-- 角色神魔技能树（按 side 独立保留）。
CREATE TABLE IF NOT EXISTS actor_skill_v2 (
    actor_id INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    side     INTEGER NOT NULL,
    skill_id INTEGER NOT NULL,
    level    INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (actor_id, side, skill_id)
);

-- 角色进行中任务。
CREATE TABLE IF NOT EXISTS actor_tasks (
    actor_id    INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    task_id     INTEGER NOT NULL,
    progress    TEXT    NOT NULL DEFAULT '',
    accepted_at INTEGER NOT NULL,
    PRIMARY KEY (actor_id, task_id)
);
CREATE INDEX IF NOT EXISTS idx_actor_tasks_actor ON actor_tasks(actor_id);

-- 角色任务完成历史。
CREATE TABLE IF NOT EXISTS actor_task_history (
    actor_id          INTEGER NOT NULL REFERENCES actors(actor_id) ON DELETE CASCADE,
    task_id           INTEGER NOT NULL,
    completed_count   INTEGER NOT NULL DEFAULT 0,
    last_completed_at INTEGER NOT NULL DEFAULT 0,
    daily_key         INTEGER NOT NULL DEFAULT 0,
    daily_count       INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (actor_id, task_id)
);
