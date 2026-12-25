#!/system/bin/sh
MOD_VER=$(grep '^version=' "$MODPATH/module.prop" 2>/dev/null | cut -d'=' -f2)
[ -z "$MOD_VER" ] && MOD_VER="v4.4.0"

ui_print "****************************************"
ui_print "  口袋 NAS · PocketNAS Pro ${MOD_VER}   "
ui_print "  Rust 零 GC 极简原生守护架构            "
ui_print "  Author: ruiRun0916                    "
ui_print "****************************************"
ui_print "- 正在安装 PocketNAS Pro ${MOD_VER}..."

# 升级安装时自动保留用户的 config.json 与 services.json，避免 OTA 覆盖配置与密码
OLD_MOD="/data/adb/modules/pocket_nas"
if [ -d "$OLD_MOD/config" ]; then
    mkdir -p "$MODPATH/config"
    if [ -s "$OLD_MOD/config/config.json" ]; then
        cp -af "$OLD_MOD/config/config.json" "$MODPATH/config/config.json"
        ui_print "- 已自动保留原有用户配置 (config/config.json)"
    fi
    if [ -s "$OLD_MOD/config/services.json" ]; then
        cp -af "$OLD_MOD/config/services.json" "$MODPATH/config/services.json"
        ui_print "- 已自动保留自定义服务列表 (config/services.json)"
    fi
fi

set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm "$MODPATH/action.sh" 0 0 0755
[ -f "$MODPATH/config/config.json" ] && set_perm "$MODPATH/config/config.json" 0 0 0600
[ -f "$MODPATH/server/nas_server" ] && set_perm "$MODPATH/server/nas_server" 0 0 0755
[ -f "$MODPATH/bin/openlist" ] && set_perm "$MODPATH/bin/openlist" 0 0 0755

ui_print "- 模块安装完成！"
if [ -x "$MODPATH/server/nas_server" ]; then
    ui_print "- 已就绪: Rust ARM64 单二进制核心 (前端资产已内嵌，零磁盘 I/O)"
fi
if [ -x "$MODPATH/bin/openlist" ]; then
    ui_print "- 版本类型: Full 全量离线版（已内置 OpenList 内核，开机自动拉起 :5244）"
else
    ui_print "- 版本类型: Lite 极简版（可在控制台一键下载/升级内置 OpenList，或兼容 AListLite）"
fi
ui_print "- 导航栏: 概览 / 文件与网盘 / 文件闪传 / 远程互联 / 设置"
ui_print "- 服务端口: Web (8080) | FTP (2121, PASV 20000-20050) | WebDAV (5244/dav)"
ui_print "- 浏览器访问: http://[手机IP]:8080"
