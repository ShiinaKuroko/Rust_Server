# -*- coding: utf-8 -*-
"""NPC 工坊后台 —— 本地 HTTP 服务，给编辑器提供文件交互 API。

启动:   C:/Python315/python.exe tools/gm/npc_workshop/server.py [端口]
浏览器: http://127.0.0.1:8940

只读写本仓库内文件；对客户端 Data/Pke 的写入一律先留 .bak 备份。
"""
import json
import os
import re
import shutil
import subprocess
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse, parse_qs

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))  # 05.project（server.py 在 tools/gm/npc_workshop/ 下，向上 4 层）
SERVER_DATA = os.path.join(ROOT, "server", "data")
SCP = os.path.join(SERVER_DATA, "Scp")
CLIENT = os.path.join(ROOT, "hx2_local_Client", "华夏Ⅱonline version.1")
PKE = os.path.join(CLIENT, "Data", "Pke")
MONSTER_MPK = "459dff5ec3f0ddf5370cef0fd6cef8e4.mpk"
HOST8B10 = os.path.join(ROOT, "temp", "crack", "host8b10.exe")
WORKSHOP = os.path.dirname(os.path.abspath(__file__))  # 本文件所在目录（Rust_Server/tools/npc_workshop）
CACHE = os.path.join(WORKSHOP, "cache")
DIALOG_JSON = os.path.join(SERVER_DATA, "npc_dialog.json")
# 北郡一及全部北郡线的 yOff（MapCoordinate.h：显示X=(sx+sy-yOff)/2）
YOFF_DEFAULT = 374

os.makedirs(CACHE, exist_ok=True)


# ---------- 客户端怪物总表（ThingTable） ----------

def _run_host8b10(src, out):
    """host8b10 的 keystream 依赖输入文件名（basename），src 必须叫 459dff5e....mpk。"""
    r = subprocess.run([HOST8B10, src, out, "abcd"], capture_output=True, text=True, timeout=120)
    if "8B10 ret=1" not in r.stdout:
        raise RuntimeError("host8b10 失败:\n" + r.stdout + r.stderr)


def decrypt_monster_table():
    """解密客户端怪物总表，返回 (明文 bytes, 客户端表缓存路径)。缓存按 mtime 失效。"""
    src = os.path.join(PKE, MONSTER_MPK)
    cached_plain = os.path.join(CACHE, "monster_table.txt")
    cached_cipher = os.path.join(CACHE, MONSTER_MPK)
    if not (os.path.exists(cached_plain) and os.path.exists(cached_cipher)
            and os.path.getmtime(cached_cipher) == os.path.getmtime(src)):
        shutil.copyfile(src, cached_cipher)
        _run_host8b10(cached_cipher, cached_plain)
    with open(cached_plain, "rb") as f:
        return f.read(), cached_plain


def monster_table_rows():
    """把客户端怪物总表解析成 [ {name, id, resid, headresid, ...} ]（GBK）。"""
    raw, _ = decrypt_monster_table()
    rows = []
    for line in raw.decode("gbk", errors="replace").splitlines()[1:]:
        cols = line.split(",")
        if len(cols) < 8 or not cols[0]:
            continue
        rows.append({
            "name": cols[0], "id": cols[1], "resid": cols[2],
            "headresid": cols[3], "type": cols[5], "phyle": cols[6],
            "camp": cols[7], "level": cols[8], "hp": cols[9], "mp": cols[10],
        })
    return rows


def add_monster_table_row(name, row_cols):
    """往客户端怪物总表加一行（GBK），并重加密写回（先备份）。row_cols 为数据列（不含名字）。"""
    raw, cached_plain = decrypt_monster_table()
    gbk_name = name.encode("gbk")
    if gbk_name in raw or b"," + row_cols[0] + b"," in raw[:200]:
        pass  # 名字可能已存在；模板 ID 查重
    new_row = gbk_name + b"," + row_cols
    body = raw if raw.endswith(b"\r\n") else raw + b"\r\n"
    new_body = body + new_row + b"\r\n"
    # 写明文缓存（保持同名文件名，keystream 才一致）
    work_plain = os.path.join(CACHE, MONSTER_MPK)
    with open(work_plain, "wb") as f:
        f.write(new_body)
    work_cipher = os.path.join(CACHE, "encrypted_" + MONSTER_MPK)
    _run_host8b10(work_plain, work_cipher)
    # 验证：解密回来必须等于 new_body
    verify = os.path.join(CACHE, "verify_" + MONSTER_MPK)
    shutil.copyfile(work_cipher, verify)
    _run_host8b10(verify, os.path.join(CACHE, "verify_plain.mpk.txt"))
    with open(os.path.join(CACHE, "verify_plain.mpk.txt"), "rb") as f:
        if f.read() != new_body:
            raise RuntimeError("客户端表加密自检失败，未写回")
    # 写回（备份原文件）
    target = os.path.join(PKE, MONSTER_MPK)
    bak = target + ".bak-npcworkshop"
    if not os.path.exists(bak):
        shutil.copyfile(target, bak)
    shutil.copyfile(work_cipher, target)
    # 刷新缓存（mtime 变了）
    os.remove(cached_plain)
    os.remove(os.path.join(CACHE, MONSTER_MPK))
    return {"ok": True, "bytes": len(new_body), "backup": os.path.basename(bak)}


# ---------- 服务端数据文件 ----------

def load_spawns():
    """npc_spawns.csv -> [ {map_id, template_id, x, y, direction, name} ]（GBK，名字 hex）。"""
    path = os.path.join(SCP, "npc_spawns.csv")
    out = []
    with open(path, "rb") as f:
        for line in f.read().decode("gbk", errors="replace").splitlines()[1:]:
            cols = line.split(",")
            if len(cols) < 6 or not cols[0].isdigit():
                continue
            try:
                name = bytes.fromhex(cols[5]).decode("gbk", errors="replace") if cols[5] else ""
            except ValueError:
                name = ""
            out.append({
                "map_id": int(cols[0]), "template_id": cols[1],
                "x": cols[2], "y": cols[3], "direction": cols[4], "name": name,
                "raw": cols,
            })
    return out


def append_spawn(map_id, template_id, x, y, direction, name):
    """往 npc_spawns.csv 追加一行（服务器坐标 + GBK 名字 hex）。"""
    path = os.path.join(SCP, "npc_spawns.csv")
    bak = path + ".bak-npcworkshop"
    if not os.path.exists(bak):
        shutil.copyfile(path, bak)
    name_hex = name.encode("gbk").hex()
    row = ",".join([str(map_id), str(template_id), str(x), str(y), str(direction), name_hex] + [""] * 10)
    with open(path, "ab") as f:
        f.write(("\r\n" if open(path, "rb").read()[-2:] != b"\r\n" else "") + row + "\r\n".encode())
    return {"ok": True, "row": row}


def next_npc_template_id():
    """挑下一个不冲突的 6000 段模板 ID（从 6000060 起找空位）。"""
    rows = monster_table_rows()
    taken = {int(r["id"]) for r in rows if r["id"].isdigit() and 6000000 <= int(r["id"]) < 6100000}
    taken |= {int(r["template_id"]) for r in load_spawns() if r["template_id"].isdigit()}
    n = 6000060
    while n in taken:
        n += 1
    return n


def load_dialog(name):
    if not os.path.exists(DIALOG_JSON):
        return None
    with open(DIALOG_JSON, "rb") as f:
        data = json.loads(f.read().decode("utf-8"))
    return data.get(name)


def save_dialog(name, dialog):
    data = {}
    if os.path.exists(DIALOG_JSON):
        with open(DIALOG_JSON, "rb") as f:
            data = json.loads(f.read().decode("utf-8"))
    data[name] = dialog
    tmp = DIALOG_JSON + ".tmp"
    with open(tmp, "wb") as f:
        f.write(json.dumps(data, ensure_ascii=False, indent=2).encode("utf-8"))
    os.replace(tmp, DIALOG_JSON)
    return {"ok": True, "path": "server/data/npc_dialog.json"}


def append_shop(map_id, npc_id, goods):
    """npc_shop.res 追加 Object 条目（顶层=NPC 常量名, NpcID, Goods）。"""
    path = os.path.join(SCP, "npc_shop.res")
    bak = path + ".bak-npcworkshop"
    if not os.path.exists(bak):
        shutil.copyfile(path, bak)
    obj_name = "npcworkshop_%d" % npc_id
    goods_str = ",".join(str(g) for g in goods) + ",0,0,0"
    block = (
        "\r\nObject %s = 1\r\n{\r\n"
        "    MapID = %d\r\n"
        "    NpcID = %d\r\n"
        "    Goods = %s\r\n}\r\n" % (obj_name, map_id, npc_id, goods_str)
    )
    with open(path, "ab") as f:
        f.write(block.encode("gbk"))
    return {"ok": True, "object": obj_name}


# ---------- 坐标换算 ----------

def display_to_server(display_x, display_y, yoff=YOFF_DEFAULT):
    """显示坐标 -> 服务器坐标。serverX=显示X+显示Y, serverY=显示Y-显示X+yOff。"""
    return display_x + display_y, display_y - display_x + yoff


# ---------- HTTP ----------

class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass  # 静默访问日志

    def _send(self, code, ctype, body):
        self.send_response(code)
        self.send_header("Content-Type", ctype + "; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _json(self, obj, code=200):
        self._send(code, "application/json", json.dumps(obj, ensure_ascii=False).encode("utf-8"))

    def _body(self):
        length = int(self.headers.get("Content-Length", 0))
        return json.loads(self.rfile.read(length).decode("utf-8")) if length else {}

    def do_GET(self):
        url = urlparse(self.path)
        path = url.path
        if path == "/" or path == "/index.html":
            with open(os.path.join(WORKSHOP, "index.html"), "rb") as f:
                self._send(200, "text/html", f.read())
        elif path == "/api/templates":
            self._json({"rows": monster_table_rows()})
        elif path == "/api/spawns":
            self._json({"rows": load_spawns()})
        elif path == "/api/dialog":
            name = parse_qs(url.query).get("name", [""])[0]
            self._json({"name": name, "dialog": load_dialog(name)})
        else:
            self._json({"error": "unknown path", "path": path}, 404)

    def do_POST(self):
        url = urlparse(self.path)
        body = self._body()
        try:
            if url.path == "/api/create":
                # 一键生成：spawns + shop + 客户端表（缺条目时）+ dialog
                name = body["name"][:15]  # 客户端名 31 GBK 字节，中文 15 字安全
                template_id = int(body.get("template_id") or next_npc_template_id())
                map_id = int(body["map_id"])
                yoff = int(body.get("yoff", YOFF_DEFAULT))
                sx, sy = display_to_server(int(body["display_x"]), int(body["display_y"]), yoff)
                direction = int(body.get("direction", 4))
                goods = [int(g) for g in body.get("goods", [])]
                dialog = body.get("dialog")
                result = {"server_x": sx, "server_y": sy, "template_id": template_id}
                # 客户端表：名字/模板缺条目就补一行（抄杂货店掌柜 10015 的数据列）
                rows = monster_table_rows()
                if not any(r["id"] == str(template_id) for r in rows):
                    base = next((r for r in rows if r["id"] == "10015"), None)
                    if base is None:
                        raise RuntimeError("客户端表里找不到 10015 参照行")
                    raw, _ = decrypt_monster_table()
                    for line in raw.decode("gbk", errors="replace").splitlines():
                        cols = line.split(",")
                        if len(cols) > 1 and cols[1] == "10015":
                            data_cols = line.encode("gbk").split(b",")[1:]
                            result["clienttable"] = add_monster_table_row(name, b",".join(
                                [str(template_id).encode()] + data_cols[1:]))
                            break
                result["spawn"] = append_spawn(map_id, template_id, sx, sy, direction, name)
                if goods:
                    result["shop"] = append_shop(map_id, template_id, goods)
                if dialog:
                    result["dialog"] = save_dialog(name, dialog)
                result["next"] = "重启服务端后进图看效果（刷怪只在首载地图时跑）"
                self._json(result)
            elif url.path == "/api/dialog":
                name = body["name"]
                self._json(save_dialog(name, body["dialog"]))
            elif url.path == "/api/clienttable/add":
                self._json(add_monster_table_row(body["name"], body["row_cols"].encode("gbk")))
            else:
                self._json({"error": "unknown path", "path": url.path}, 404)
        except Exception as error:  # noqa: BLE001 —— 后台要把错误原样给前端
            self._json({"error": "%s: %s" % (type(error).__name__, error)}, 500)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8940
    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print("NPC 工坊后台已启动: http://127.0.0.1:%d  (Ctrl+C 停止)" % port)
    server.serve_forever()


if __name__ == "__main__":
    main()
