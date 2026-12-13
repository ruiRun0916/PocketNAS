#!/system/bin/sh
# PocketNAS Pro v4.0.0 (Rust Zero-GC Edition) — Daemon Launcher & Watchdog

MODDIR=${0%/*}
[ -d "$MODDIR" ] || MODDIR="/data/adb/modules/pocket_nas"

MOD_VER=$(grep '^version=' "$MODDIR/module.prop" 2>/dev/null | cut -d'=' -f2)
[ -z "$MOD_VER" ] && MOD_VER="v4.0.0"

# 1. 等待系统开机完成
until [ "$(getprop sys.boot_completed)" = "1" ]; do
    sleep 3
done
sleep 2

# 2. 初始化目录与日志轮转
mkdir -p "$MODDIR/logs" "$MODDIR/data" 2>/dev/null
LOG_FILE="$MODDIR/logs/service.log"

log() {
    local ts
    ts=$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo "0000-00-00 00:00:00")
    echo "[$ts] $1" >> "$LOG_FILE" 2>/dev/null
    if [ -f "$LOG_FILE" ]; then
        local sz
        sz=$(wc -c < "$LOG_FILE" 2>/dev/null || echo 0)
        if [ "$sz" -gt 128000 ]; then
            tail -n 60 "$LOG_FILE" > "${LOG_FILE}.tmp" 2>/dev/null
            mv "${LOG_FILE}.tmp" "$LOG_FILE" 2>/dev/null
        fi
    fi
}

log "PocketNAS Pro ${MOD_VER} (Rust) 启动中..."

chmod 666 /dev/net/tun 2>/dev/null
[ -f "$MODDIR/server/nas_server" ] && chmod 755 "$MODDIR/server/nas_server" 2>/dev/null
[ -f "$MODDIR/bin/openlist" ] && chmod 755 "$MODDIR/bin/openlist" 2>/dev/null

PORT=8080
FTP_PORT=2121
ALIST_PORT=5244
if [ -f "$MODDIR/config/config.json" ]; then
    PORT_CONF=$(grep -o '"port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$PORT_CONF" ] && [ "$PORT_CONF" -gt 0 ] && PORT="$PORT_CONF"

    FTP_CONF=$(grep -o '"ftp_port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$FTP_CONF" ] && [ "$FTP_CONF" -gt 0 ] && FTP_PORT="$FTP_CONF"

    ALIST_CONF=$(grep -o '"alist_port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$ALIST_CONF" ] && [ "$ALIST_CONF" -gt 0 ] && ALIST_PORT="$ALIST_CONF"
fi

# 3. 清理旧实例，避免端口冲突
pkill -TERM -f "$MODDIR/server/nas_server" 2>/dev/null
sleep 1
pkill -9 -f "$MODDIR/server/nas_server" 2>/dev/null

# 4. 放行 Web / FTP (含 20000:20050 被动端口段) / WebDAV / 文件闪传 / 组网虚拟网卡
iptables -I INPUT -p tcp --dport "$FTP_PORT" -j ACCEPT 2>/dev/null
iptables -I INPUT -p tcp --dport 20000:20050 -j ACCEPT 2>/dev/null
iptables -I INPUT -p tcp --dport "$PORT" -j ACCEPT 2>/dev/null
iptables -I INPUT -p tcp --dport "$ALIST_PORT" -j ACCEPT 2>/dev/null
iptables -I INPUT -p tcp --dport 2333 -j ACCEPT 2>/dev/null
iptables -I INPUT -i tun+ -j ACCEPT 2>/dev/null
iptables -I INPUT -i starvpn+ -j ACCEPT 2>/dev/null
iptables -I INPUT -i edge+ -j ACCEPT 2>/dev/null
iptables -I INPUT -i tailscale+ -j ACCEPT 2>/dev/null
ip6tables -I INPUT -p tcp --dport "$FTP_PORT" -j ACCEPT 2>/dev/null

# 5. 启动 Rust 原生单二进制守护进程
start_daemon() {
    if [ -x "$MODDIR/server/nas_server" ]; then
        nohup "$MODDIR/server/nas_server" --config "$MODDIR/config/config.json" >> "$LOG_FILE" 2>&1 &
        log "Rust 守护核心已启动 (Web: $PORT, FTP: $FTP_PORT, PASV: 20000-20050)"
        return 0
    fi
    log "【错误】未找到可执行文件: $MODDIR/server/nas_server"
    return 1
}

start_daemon

# 6. 极低开销看门狗（每 60 秒巡检一次）
(
    while true; do
        sleep 60
        if [ -x "$MODDIR/server/nas_server" ]; then
            if ! pgrep -f "$MODDIR/server/nas_server" >/dev/null 2>&1; then
                log "检测到守护进程退出，正在自动拉起..."
                start_daemon
            fi
        fi
    done
) &
