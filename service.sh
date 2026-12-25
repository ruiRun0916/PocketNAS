#!/system/bin/sh
# PocketNAS Pro v4.4.0 (Rust Zero-GC Edition) — Daemon Launcher & Zero-Polling Supervisor

MODDIR=${0%/*}
[ -d "$MODDIR" ] || MODDIR="/data/adb/modules/pocket_nas"

MOD_VER=$(grep '^version=' "$MODDIR/module.prop" 2>/dev/null | cut -d'=' -f2)
[ -z "$MOD_VER" ] && MOD_VER="v4.4.0"

# 1. 等待系统开机完成
until [ "$(getprop sys.boot_completed)" = "1" ]; do
    sleep 3
done
sleep 2

# 2. 初始化目录与日志轮转
mkdir -p "$MODDIR/logs" "$MODDIR/data" 2>/dev/null
LOG_FILE="$MODDIR/logs/service.log"
WATCHDOG_PID_FILE="$MODDIR/data/watchdog.pid"

log() {
    local ts
    ts=$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo "0000-00-00 00:00:00")
    echo "[$ts] $1" >> "$LOG_FILE" 2>/dev/null
    if [ -f "$LOG_FILE" ]; then
        local sz
        sz=$(wc -c < "$LOG_FILE" 2>/dev/null || echo 0)
        if [ "$sz" -gt 262144 ]; then
            tail -n 120 "$LOG_FILE" > "${LOG_FILE}.tmp" 2>/dev/null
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
FTP_PASV_MIN=20000
FTP_PASV_MAX=20050
ALIST_PORT=5244
if [ -f "$MODDIR/config/config.json" ]; then
    PORT_CONF=$(grep -o '"port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$PORT_CONF" ] && [ "$PORT_CONF" -gt 0 ] && PORT="$PORT_CONF"

    FTP_CONF=$(grep -o '"ftp_port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$FTP_CONF" ] && [ "$FTP_CONF" -gt 0 ] && FTP_PORT="$FTP_CONF"

    PASV_MIN_CONF=$(grep -o '"ftp_pasv_min"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$PASV_MIN_CONF" ] && [ "$PASV_MIN_CONF" -gt 0 ] && FTP_PASV_MIN="$PASV_MIN_CONF"

    PASV_MAX_CONF=$(grep -o '"ftp_pasv_max"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$PASV_MAX_CONF" ] && [ "$PASV_MAX_CONF" -ge "$FTP_PASV_MIN" ] && FTP_PASV_MAX="$PASV_MAX_CONF"

    ALIST_CONF=$(grep -o '"alist_port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$ALIST_CONF" ] && [ "$ALIST_CONF" -gt 0 ] && ALIST_PORT="$ALIST_CONF"
fi

# 3. 清理旧的看门狗与守护实例，避免重复拉起或端口冲突
if [ -f "$WATCHDOG_PID_FILE" ]; then
    OLD_WD=$(cat "$WATCHDOG_PID_FILE" 2>/dev/null)
    if [ -n "$OLD_WD" ] && [ "$OLD_WD" != "$$" ]; then
        kill "$OLD_WD" 2>/dev/null
    fi
fi
pkill -TERM -f "$MODDIR/server/nas_server" 2>/dev/null
sleep 1
pkill -9 -f "$MODDIR/server/nas_server" 2>/dev/null

# 4. 幂等放行 IPv4/IPv6 端口与组网虚拟网卡（iptables -C 去重，避免重复叠加规则）
add_ipt() {
    iptables -C "$@" 2>/dev/null || iptables -I "$@" 2>/dev/null
}
add_ip6t() {
    ip6tables -C "$@" 2>/dev/null || ip6tables -I "$@" 2>/dev/null
}

add_ipt INPUT -p tcp --dport "$PORT" -j ACCEPT
add_ipt INPUT -p tcp --dport "$FTP_PORT" -j ACCEPT
add_ipt INPUT -p tcp --dport "${FTP_PASV_MIN}:${FTP_PASV_MAX}" -j ACCEPT
add_ipt INPUT -p tcp --dport "$ALIST_PORT" -j ACCEPT
add_ipt INPUT -p tcp --dport 2333 -j ACCEPT
add_ipt INPUT -i tun+ -j ACCEPT
add_ipt INPUT -i starvpn+ -j ACCEPT
add_ipt INPUT -i edge+ -j ACCEPT
add_ipt INPUT -i tailscale+ -j ACCEPT

add_ip6t INPUT -p tcp --dport "$PORT" -j ACCEPT
add_ip6t INPUT -p tcp --dport "$FTP_PORT" -j ACCEPT
add_ip6t INPUT -p tcp --dport "${FTP_PASV_MIN}:${FTP_PASV_MAX}" -j ACCEPT
add_ip6t INPUT -p tcp --dport "$ALIST_PORT" -j ACCEPT
add_ip6t INPUT -p tcp --dport 2333 -j ACCEPT

# 5. 零轮询常驻监管循环（内核 wait 阻塞，0% 巡检开销；退出后 2 秒内拉起，异常崩溃自动退避）
(
    echo $$ > "$WATCHDOG_PID_FILE"
    FAST_FAILS=0
    while true; do
        if [ ! -x "$MODDIR/server/nas_server" ]; then
            log "【错误】未找到可执行文件: $MODDIR/server/nas_server"
            sleep 30
            continue
        fi
        START_TS=$(date +%s 2>/dev/null || echo 0)
        log "Rust 守护核心已启动 (Web: $PORT, FTP: $FTP_PORT, PASV: ${FTP_PASV_MIN}-${FTP_PASV_MAX})"
        "$MODDIR/server/nas_server" --config "$MODDIR/config/config.json" >> "$LOG_FILE" 2>&1
        EXIT_CODE=$?
        END_TS=$(date +%s 2>/dev/null || echo 0)
        ELAPSED=$((END_TS - START_TS))
        if [ "$ELAPSED" -lt 10 ]; then
            FAST_FAILS=$((FAST_FAILS + 1))
        else
            FAST_FAILS=0
        fi
        if [ "$FAST_FAILS" -ge 5 ]; then
            log "守护进程连续快速退出 (code=$EXIT_CODE)，退避 15 秒后重试..."
            sleep 15
            FAST_FAILS=0
        else
            log "守护进程退出 (code=$EXIT_CODE)，2 秒后自动拉起..."
            sleep 2
        fi
    done
) </dev/null >/dev/null 2>&1 &
