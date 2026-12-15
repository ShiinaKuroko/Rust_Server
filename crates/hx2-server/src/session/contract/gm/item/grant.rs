use super::*;

impl DebugHandler {
    /// GM：把身上某格里的东西再复制一份塞进背包。
    ///
    /// 用法：`dup <角色> <容器> <格位> [数量]`，容器 1=装备栏、2=背包。
    /// 为什么需要它：`add` 得先知道物品模板 ID，而背包里那件东西的 ID 玩家看不见；
    /// 有了 `dup` 就能在交互窗口里对着列表点一下再要一份。
    pub(crate) fn dup(&self, request: &Request) -> Reply {
        let (Some(actor_text), Some(container_text), Some(place_text)) =
            (request.arg(0), request.arg(1), request.arg(2))
        else {
            return Reply::error("bad_args", "用法：dup <角色> <容器1|2> <格位> [数量]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let Ok(container) = container_text.parse::<i32>() else {
            return Reply::error("bad_args", format!("容器不是数字：{container_text}"));
        };
        let Ok(source_place) = place_text.parse::<i32>() else {
            return Reply::error("bad_args", format!("格位不是数字：{place_text}"));
        };
        let (goods_id, source_count) = {
            let database = match self.lock_database() {
                Ok(database) => database,
                Err(message) => return Reply::error("db", message),
            };
            let rows = match goods_dao::load_all(&database, actor_id) {
                Ok(rows) => rows,
                Err(error) => return Reply::error("db", error.to_string()),
            };
            match rows.iter().find(|row| {
                let (container_id, place) = (row.lContainerID, row.lPlace);
                i32::from(container_id) == container && i32::from(place) == source_place
            }) {
                Some(row) => (row.lGoodsID, i32::from(row.lNum)),
                None => {
                    return Reply::error(
                        "no_goods",
                        format!("容器 {container} 格位 {source_place} 里没有东西"),
                    )
                }
            }
        };
        let count = request
            .arg(3)
            .and_then(|text| text.parse::<i32>().ok())
            .unwrap_or_else(|| source_count.max(1))
            .max(1);
        let add_request = Request {
            verb: "add".to_string(),
            args: vec![
                actor_text.to_string(),
                goods_id.to_string(),
                count.to_string(),
                CONTAINER_INVENTORY.to_string(),
            ],
        };
        match self.add(&add_request) {
            Reply::Ok(lines) => Reply::Ok(
                std::iter::once(format!(
                    "复制 物品{goods_id}x{count}（来自容器 {container} 格位 {source_place}）"
                ))
                .chain(lines)
                .collect(),
            ),
            other => other,
        }
    }

    pub(crate) fn bag(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：bag <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let rows = match goods_dao::load_all(&database, actor_id) {
            Ok(rows) => rows,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let mut lines = Vec::new();
        for row in rows {
            // SGoodsGet_GetSet 是 #[repr(packed)]，直接引用字段会触发 E0793，
            // 先整体拷到局部变量再格式化。
            let (container_id, place, goods_id, num, cur_endure, max_endure) = (
                row.lContainerID,
                row.lPlace,
                row.lGoodsID,
                row.lNum,
                row.lCurEndure,
                row.lCurMaxEndure,
            );
            lines.push(format!(
                "容器{container_id}\t格位{place}\t物品{goods_id}\t数量{num}\t耐久{cur_endure}/{max_endure}"
            ));
        }
        if lines.is_empty() {
            lines.push(format!("actor {actor_id} 身上没有物品"));
        }
        Reply::Ok(lines)
    }

    /// GM：在该角色脚下凭空生成一只掉落盒（不经过背包、不靠客户端右键丢）。
    ///
    /// 用法：`drop <角色> <模板ID> [数量]`。盒子里只装这一件，点开就是 4×6 拾取窗。
    /// 联调用途：验掉落/拾取链路时不用每次先 `add` 一件再右键丢到地上。
    pub(crate) fn drop_goods(&self, request: &Request) -> Reply {
        let usage = "用法：drop <角色> <模板ID> [数量]";
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", usage);
        };
        let Some(goods_text) = request.arg(1) else {
            return Reply::error("bad_args", usage);
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let goods_id: i32 = match goods_text.parse() {
            Ok(goods_id) => goods_id,
            Err(_) => return Reply::error("bad_args", format!("物品 ID 不是数字：{goods_text}")),
        };
        if self.state.config.goods.get(goods_id).is_none() {
            return Reply::error("bad_goods", format!("模板 {goods_id} 不在物品表里"));
        }
        let number: i32 = request
            .arg(2)
            .and_then(|text| text.parse().ok())
            .unwrap_or(1)
            .max(1);
        match self.state.commands.lock() {
            Ok(commands) => {
                if commands
                    .send(ClientCommand::GmDropGoods {
                        actor_id,
                        goods_id,
                        number,
                    })
                    .is_err()
                {
                    return Reply::error("no_actor", "世界循环已退出，没法生成掉落物");
                }
            }
            Err(_) => return Reply::error("db", "命令通道锁被毒化"),
        }
        Reply::ok_line(format!(
            "已投递掉落物生成：角色 {actor_id} 脚下 物品{goods_id}x{number}"
        ))
    }

    /// potion <角色> [每瓶数量]：一次把 25 瓶 BUFF 药塞进背包。
    ///
    /// 状态组 804~808 五条线各 5 档：物攻（龙象丸）、法攻（归元露）、物防（护龙丸）、
    /// 法防（御魔露）、生命上限（紫府丹）。物品模板与作用链全在 Medicament.cse /
    /// medicament_react.res 里，服务端不需要新表；效果链见 domain/item/effect.rs 文件头。
    pub(crate) fn potion(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("bad_args", "用法：potion <角色> [每瓶数量，默认 5]");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let count: i32 = request
            .arg(1)
            .and_then(|text| text.parse().ok())
            .unwrap_or(5)
            .max(1)
            .min(i16::MAX as i32);

        // 五条线 x 五档，顺序与状态组 804..808 一一对应。
        const POTIONS: [i32; 25] = [
            2020, 2021, 2022, 2023, 2024, // 804 物攻增加
            2025, 2026, 2027, 2028, 2029, // 805 法术攻击增加
            2030, 2031, 2032, 2033, 2034, // 806 物理防御增加
            2035, 2036, 2037, 2038, 2039, // 807 法术防御增加
            2040, 2041, 2042, 2043, 2044, // 808 生命上限增加
        ];

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let container = CONTAINER_INVENTORY as u8;
        let used = match goods_dao::used_places(&database, actor_id, container) {
            Ok(used) => used,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        let free: Vec<u8> = (0..INVENTORY_SLOTS)
            .filter(|place| !used.contains(place))
            .take(POTIONS.len())
            .collect();
        if free.len() < POTIONS.len() {
            return Reply::error(
                "no_slot",
                format!(
                    "背包只剩 {} 个空格，要发 {} 瓶药",
                    free.len(),
                    POTIONS.len()
                ),
            );
        }
        for (goods_id, place) in POTIONS.iter().zip(free) {
            let mut row = SGoodsGet_GetSet::default();
            row.lContainerID = container;
            row.lPlace = place;
            row.lGoodsID = *goods_id;
            row.lNum = count as i16;
            if let Err(error) = goods_dao::insert(&mut database, actor_id, &row) {
                return Reply::error("db", format!("写库失败: {error}"));
            }
        }
        drop(database);
        self.push_container(actor_id, container);
        Reply::ok_line(format!(
            "已把 {} 瓶 BUFF 药（各 {count} 个）塞进容器 {container}",
            POTIONS.len()
        ))
    }

    pub(crate) fn add(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error(
                "bad_args",
                "用法：add <角色> <物品ID> [数量] [容器] [格位] [精炼 0..7]",
            );
        };
        let Some(goods_text) = request.arg(1) else {
            return Reply::error(
                "bad_args",
                "用法：add <角色> <物品ID> [数量] [容器] [格位] [精炼 0..7]",
            );
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        let goods_id: i32 = match goods_text.parse() {
            Ok(goods_id) => goods_id,
            Err(_) => return Reply::error("bad_args", format!("物品 ID 不是数字：{goods_text}")),
        };
        let count: i32 = request
            .arg(2)
            .and_then(|text| text.parse().ok())
            .unwrap_or(1)
            .max(1);
        let container: u8 = request
            .arg(3)
            .and_then(|text| text.parse().ok())
            .unwrap_or(CONTAINER_INVENTORY as u8);
        let capacity = match container {
            1 => EQUIPMENT_SLOTS,
            2 => INVENTORY_SLOTS,
            other => {
                return Reply::error(
                    "bad_container",
                    format!("容器只能是 1（装备）或 2（背包），收到 {other}"),
                )
            }
        };

        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };

        let requested_place = match request.arg(4) {
            Some(text) => match text.parse::<u8>() {
                Ok(place) => Some(place),
                Err(_) => {
                    return Reply::error("bad_args", format!("格位不是数字：{text}"))
                }
            },
            None => None,
        };
        let place = match requested_place {
            Some(place) if place >= capacity => {
                return Reply::error(
                    "bad_args",
                    format!("格位 {place} 超出容器 {container} 的范围（0..{capacity}）"),
                )
            }
            Some(place) => place,
            None => {
                let used = match goods_dao::used_places(&database, actor_id, container) {
                    Ok(used) => used,
                    Err(error) => return Reply::error("db", error.to_string()),
                };
                match (0..capacity).find(|place| !used.contains(place)) {
                    Some(place) => place,
                    None => {
                        return Reply::error(
                            "no_slot",
                            format!("容器 {container} 满了（{capacity} 格都占着）"),
                        )
                    }
                }
            }
        };

        // 第 6 个参数：精炼等级 0..=7（可省，默认 0）。
        // 为什么需要它：外观包（0x1067）第 5 字节给的就是精炼等级，客户端拿它去查装备表
        // 「精炼1~7 颜色」列刷模型调色。要把同一件装备发成 +0 / +4 / +7 三份做对比，
        // 就得让 add 能指定这个值，否则发出来全是 +0。
        let upgrade: u8 = match request.arg(5) {
            Some(text) => match text.parse::<u8>() {
                Ok(level) if level <= 7 => level,
                _ => {
                    return Reply::error("bad_args", format!("精炼等级必须 0..7，收到 {text}"))
                }
            },
            None => 0,
        };

        let mut row = SGoodsGet_GetSet::default();
        row.lContainerID = container;
        row.lPlace = place;
        row.lGoodsID = goods_id;
        row.lNum = count.min(i16::MAX as i32) as i16;
        // 装备必须带耐久。服务端算面板时「耐久 0 的件跳过」
        // （`gear_panel_bonus`，依据原厂 `CEquipment::OnEquip` 在 `nWareCur <= 0` 时直接 return），
        // 所以不发耐久等于发了一件没有属性的空壳。
        if let Some(prop) = self
            .state
            .config
            .goods
            .get(goods_id)
            .filter(|prop| prop.class == 1)
        {
            // 耐久取装备模板的「最大耐久上限」列：表里存的是已经 ×256 的值
            // （45 点写 11520）。客户端详情页第 11 段（`WndMgr!0x1002D120`）按
            // `值 / 256` 显示，硬编码 1000 会画成「耐久 3 / 3」。
            // 模板缺列时兜底 2560（=10 点），宁可显示保守值也不显示 3。
            let endurance = prop
                .equip
                .as_ref()
                .map_or(0, |equip| equip.durability_max);
            let endurance = if endurance > 0 { endurance } else { 2560 };
            // 存档字段是 i16：表里最大的 12800（=50 点）放得下，超了才截。
            let endurance = i16::try_from(endurance).unwrap_or(i16::MAX);
            row.lCurEndure = endurance;
            row.lCurMaxEndure = endurance;
            // lSmeltLevel 高 6 位 = 升级次数、低 2 位 = 凹槽数（goods.rs 的 update_count/slot_count）。
            // 凹槽固定给 3，跟 affixdemo 造的 +7 件保持一致。
            row.lSmeltLevel = (upgrade << 2) | 3;
            // +7 必须自带那一条精炼词条（玩家 2026-11-25：「+7 那个没有自己生成一个精炼词条」）。
            // 位置是槽 6（客户端画成暗金）：武器与首饰给「致命一击 +1%」（4901），
            // 防具与盾牌给「受到伤害 -1%」（4745）。
            if upgrade == 7 {
                use hx2_proto::goods::{
                    equip_kind_purpose, EQUIP_PURPOSE_ADORN, EQUIP_PURPOSE_WEAPON,
                    EFFECT_SLOT_REFINE_DISPLAY,
                };
                // 复用上面已取到的模板，别再查一次表。
                let offensive = prop.equip.as_ref().is_some_and(|equip| {
                    matches!(
                        equip_kind_purpose(equip.kind),
                        Some(EQUIP_PURPOSE_WEAPON) | Some(EQUIP_PURPOSE_ADORN)
                    )
                });
                let effect: u16 = if offensive { 4901 } else { 4745 };
                let bytes = effect.to_le_bytes();
                row.EffectBuf[EFFECT_SLOT_REFINE_DISPLAY * 2] = bytes[0];
                row.EffectBuf[EFFECT_SLOT_REFINE_DISPLAY * 2 + 1] = bytes[1];
            }
        }
        // ponytail: 唯一 ID / 制造者 / 附加属性先留空。客户端显示物品不依赖它们，
        // 等需要「带属性的装备」时再按 SGoodsGet_GetSet 的 ItemName 规则生成。
        if let Err(error) = goods_dao::insert(&mut database, actor_id, &row) {
            return Reply::error("db", format!("写库失败: {error}"));
        }
        drop(database);

        self.push_container(actor_id, container);

        let map_id = self
            .lock_database()
            .ok()
            .and_then(|database| hx2_db::actor::load(&database, actor_id).ok().flatten())
            .map(|record| record.lCurMapID as i32)
            .unwrap_or(0);
        // uid 由服务端进程级分配（GoodsUidAllocator），不能按格位算；从账本取该格的实际 uid。
        let uid_low = {
            let book = load_goods_book(&self.state.database, &self.state.config.goods, actor_id);
            book.container(container as u32)
                .and_then(|slot| slot.get(place as i32))
                .map(|goods| goods.uid.max(1) as u32)
                .unwrap_or(0)
        };
        let uid_high = goods_uid_high(map_id);
        // packed 结构体的字段同样不能直接引用。
        let stack = row.lNum;
        Reply::ok_line(format!(
            "container={container} place={place} goods={goods_id} count={stack} uid={uid_high:08X}{uid_low:08X}"
        ))
    }

    /// 把第一批 36 件调试物品直接写进背包（容器 2）格 0~35。
    ///
    /// 为什么不做成 36 次 add：用户要求「直接把物品写进库」并按格位逐个调试，
    /// 一条命令铺满整版才能保证「格 N = 清单第 N 个」这个对应关系不会错位。
    /// 清单来自 Medicament/Warrant/Valuables 三张表按 ID 升序去掉装备后的前 36 个：
    /// 1912 锄头、1913 药铲，其余 2000..=2033 连续 34 件。
    pub(crate) fn fillbag(&self, request: &Request) -> Reply {
        let Some(actor_text) = request.arg(0) else {
            return Reply::error("usage", "用法：fillbag <角色>");
        };
        let actor_id = match self.resolve_actor(actor_text) {
            Ok(actor_id) => actor_id,
            Err(message) => return Reply::error("no_actor", message),
        };
        // 1912、1913 是 Warrant 表里 id 最小的两件，2000~2033 是 Medicament 的前 34 件。
        let batch: Vec<i32> = std::iter::once(1912)
            .chain(std::iter::once(1913))
            .chain(2000..=2033)
            .collect();
        if batch.len() > INVENTORY_SLOTS as usize {
            return Reply::error(
                "internal",
                format!("清单 {} 件，超过背包 {} 格", batch.len(), INVENTORY_SLOTS),
            );
        }
        let container = CONTAINER_INVENTORY as u8;
        let mut database = match self.lock_database() {
            Ok(database) => database,
            Err(message) => return Reply::error("db", message),
        };
        let used = match goods_dao::used_places(&database, actor_id, container) {
            Ok(used) => used,
            Err(error) => return Reply::error("db", error.to_string()),
        };
        for place in &used {
            if let Err(error) = goods_dao::delete_slot(&mut database, actor_id, container, *place) {
                return Reply::error("db", format!("清空格 {place} 失败: {error}"));
            }
        }
        for (place, goods_id) in batch.iter().enumerate() {
            let mut row = SGoodsGet_GetSet::default();
            row.lContainerID = container;
            row.lPlace = place as u8;
            row.lGoodsID = *goods_id;
            row.lNum = LEDGER_BATCH_STACK;
            if let Err(error) = goods_dao::insert(&mut database, actor_id, &row) {
                return Reply::error("db", format!("写入格 {place} 失败: {error}"));
            }
        }
        drop(database);
        self.push_container(actor_id, container);
        Reply::ok_line(format!(
            "fillbag -> actor {actor_id}：清掉 {} 格，写入 {} 件（每件 {} 个）",
            used.len(),
            batch.len(),
            LEDGER_BATCH_STACK
        ))
    }

}
