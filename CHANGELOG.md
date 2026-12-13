# 📦 PocketNAS Pro v4.2.0 Release Notes (Lite & Full Dual Edition)

> **版本**：`v4.2.0` (versionCode: `420`)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)  
> **发行双版本**：**Lite 极简在线版**（~680 KB） & **Full 离线全量版**（内置最新 OpenList v4.2.10 ARM64）

---

### 🚀 1. 双版本发行体系：内置 OpenList (AList) 生命周期托管
* **Full 离线全量版 (`PocketNAS-Pro-v4.2.0-Full.zip`)**：
  * 预置官方 `OpenList` (`openlist-android-arm64`) 二进制于 `bin/openlist`，刷入重启后由 Rust 核心**自动开机拉起**，彻底告别 Android 后台杀进程，断网环境亦可开箱即用；
* **Lite 极简在线版 (`PocketNAS-Pro-v4.2.0-Lite.zip`)**：
  * 保持 **~680 KB** 极致轻量化，在 Web 控制台「文件服务」页新增 **「内置 OpenList (AList) 引擎托管」** 面板：
    * 支持填入可选 GitHub 镜像加速前缀（如 `https://gh-proxy.com/`）**一键在线下载 / 升级**官方最新 OpenList ARM64；
    * 支持网页一键 **启动 / 停止 / 重启 / 开关开机自启 / 重置 admin 密码**；
* **智能防冲突与数据持久化**：
  * 自动探测 `:5244` 端口，若检测到外部 **AListLite** App 已运行则自动兼容不抢端口；
  * OpenList 数据目录独立存放于 `/data/adb/pocket_nas_data/openlist`，后续刷机升级 PocketNAS 模块**不会丢失网盘挂载与账号配置**。

---

### ☁️ 2. 新增 GitHub Actions 云端自动编译与双版本发布
* 新增 `.github/workflows/release.yml`：云端自动执行 `cargo test`、Android NDK ARM64 交叉编译，并自动拉取最新 OpenList 一键产出 `Lite` 与 `Full` 双版本刷机包。
