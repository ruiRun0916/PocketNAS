#!/system/bin/sh
MOD_VER=$(grep '^version=' "$MODPATH/module.prop" 2>/dev/null | cut -d'=' -f2)
[ -z "$MOD_VER" ] && MOD_VER="v3.4.1"

ui_print "****************************************"
ui_print "  口袋 NAS · PocketNAS Pro ${MOD_VER}  "
ui_print "  现代五栏界面 & 星空组网远程互联       "
ui_print "  Author: ruiRun0916                    "
ui_print "****************************************"
ui_print "- 正在安装 PocketNAS Pro ${MOD_VER}..."

# 递归设置标准权限
set_perm_recursive $MODPATH 0 0 0755 0644
set_perm $MODPATH/service.sh 0 0 0755
set_perm $MODPATH/action.sh 0 0 0755
set_perm_recursive $MODPATH/scripts 0 0 0755 0755
set_perm_recursive $MODPATH/server 0 0 0755 0755
[ -f "$MODPATH/server/nas_server" ] && set_perm $MODPATH/server/nas_server 0 0 0755

ui_print "- 模块安装完成！"
if [ -f "$MODPATH/server/nas_server" ] && [ -x "$MODPATH/server/nas_server" ]; then
    ui_print "- 已检测到 Go 守护核心 (server/nas_server)，将以低功耗单进程模式运行！"
fi
ui_print "- 顶部/底部五栏导航：概览 / AList / 文件闪传 / 远程互联 / 设置"
ui_print "- 内置星空组网 (StarVPN) 与 Tailscale 支持，自动识别虚拟网卡 IP"
ui_print "- FTP (端口: 2121) 与 WebDAV (端口: 5244/dav) 已就绪"
ui_print "- 浏览器访问: http://[手机IP]:8080"
