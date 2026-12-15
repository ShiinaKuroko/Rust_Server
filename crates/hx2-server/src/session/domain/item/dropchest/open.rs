use super::*;

/// 拾取一只掉落箱：把里面的东西放回背包，再从世界里删掉箱子。
///
/// 触发点是客户端点地上的箱子发出的普通攻击（上行 `0x1008`）——
/// `combat::handle_client_skill` 解析出目标 uid 之后先来这里查一次，命中就不走战斗。
///
/// 背包满时箱子原样留着（不删、不落地），东西不会凭空蒸发。
/// 客户端点了地上的掉落盒（上行 0x103B），给它弹 4x6 拾取列表。
///
/// 上行 body = [8 字节盒子 uid][u32 1]（CBox::sub_1000B750，slot24）。
///
/// 下行同样是 action 0x103B，但 body 是 [u32 子类型][载荷]——客户端在
/// CBox::slot26（sub_1000B9C0）里按第一个 u32 分支：
/// - 1 → sub_1000BDB0(参数)：打开窗口 135（CTreasureWnd，4x6 物品格）
/// - 2 → sub_1000BE70(列表, 长度)：[u32 数量] + 每件 8 字节 [uid 低][uid 高]
/// - 3 → sub_1000C0F0()：关闭窗口
/// - 4 → sub_1000C340()：列表内容变更
///
/// 所以顺序是「先补物品私有上下文 → 再 2 填列表 → 最后 1 开窗」：
/// 填列表那条会在所有物品对象都建好后自己再开一次窗，但那一步只在物品对象
/// 建成功时执行；把 1 放最后，能保证窗口一定打开。盒子里的东西用丢弃那一刻
/// 记账的 uid（见 DropChest::uid_low），不用重新分配 —— 客户端按这个 uid 建对象。
pub(crate) fn open_drop_chest(
    state: &Arc<AppState>,
    world_state: &mut WorldState,
    peer: &str,
    actor_id: i32,
    box_uid: i64,
    subtype: u32,
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let _ = world_state;
    // 上行 body = [8 字节盒子 uid][u32 子类型]：1 = 请求打开（CBox::slot24 / sub_1000B750），
    // 3 = 请求关闭（slot25 / sub_1000B890）。
    //
    // 之前不分子类型、一律回「开窗」，于是「客户端要关 → 我们又开」死循环，
    // 客户端被高频包刷到交互失灵（用户 2026-11-24 实测「直接无法交互」）。
    if subtype != 1 && subtype != 3 {
        println!("[{peer}]   点掉落盒 #{box_uid:016X} 子类型={subtype} 暂不处理");
        return Ok(());
    }
    if subtype == 3 {
        // 客户端点一次盒子会连发「1（开）」和「3（关）」，两条几乎同时到。
        //
        // 2026-11-25 探针实测：早先这里「3 清除防抖记录」，于是客户端每帧发的
        // 「1」都能突破防抖重新回三包 —— 点一次盒子服务端发出 45 条私有上下文，
        // 客户端收包队列瞬间溢出，只有 2 条进了分发。表现就是窗口不开。
        //
        // 现在 3 什么都不做（既不清记录也不回包）：开窗节奏完全由 subtype 1 的
        // 时间窗控制，客户端连发再多也只回一次。
        return Ok(());
    }
    // 防抖：客户端会把 subtype 1 连发（鼠标停在盒子上每帧一条）。
    // 每回一次「填列表」客户端就会重建一次 CTreasureWnd（sub_1000BE70 先清列表），
    // 表现就是窗口一直闪。所以这里改成「打开状态」而非短时防抖：
    // 客户端发 subtype 3（关闭）时才清标记（见上面的 subtype==3 分支），
    // 另留 60 秒兜底，防止玩家不关窗直接走开导致这个盒子永久打不开。
    // 2 秒窗口：客户端停在盒子上每帧重发 subtype 1，只认第一次；
    // 玩家隔两秒再点仍然能重开（早先设 60 秒会让「关掉再点」失效）。
    const BOX_OPEN_TTL: std::time::Duration = std::time::Duration::from_secs(2);
    {
        let now = std::time::Instant::now();
        let opens = &mut world_state.items.box_open_at;
        if let Some(last) = opens.get(&(actor_id, box_uid)) {
            if now.duration_since(*last) < BOX_OPEN_TTL {
                return Ok(());
            }
        }
        opens.insert((actor_id, box_uid), now);
    }
    let contents = world_state.items.drop_chests.get(&box_uid).cloned();
    let Some(chest) = contents else {
        println!(
            "[{peer}]   点掉落盒 #{box_uid:016X} 子类型={subtype} → 服务端没有这个盒子（actor {actor_id}）"
        );
        return Ok(());
    };
    // 有人来看 = 停止计时，否则玩家正在看拾取列表，盒子到点带着列表一起消失。
    if let Some(stored) = world_state.items.drop_chests.get_mut(&box_uid) {
        stored.dropped_at = std::time::Instant::now();
    }
    let summary: Vec<String> = chest
        .items
        .iter()
        .map(|item| format!("物品{}x{}", item.goods_id, item.number))
        .collect();
    println!(
        "[{peer}]   点掉落盒 #{box_uid:016X} 子类型={subtype} → 里面 {} 格：{}（actor {actor_id}）",
        chest.items.len(),
        summary.join(" ")
    );

    // 下行整包 = SC_THING_HEAD(4) + 盒子 uid(8) + sub_msgid(2) + body（THING_ACTION_HEAD_LEN=14）。
    //
    // **body 前 8 字节必须再带一遍盒子 uid**（2026-11-24 运行时探针实测）：
    // 客户端 CCreatureAction_Creature_OpenBox_CSC（sub_10017A90）的第一件事是
    //   v5 = (*a1+16)(a1, &v4);          // 取 data —— 拿到的是 body，**不含** 14 字节头
    //   v1 = *v5; v2 = v5[1]; v5 += 2;   // body 前 8 字节 = uid
    //   v3 = find(v1, v2);               // 查不到就整包丢弃
    // 也就是说头里那 8 字节 uid 这个 receiver 根本不看。
    //
    // 曾经（错误地）把 body 里的 uid 删掉、只留 [u32 子类型][u32 参数]，结果客户端
    // 把子类型 1 当成 uid 低位，find(1, 0) 永远查不到 → 每条包都被丢弃 → 窗口不开。
    // 运行时探针实测：接收器进入 10 次、find 调用 10 次、最后一次 uid=(1, 0)。
    //
    // 正确 body 布局：body = [u32 uid_low][u32 uid_high][u32 子类型][子类型参数]，
    // 找到对象后 v5 += 2 / v4 -= 8，剩余部分原样转给 CBox::slot26（vtable+104）。

    // 顺序是「先把东西备好，最后开窗」：
    //
    // 1) 先补物品私有上下文。`CBox::sub_1000BE70`（填列表）拿到 uid 后先去本地
    //    物品表查对象，查不到就自己 `CreateItem` —— 但那条路径只塞了 uid、没塞模板，
    //    建出来是空壳，`v16` 仍是 0，于是它连窗口都不开，只把盒子状态置成「已打开」。
    // 固定执行：先私有上下文（让客户端建出真物品对象），再填列表（subtype 2）。
    // 填列表处理完客户端会自己显示窗口 135 —— 见 sub_1000BE70 尾部 0xC093: push 3; push 135; slot3。
    {
        // 装备必须走 (5,2) 公共上下文：只有这条路径客户端才会建出效果对象，
        // (5,1) 只 memcpy 108 字节 —— 拾取窗口里的词条就是空的。
        for item in &chest.items {
            let rebuilt = item.equip.clone().and_then(|equip| {
                state.config.goods.get(item.goods_id).map(|prop| {
                    let mut goods = hx2_world::Goods::from_prop(
                        i64::from(item.uid_low),
                        prop,
                        item.number.max(1),
                    );
                    goods.equip = Some(equip);
                    goods
                })
            });
            match rebuilt {
                Some(goods) => {
                    println!(
                        "[{peer}] 场景服 → (5,2) 盒子物品公共上下文 uid={:08X}{:08X} 模板={} 数量={}",
                        item.uid_high, item.uid_low, item.goods_id, item.number
                    );
                    send_goods_context(&state.config, writer, item.uid_low, item.uid_high, &goods)?;
                }
                None => {
                    println!(
                        "[{peer}] 场景服 → (5,1) 盒子物品私有上下文 uid={:08X}{:08X} 模板={} 数量={}",
                        item.uid_high, item.uid_low, item.goods_id, item.number
                    );
                    send_item_context(
                        &state.config,
                        writer,
                        item.uid_low,
                        item.uid_high,
                        item.goods_id.max(0) as u32,
                        item.number.max(0) as u32,
                        0,
                        0,
                        DROP_CHEST_ITEM_ENDURE,
                        DROP_CHEST_ITEM_ENDURE,
                        &[0u8; hx2_proto::goods::EFFECT_SLOT_MAX * 2],
                        false,
                    )?;
                }
            }
        }

        // 1.5) 开窗请求（子类型 1）：客户端 CBox::sub_1000BDB0 干两件事——
        //   把盒子自身状态 this+17 置 1（之后 CBox::sub_1000AF20 才会发「关闭」=3），
        //   再给窗口管理器发一次动作 2。后者在 CTreasureWnd 的 switch 映射表里落
        //   default 空分支，所以它本身开不了窗口，但「状态置 1」是客户端认不认这个
        //   盒子已打开的依据，缺了它客户端只会一直重发 1、永不发 3。
        let mut open_body = Vec::with_capacity(16);
        open_body.extend_from_slice(&(box_uid as u32).to_le_bytes());
        open_body.extend_from_slice(&((box_uid >> 32) as u32).to_le_bytes());
        open_body.extend_from_slice(&1u32.to_le_bytes());
        open_body.extend_from_slice(&0u32.to_le_bytes());
        send_box_action(peer, box_uid, &open_body, writer)?;

        // 1.6) 主动把「盒子容器」推一遍。
        //
        // 客户端填列表（subtype 2）处理完会立刻给窗口 135 发消息 3 显示，
        // 紧接着 case 99 拿盒内物品的 uid 去容器管理器查（`CContainerMgr` slot2）；
        // 而它自己那条「打开容器 <物品uid>」的请求要等网络往返才回来，
        // 那时查必然是空的 → 窗口当场隐藏。先推一次，让它本地先有容器。
        // 容器号用**第一格**物品的 uid：客户端填列表尾部传给窗口的消息 3 里那个
        // uid 取自「第一个成功建出对象的物品」（sub_1000BE70 的 `if (!last) last = found`），
        // 窗口 case 99 又拿它去容器管理器查，所以两边必须对得上。
        if let Some(first) = chest.items.first() {
            send_drop_chest_container(peer, first.uid_low, &chest, writer)?;
        }

        // 2) 填列表：body = [u32 2][u32 件数] + 每件 [uid 低][uid 高]。
        //    一只掉落盒目前只装一件物品（丢弃时按件建盒）。
        // body = [u32 盒子 uid_low][u32 盒子 uid_high][u32 2][u32 件数][每件 8 字节 uid]。
        // 前 8 字节是 receiver 用来找盒子对象的，子类型 2 从第 9 字节开始。
        let mut fill_body = Vec::with_capacity(16 + chest.items.len() * 8);
        fill_body.extend_from_slice(&(box_uid as u32).to_le_bytes());
        fill_body.extend_from_slice(&((box_uid >> 32) as u32).to_le_bytes());
        fill_body.extend_from_slice(&2u32.to_le_bytes());
        fill_body.extend_from_slice(&(chest.items.len() as u32).to_le_bytes());
        for item in &chest.items {
            fill_body.extend_from_slice(&item.uid_low.to_le_bytes());
            fill_body.extend_from_slice(&item.uid_high.to_le_bytes());
        }
        send_box_action(peer, box_uid, &fill_body, writer)?;
    }

    // 不再发 subtype 1：它走到 `sub_1000BDB0` 后给窗口 135 发的是动作 2，
    // 而 CTreasureWnd 的 switch 映射表里 2 落到 default 空分支（0x1007AA10[2]=5），
    // 做了也没用。窗口显示完全由上面那条 subtype 2（填列表）触发。
    Ok(())
}

/// 发一条 action 0x103B 的盒子交互包。
pub(crate) fn send_box_action(
    peer: &str,
    box_uid: i64,
    body: &[u8],
    writer: &Sender<Vec<u8>>,
) -> io::Result<()> {
    let mut packet = vec![0u8; THING_ACTION_HEAD_LEN + body.len()];
    let Ok(len) = hx2_proto::wire::encode_thing_action(
        box_uid,
        crate::session::ACTION_OPEN_BOX,
        body,
        &mut packet,
    ) else {
        println!("[{peer}]   掉落盒交互组包失败，跳过");
        return Ok(());
    };
    packet.truncate(len);
    send_via(writer, &packet)?;
    // body = [u32 uid_low][u32 uid_high][u32 子类型][...]，子类型在偏移 8。
    let subtype = body
        .get(8..12)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .unwrap_or(u32::MAX);
    println!("[{peer}] 场景服 → (5,5) 0x103B 盒子交互 子类型={subtype} 包长={len}");
    Ok(())
}

