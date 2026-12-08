#!/system/bin/sh
MOD_VER=$(grep '^version=' "$MODPATH/module.prop" 2>/dev/null | cut -d'=' -f2)
[ -z "$MOD_VER" ] && MOD_VER="v4.0.0"

ui_print "****************************************"
ui_print "  口袋 NAS · PocketNAS Pro ${MOD_VER}   "
ui_print "  Rust 零 GC 极简原生守护架构            "
ui_print "  Author: ruiRun0916                    "
ui_print "****************************************"
ui_print "- 正在安装 PocketNAS Pro ${MOD_VER}..."

set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm "$MODPATH/action.sh" 0 0 0755
[ -f "$MODPATH/server/nas_server" ] && set_perm "$MODPATH/server/nas_server" 0 0 0755

ui_print "- 模块安装完成！"
if [ -x "$MODPATH/server/nas_server" ]; then
    ui_print "- 已就绪: Rust ARM64 单二进制核心 (前端资产已内嵌，零磁盘 I/O)"
fi
ui_print "- 导航栏: 概览 / AList / 文件闪传 / 远程互联 / 设置"
ui_print "- 服务端口: Web (8080) | FTP (2121, PASV 20000-20050) | WebDAV (5244/dav)"
ui_print "- 浏览器访问: http://[手机IP]:8080"
