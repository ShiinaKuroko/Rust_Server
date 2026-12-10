//! 登录服：账号校验、进入码、角色列表下发。
//!
//! 拆分自原 session.rs（2026-11-21），只搬不改逻辑。

use super::*;

/// 登录服：建连先发 ENTERCODE，客户端用它异或 USERLOGIN，我们回角色列表。
pub fn handle_login(stream: TcpStream, state: Arc<AppState>) -> io::Result<()> {
    let mut connection = Connection::new(stream)?;
    let peer = connection.peer();
    let enter_code: u32 = 0;

    send_enter_code(&mut connection, &peer, enter_code)?;

    // 选角段要记住是谁登录的：USERLOGIN 之后所有包都靠这个。
    let mut logged_in_user: Option<i32> = None;

    loop {
        let Some(packets) = connection.recv()? else {
            println!("[{peer}] 对端关闭");
            return Ok(());
        };
        for packet in packets {
            let Some((root, main_action, body)) = split_head(&packet) else {
                println!("[{peer}] ← 短包 {} 字节，丢弃", packet.len());
                continue;
            };
            println!(
                "[{peer}] ← root={root} main={main_action} body={} 字节 {}",
                body.len(),
                hex_preview(body, 32)
            );

            match (root, main_action) {
                (CMD_ROOT_LOGIN, LOGIN_CS_USERLOGIN) => {
                    match handle_user_login(&mut connection, &peer, body, enter_code, &state) {
                        Ok(user_id) => logged_in_user = Some(user_id),
                        Err(error) => println!("[{peer}]   登录失败: {error}"),
                    }
                }
                (CMD_ROOT_SELECTACTOR, SELECTACTOR_CS_SELECT) => {
                    // SELECT 两个方向共用编号 1：客户端发过来是「我要进这个角色」，
                    // 服务端发过去是「这是你的角色列表」。这里按请求处理。
                    handle_select(&mut connection, &peer, logged_in_user, body, &state)?;
                }
                (CMD_ROOT_SELECTACTOR, SELECTACTOR_CS_TURNRUN) => {
                    handle_turn_run(&mut connection, &peer, logged_in_user)?;
                }
                (CMD_ROOT_SELECTACTOR, SELECTACTOR_CS_CREATEACTOR) => {
                    match handle_create_actor(&peer, logged_in_user, body, &state) {
                        Ok(outcome) => {
                            // 建完重发角色列表。ROOTSELECTACTOR_SC_MAIN_SELECT = (2,1)：
                            // 客户端 sub_10015BF0 case 1 收到 root=2 才会重画选角界面。
                            println!("[{peer}]   建号结果: {outcome}");
                            send_actor_list(
                                &mut connection,
                                &peer,
                                logged_in_user,
                                &state,
                                CMD_ROOT_SELECTACTOR,
                                SELECTACTOR_SC_SELECT,
                            )?;
                        }
                        Err(error) => println!("[{peer}]   建号失败: {error}"),
                    }
                }
                (CMD_ROOT_SELECTACTOR, SELECTACTOR_CS_DELETEACTOR) => {
                    match handle_delete_actor(&peer, logged_in_user, body, &state) {
                        Ok(()) => send_actor_list(
                            &mut connection,
                            &peer,
                            logged_in_user,
                            &state,
                            CMD_ROOT_SELECTACTOR,
                            SELECTACTOR_SC_SELECT,
                        )?,
                        Err(error) => println!("[{peer}]   删号失败: {error}"),
                    }
                }
                (CMD_ROOT_SELECTACTOR, SELECTACTOR_SC_JUMP_START) => {
                    // (2,7) 两个方向共用编号 7：客户端点「进入游戏」时发 132 字节请求，
                    // 服务端回 24 字节 JUMP_START 放它去连场景服。
                    //
                    // 客户端组包在 Controller.dll 0x10001670 → 0x10016180：
                    //   body[0x00..0x04] = sink[+0x2C]（选中角色索引，0x100162d0 恒写 0）
                    //   body[0x04..0x84] = sub_10016370 加密体（128 字节，服务端无需解）
                    //   SendMsg(7, body, 0x84)
                    // 同函数里的日志串 0x663D39A4 就是 trace.txt 那句
                    // 「准备连接Sence Server,  %d, IP: %s, PORT: %d」。
                    handle_turn_run_with_log(&mut connection, &peer, logged_in_user, body.len())?;
                }
                (CMD_ROOT_SELECTACTOR, SELECTACTOR_CS_MAC) => {
                    println!("[{peer}] 选角段收到 MAC（{} 字节），本段不需要，忽略", body.len());
                }
                (CMD_ROOT_ERROR, _) => {
                    println!("[{peer}] 客户端报告错误包，断开");
                    return Ok(());
                }
                _ => {}
            }
        }
    }
}

/// (1,5) ENTERCODE：enter_code(4) + RandStrBuf[32] = 36 字节。
///
/// 客户端 sub_1000BE20 case 5 里 n4 必须 == 36，否则直接丢包。
pub(super) fn send_enter_code(connection: &mut Connection, peer: &str, enter_code: u32) -> io::Result<()> {
    let mut body = Vec::with_capacity(4 + 36);
    body.extend_from_slice(&CMD_ROOT_LOGIN.to_le_bytes());
    body.extend_from_slice(&LOGIN_SC_ENTERCODE.to_le_bytes());
    body.extend_from_slice(&enter_code.to_le_bytes());
    body.extend_from_slice(&[0u8; 32]);
    connection.send(&body)?;
    println!("[{peer}] → (1,5) ENTERCODE enter_code={enter_code}");
    Ok(())
}

/// 解 (1,1) USERLOGIN，认账号（没有就按首次登录自动开户），返回 user_id。
pub(super) fn handle_user_login(
    connection: &mut Connection,
    peer: &str,
    body: &[u8],
    enter_code: u32,
    state: &Arc<AppState>,
) -> io::Result<i32> {
    let mut plain = body.to_vec();
    decrypt_single_xor(
        &mut plain,
        enter_code as u8,
        LOGIN_PACKET_XOR_START,
        LOGIN_PACKET_XOR_ADD,
    );
    // ponytail: 临时诊断落盘，摸清 USERLOGIN 真实布局后删。
    let _ = std::fs::write("temp/net-recon/login_body.bin", body);
    let _ = std::fs::write("temp/net-recon/login_plain.bin", &plain);

    let user_name = read_c_string(&plain, USER_LOGIN_NAME_OFFSET, USER_LOGIN_NAME_LEN);
    if user_name.is_empty() {
        println!("[{peer}]   登录包 {} 字节里没有用户名，回错误码", plain.len());
        connection.send(&encode_login_failure(1))?;
        return Err(io::Error::new(io::ErrorKind::InvalidData, "用户名为空"));
    }
    println!("[{peer}]   登录用户名 = {user_name:?}（包体 {} 字节）", plain.len());

    let user_id = ensure_account(peer, &user_name, state)?;
    // 登录成功：ROOTLOGIN_SC_MAIN_TURNSELECT = (1,2)。
    send_actor_list(connection, peer, Some(user_id), state, CMD_ROOT_LOGIN, LOGIN_SC_TURNSELECT)?;
    Ok(user_id)
}

/// 账号不存在就建一个。私服不校验密码（客户端发的是不可逆 SHA1）。
pub(super) fn ensure_account(peer: &str, user_name: &str, state: &Arc<AppState>) -> io::Result<i32> {
    let database = state
        .database
        .lock()
        .map_err(|_| io::Error::other("数据库锁被毒化"))?;

    if let Some(account) = user::find_by_name(&database, user_name)
        .map_err(|error| io::Error::other(format!("查账号失败: {error}")))?
    {
        return Ok(account.lUserID);
    }

    let mut account = SAreaUserAdd_Set::default();
    let name_bytes = user_name.as_bytes();
    let take = name_bytes.len().min(account.UserName.len() - 1);
    account.UserName[..take].copy_from_slice(&name_bytes[..take]);
    let user_id = user::create(&database, &account)
        .map_err(|error| io::Error::other(format!("建账号失败: {error}")))?;
    println!("[{peer}]   首次登录，已自动开户 user_id={user_id} name={user_name}");
    Ok(user_id)
}

