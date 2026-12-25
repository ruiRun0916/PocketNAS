#!/system/bin/sh
# PocketNAS Pro — KernelSU / Magisk / APatch Action Script

MODDIR="/data/adb/modules/pocket_nas"
[ -d "$MODDIR" ] || MODDIR="$(cd "$(dirname "$0")" 2>/dev/null && pwd)"

MOD_VER=$(grep '^version=' "$MODDIR/module.prop" 2>/dev/null | cut -d'=' -f2)
[ -z "$MOD_VER" ] && MOD_VER="v4.0.0"

PORT=8080
ALIST_PORT=5244

if [ -f "$MODDIR/config/config.json" ]; then
    PORT_CONF=$(grep -o '"port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$PORT_CONF" ] && [ "$PORT_CONF" -gt 0 ] && PORT="$PORT_CONF"

    ALIST_CONF=$(grep -o '"alist_port"[^:]*:[^,]*' "$MODDIR/config/config.json" | head -n1 | tr -dc '0-9')
    [ -n "$ALIST_CONF" ] && [ "$ALIST_CONF" -gt 0 ] && ALIST_PORT="$ALIST_CONF"
fi

# 1. 获取局域网 Wi-Fi / 有线网卡 IP
IP=$(ip -4 addr show wlan0 2>/dev/null | grep -o 'inet [0-9.]*' | cut -d' ' -f2 | head -n1)
[ -z "$IP" ] && IP=$(ip -4 addr show eth0 2>/dev/null | grep -o 'inet [0-9.]*' | cut -d' ' -f2 | head -n1)
if [ -z "$IP" ]; then
    IP=$(ip -4 addr show 2>/dev/null | grep -o 'inet [0-9.]*' | grep -vE '127\.|192\.168\.188\.|198\.1[89]\.|172\.19\.0\.1|172\.16\.0\.2|169\.254\.' | cut -d' ' -f2 | head -n1)
fi
[ -z "$IP" ] && IP="127.0.0.1"

# 2. 检测星空组网 (StarVPN) 虚拟 IP
STAR_IP=$(ip -4 addr show 2>/dev/null | grep -o 'inet 192\.168\.188\.[0-9]*' | cut -d' ' -f2 | head -n1)

WEBDAV_URL="http://${IP}:${ALIST_PORT}/dav"
NOTIFY_MSG="局域网 WebDAV: ${WEBDAV_URL}"
if [ -n "$STAR_IP" ]; then
    WEBDAV_URL="http://${STAR_IP}:${ALIST_PORT}/dav"
    NOTIFY_MSG="星空组网已连接 (${STAR_IP}) · 远程 WebDAV 已复制: ${WEBDAV_URL}"
fi

# 3. 复制至 Android 剪贴板
cmd clipboard set text "$WEBDAV_URL" >/dev/null 2>&1 || \
service call clipboard 2 i32 1 i32 0 s16 "$WEBDAV_URL" >/dev/null 2>&1 || \
am broadcast -a clipper.set -e text "$WEBDAV_URL" >/dev/null 2>&1

# 4. 弹出系统通知
cmd notification post -S bigtext -t "PocketNAS Pro ${MOD_VER}" "PocketNAS" "$NOTIFY_MSG" >/dev/null 2>&1

# 5. 在手机浏览器打开控制台
am start -a android.intent.action.VIEW -d "http://${IP}:${PORT}" >/dev/null 2>&1 || \
am start -a android.intent.action.VIEW -d "http://127.0.0.1:${PORT}" >/dev/null 2>&1
