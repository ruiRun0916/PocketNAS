# 口袋 NAS · PocketNAS Pro

<p align="center">
  <img src="https://img.shields.io/badge/Release-v4.4.0-blue?style=flat-square" alt="Version" />
  <img src="https://img.shields.io/badge/Rust-2024%20Edition-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Architecture-ARM64%20Zero--GC-green?style=flat-square" alt="Architecture" />
  <img src="https://img.shields.io/badge/Root-KernelSU%20%7C%20Magisk%20%7C%20APatch-blueviolet?style=flat-square" alt="Root" />
  <img src="https://img.shields.io/badge/Android-9%20~%2016%20(API%2028%2B)-orange?style=flat-square" alt="Android" />
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License" />
</p>

> **PocketNAS Pro** 是一个专为 Root Android 设备（KernelSU / Magisk / APatch）打造的**极简低功耗私人 NAS 与全景硬件监控中枢**。  
> **v4.0.0 起全面使用 Rust 零 GC 异步架构重写**，将闲置 Android 手机/平板转变为极低功耗、免运维、开箱即用的 24/7 局域网与异地私有云平台。

---

## 🤝 配套推荐项目（请优先配合使用）

PocketNAS Pro 定位为轻量级 NAS 控制中枢与原生 FTP/监控守护核心，推荐与以下优秀项目协同使用以获得完整生态体验：

1. **[AListLite](https://github.com/LeoHaoVIP/AListLiteAndroid)** — 在 Android 上一键启动 **[OpenList](https://github.com/OpenListTeam/OpenList)** 服务  
   > **核心配合组件**：支持服务一键启动、状态栏磁贴、后台常驻、开机自启与高级配置。无需安装 Termux，即可在 Android 手机/电视上直接提供 AList 网页文件管理与 **WebDAV (`:5244/dav`)** 挂载服务。
2. **[文件闪传 (FastSend)](https://www.xiaolifaa.com/)** — 局域网网页直连相册与文件互传  
   > 界面简洁，打开 `http://[手机IP]:2333` 即可在浏览器中分类查看手机相册、视频、文档并进行双向高速互传。
3. **[星空组网 (StarVPN)](https://www.starvpn.cn/)** / **[Tailscale](https://tailscale.com/)** — 异地虚拟局域网远程互联  
   > 在手机端安装登录后，PocketNAS Pro 会自动嗅探 `192.168.188.x`（星空组网）或 `100.x.y.z`（Tailscale）虚拟网卡 IP，一键生成所有服务的远程访问链接。
4. **多系统工具箱** — 按需开启原生 SMB 共享  
   > 如需原生 Windows 网络邻居 SMB 共享，可通过多系统工具箱单独开启 SMB 服务，并在 PocketNAS 控制台「设置」页中勾选显示 SMB 卡片。

---

## ⚡ v4.0.0 Rust 重写核心亮点

### 1. 🦀 Rust Zero-GC 极简原生守护架构
* **零 GC · 超低内存**：基于 `tokio` + `axum 0.8` 异步引擎构建，采用 `opt-level = "z"` + `LTO = "fat"` + `strip` 编译，无垃圾回收停顿与后台运行时膨胀。
* **前端资产编译内嵌 (`rust-embed`)**：HTML / CSS / 模块化 ES Modules 直接编译进单一 `nas_server` 二进制，运行期**零磁盘 I/O**，离线局域网毫秒级响应（无任何外部 CDN 字体阻塞）。
* **自适应深度休眠遥测 (Adaptive Eco Polling)**：有浏览器访问时 2 秒实时采样；无客户端访问超过 30 秒自动进入 **Deep Eco Sleep（60 秒极低频休眠）**，收到新请求瞬间唤醒，最大限度降低熄屏待机功耗。

### 2. 🔋 真实电池健康度与 Wh 能量管理
* 启动时单次探测并缓存 `power_supply` BMS 节点，准确读取设计容量、实际满充容量与循环次数，以 **Wh** 与 **mAh** 双单位呈现。
* 放电时基于滑动平均功耗动态估算 `≈ X小时 Y分` 续航；充电时自动切换为实时充电功率提示；无传感器设备如实显示 `--`，绝不伪造假数据。

### 3. 🧠 全系 SoC 静态数据库与核心簇实时拓扑
* 内置 90 款多厂商 SoC（高通骁龙、联发科天玑、Google Tensor、三星 Exynos、紫光展锐、瑞芯微）规格与 31 项 ARM MIDR 核心解码表，全部存放于只读 `.rodata` 段（零堆分配）。
* 结合 `/proc/cpuinfo` 与 `/sys/devices/system/cpu/` 动态识别大/中/小核拓扑簇、主频与各核组实时负载。

### 4. 🔒 加固异步原生 FTP 服务 (`:2121`) 与控制台访问锁
* **Web 可视化认证热更新**：在控制台「设置」页一键开关 FTP 账号密码认证与 **只读模式**，保存后立即热生效（免重启），配置接口全程脱敏不回传明文密码。
* **安全防误删与可控被动端口**：`RMD` 严格限制仅删除空目录（杜绝递归误删整盘）；被动端口固定在 `20000-20050`，与 `service.sh` iptables 规则严格一致；完整支持 `REST` 断点续传与软链接逃逸防护。
* **控制台可选访问密码**：支持一键为 Web 面板开启密码锁，防止局域网/组网他人误操作。

### 5. 🔋 手机 NAS 专属：智能防鼓包充电保护 & 工业级极简 UI
* **智能充电阈值守护**：针对 24/7 插电闲置手机，自动探测内核充电控制节点（`charging_enabled` / `input_suspend` / `store_mode`），按自定义阈值（如 80% 停充 / 50% 恢复）保护电池健康。
* **工业级极简控制台 UI**：参考 [Beszel](https://github.com/henrygd/beszel)、[Cockpit](https://github.com/cockpit-project/cockpit) 与 [Komodo](https://github.com/moghtech/komodo) 的设计语言，采用中性 Zinc 灰黑/白极简配色、`1px` 细线布局与等宽数字，内置局域网剪贴板与在线运行日志。

---

## 🌐 全生态多设备联动架构

```text
                              ┌────────────────────────┐
                              │  PocketNAS Pro (Rust)  │
                              │  /data/media/0 (存储)   │
                              └───────────┬────────────┘
                                          │
        ┌───────────────────┬─────────────┼───────────────────┬───────────────────┐
        │ WebDAV (:5244/dav)│             │ FTP (:2121)       │ WebUI (:8080)     │ 文件闪传 (:2333)
        ▼                   ▼             ▼                   ▼                   ▼
┌───────────────┐   ┌───────────────┐   ┌───────────────┐   ┌───────────────┐   ┌───────────────┐
│   Mac 访达    │   │  Windows PC   │   │  Android手机  │   │  浏览器控制台  │   │ 局域网相册互传 │
│  (Cmd + K 挂载)│   │ (映射网络驱动器)│   │ (MT管理器/ES)  │   │ (监控/测速/配置)│   │  (免装客户端)  │
└───────────────┘   └───────────────┘   └───────────────┘   └───────────────┘   └───────────────┘
        │                   │
        ▼                   ▼
┌───────────────────────────────────┐
│     智能电视 / 电视盒子 / 平板    │
│  (Kodi / 影视仓 / Infuse / nPlayer) │
│      局域网 / 异地高码率直连播放    │
└───────────────────────────────────┘
```

---

## 📊 架构演进对比

| 指标 | 旧版 Shell 轮询 | v3.4.1 (Go 原生) | v4.0.0 (Rust Zero-GC) |
| :--- | :--- | :--- | :--- |
| **运行机制** | 高频 Fork 子进程 | Go 运行时 + 1s 固定轮询 | **Rust 零 GC + 自适应深度休眠** |
| **ARM64 二进制体积** | 多脚本 + BusyBox | 6.2 MB（不含前端） | **1.3 MB（已完整内嵌前端 + 90 款 SoC 库，缩减 79%）** |
| **实测常驻内存 (RSS)** | 波动较大 | ~ 15 - 20 MB | **~ 5.8 MB（无 GC 堆膨胀）** |
| **静态前端交付** | 磁盘文件 + 外部字体 CDN | 磁盘双份拷贝 + 外部字体 CDN | **单二进制内嵌 (`rust-embed`) · 零磁盘 I/O · 纯离线秒开** |
| **FTP 被动模式** | BusyBox `ftpd` | 随机端口 `:0`（易被防火墙拦截） | **固定端口池 `20000-20050` + `REST` 续传 + 可选鉴权** |
| **VPN 流量统计** | 仅 `wlan0` | 物理+虚拟网卡叠加（易翻倍） | **物理网卡独立精确采集** |

---

## 📥 安装与使用指南

### 1. 刷入模块（提供 Lite / Full 双版本任选）
前往 [GitHub Releases](https://github.com/ruiRun0916/PocketNAS/releases/latest) 按需下载对应安装包：

| 版本 | 文件名 | 特点与适用人群 |
| :--- | :--- | :--- |
| **Lite 极简版（推荐）** | `PocketNAS-Pro-v4.2.0-Lite.zip` (~680 KB) | 极致轻量；控制台支持**一键在线下载/升级内置 OpenList**，也完美兼容已安装的 AListLite |
| **Full 全量离线版** | `PocketNAS-Pro-v4.2.0-Full.zip` (~56 MB) | 预置官方最新 OpenList ARM64 内核，刷入重启即开机自动拉起 `:5244`，离线开箱即用 |

在 **KernelSU / Magisk / APatch** 管理器中刷入对应 `.zip` 并重启手机即可。OpenList 配置与数据库持久化保存在 `/data/adb/pocket_nas_data/openlist`，升级模块不丢失数据。

### 2. 快速进入控制台
* 在管理器模块列表中点击 **「执行 / Action」**：自动复制 WebDAV 链接（优先识别星空组网 IP）并拉起浏览器打开控制台；
* 或在局域网任意设备浏览器访问：`http://[手机局域网IP]:8080`。

### 3. 服务端口一览

| 服务 | 默认端口 | 访问地址 | 备注 |
| :--- | :---: | :--- | :--- |
| **PocketNAS Web 控制台** | `8080` | `http://[IP]:8080` | 内置概览 / AList / 文件闪传 / 互联 / 设置 |
| **原生安全 FTP** | `2121` | `ftp://[IP]:2121` | 被动数据端口 `20000-20050`，支持可选鉴权 |
| **AList / OpenList 网页** | `5244` | `http://[IP]:5244` | 需配合 [AListLite](https://github.com/LeoHaoVIP/AListLiteAndroid) 启动 |
| **WebDAV 磁盘挂载** | `5244` | `http://[IP]:5244/dav` | 供 Mac 访达 / Windows / Kodi / Infuse 挂载 |
| **文件闪传 (FastSend)** | `2333` | `http://[IP]:2333` | 需配合 [文件闪传](https://www.xiaolifaa.com/) 客户端启动 |

---

## 🛠️ 本地构建与交叉编译

需要 **Rust 1.85+ (2024 Edition)**、target `aarch64-linux-android` 与 **Android NDK (API 28+)**：

```bash
# 运行单元测试
make test

# 交叉编译 Android ARM64 极致精简二进制 (server/nas_server)
make build-android

# 一键打包可刷入的 KernelSU / Magisk / APatch Zip 模块
make package
```

---

## 🔗 引用项目与生态链接汇总

以下为本项目文档与控制台中引用的全部生态项目及官方链接：

| 项目 / 服务 | 用途说明 | 链接 |
| :--- | :--- | :--- |
| **AListLite (Android)** | Android 一键启动 AList/OpenList 与 WebDAV 服务 | https://github.com/LeoHaoVIP/AListLiteAndroid |
| **OpenList** | AList 社区开源继任分支（多网盘聚合与 WebDAV） | https://github.com/OpenListTeam/OpenList |
| **文件闪传 (FastSend)** | 局域网网页直连浏览手机相册与双向文件互传 | https://www.xiaolifaa.com/ |
| **星空组网 (StarVPN)** | 异地虚拟局域网组网工具（官网 / 后台 / 文档） | [官网](https://www.starvpn.cn/) · [管理后台](https://www.starvpn.cn/user/login.html) · [文档](https://doc.starvpn.cn/) |
| **Tailscale** | 基于 WireGuard 的零配置异地 Mesh 组网 | [官网](https://tailscale.com/) · [控制台](https://login.tailscale.com/admin/machines) |
| **PocketNAS Pro** | 本项目 GitHub 仓库 | https://github.com/ruiRun0916/PocketNAS |

---

## 📄 开源协议

本项目基于 [MIT License](LICENSE) 协议开源。
