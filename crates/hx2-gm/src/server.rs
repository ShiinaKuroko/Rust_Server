//! TCP 监听与每条连接的读循环。
//!
//! 一个连接一条线程：请求/响应是同步语义，调试工具也没必要多路复用，
//! 线程模型最省心。每行独立处理，互不影响。

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use crate::command::{format_request, parse_request, Request};
use crate::reply::{encode_reply, Reply};

/// 单行请求的长度上限（字节）。超过直接回 `ERR bad_request`，不解析。
pub const MAX_LINE_LEN: usize = 4096;

/// 具体能力的实现者。`hx2-server` 实现它，`hx2-gm` 只负责调用。
pub trait GmHandler: Send + Sync + 'static {
    fn handle(&self, request: Request) -> Reply;
}

/// 已经跑起来的监听器。测试靠 `address()` 拿随机端口。
pub struct GmListener {
    address: SocketAddr,
    join: thread::JoinHandle<()>,
}

impl GmListener {
    /// 实际绑定的地址（传 `:0` 时就是系统分配的端口）。
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// 等监听线程退出（实际只有进程结束或 listener 出错时才会返回）。
    pub fn join(self) -> thread::Result<()> {
        self.join.join()
    }
}

/// 绑定地址并起监听线程。返回后即可连接。
pub fn spawn_listener<H: GmHandler>(address: &str, handler: Arc<H>) -> std::io::Result<GmListener> {
    let listener = TcpListener::bind(address)?;
    let local = listener.local_addr()?;
    println!("[hx2-gm] 调试 API 监听 {local}");
    let join = thread::spawn(move || {
        for connection in listener.incoming() {
            match connection {
                Ok(stream) => {
                    let handler = Arc::clone(&handler);
                    thread::spawn(move || serve_connection(stream, handler));
                }
                Err(error) => eprintln!("[hx2-gm] accept 失败: {error}"),
            }
        }
    });
    Ok(GmListener {
        address: local,
        join,
    })
}

fn serve_connection<H: GmHandler>(stream: TcpStream, handler: Arc<H>) {
    let peer = stream
        .peer_addr()
        .map(|address| address.to_string())
        .unwrap_or_else(|_| "未知".to_string());
    let Ok(read_half) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(read_half);
    let mut writer = stream;
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            // 对端正常关闭。
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        // ponytail: read_line 本身不设上限，超长行会先被读进内存再由
        // parse_request 拒绝。这里绑的是 127.0.0.1，先不为恶意输入加固；
        // 真要暴露到局域网时再加 take() 截断。
        let reply = match parse_request(&line, MAX_LINE_LEN) {
            Ok(None) => continue,
            Ok(Some(request)) => {
                println!("[hx2-gm] {peer} → {}", format_request(&request));
                let reply = handler.handle(request);
                if let Reply::Err { code, message } = &reply {
                    println!("[hx2-gm] {peer} ← ERR {code} {message}");
                }
                reply
            }
            Err(error) => Reply::error("bad_request", error.to_string()),
        };
        if writer.write_all(encode_reply(&reply).as_bytes()).is_err() {
            break;
        }
        if writer.flush().is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpStream;
    use std::sync::Arc;

    use super::*;

    struct EchoHandler;

    impl GmHandler for EchoHandler {
        fn handle(&self, request: Request) -> Reply {
            match request.verb.as_str() {
                "echo" => Reply::ok_line(request.args.join(" ")),
                "multi" => Reply::Ok(vec!["one".to_string(), "two".to_string()]),
                _ => Reply::error("unknown_verb", format!("不认识的动词 {}", request.verb)),
            }
        }
    }

    fn connect(listener: &GmListener) -> (BufReader<TcpStream>, TcpStream) {
        let stream = TcpStream::connect(listener.address()).expect("应能连上");
        let reader = BufReader::new(stream.try_clone().expect("应能复制"));
        (reader, stream)
    }

    fn read_reply(reader: &mut BufReader<TcpStream>) -> String {
        let mut header = String::new();
        reader.read_line(&mut header).expect("应有响应头");
        let count = header
            .trim_end()
            .strip_prefix("OK ")
            .and_then(|value| value.parse::<usize>().ok());
        match count {
            Some(count) => {
                let mut text = header;
                for _ in 0..count {
                    let mut line = String::new();
                    reader.read_line(&mut line).expect("应有正文行");
                    text.push_str(&line);
                }
                text
            }
            None => header,
        }
    }

    #[test]
    fn serves_requests_over_tcp() {
        let listener =
            spawn_listener("127.0.0.1:0", Arc::new(EchoHandler)).expect("监听应成功");
        let (mut reader, mut writer) = connect(&listener);

        writer.write_all(b"echo hello world\n").expect("应能写");
        assert_eq!(read_reply(&mut reader), "OK 1\nhello world\n");

        writer.write_all(b"multi\n").expect("应能写");
        assert_eq!(read_reply(&mut reader), "OK 2\none\ntwo\n");

        writer.write_all(b"nope\n").expect("应能写");
        assert_eq!(
            read_reply(&mut reader),
            "ERR unknown_verb 不认识的动词 nope\n"
        );
    }

    #[test]
    fn blank_line_gets_no_response_and_next_request_still_works() {
        let listener =
            spawn_listener("127.0.0.1:0", Arc::new(EchoHandler)).expect("监听应成功");
        let (mut reader, mut writer) = connect(&listener);

        writer
            .write_all("\n# 注释\necho 活着\n".as_bytes())
            .expect("应能写");
        assert_eq!(read_reply(&mut reader), "OK 1\n活着\n");
    }
}
