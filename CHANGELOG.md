# 📦 PocketNAS Pro v4.0.0 Release Notes (Rust Zero-GC Edition)

> **版本**：`v4.0.0` (versionCode: `400`)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)  
> **核心架构**：Rust 2024 零 GC 异步单二进制 · 前端资产编译内嵌 · 自适应深度休眠采集

---

### 🦀 1. 后端全面使用 Rust 重写（极致轻量与高性能）
* **零 GC 异步核心 (`tokio` + `axum 0.8`)**：
  * 移除原 Go 运行时与 GC 开销，采用 `opt-level = "z"` + `LTO = "fat"` + `strip` 极致体积编译，单二进制集成 HTTP 控制台、硬件遥测、服务监控、存储扫描与安全 FTP。
* **自适应低功耗遥测引擎 (Adaptive Eco Polling)**：
  * 浏览器活跃查看时按 2 秒实时采样；无前端访问超过 30 秒自动切入 **Deep Eco Sleep（60 秒深度休眠）**，收到新请求瞬间通过 `Notify` 唤醒，熄屏待机几乎零 CPU 唤醒。
  * 启动时单次探测并缓存 `thermal_zone` 与 `power_supply` sysfs 路径，彻底消除周期性无效文件遍历。
* **零堆分配静态 SoC 数据库**：
  * 完整保留 90 款多厂商 SoC 规格与 31 项 ARM MIDR 核心解码表，全部编译进 `.rodata` 只读数据段，零启动分配开销。

---

### 🐛 2. 彻底修复 v3.4.1 遗留缺陷
* **修复 CPU 核心簇详情不显示问题**：统一后端 `DetectedCluster` 的 `role`、`microarch`、`max_freq_ghz`、`usage_percent` 字段与前端渲染契约。
* **修复 VPN / 组网流量重复计算问题**：物理网卡 (`wlan0`/`eth0`) 与虚拟隧道网卡 (`starvpn`/`tun`/`tailscale`) 分离采集，不再出现网速与累计流量翻倍。
* **加固异步 FTP 服务**：
  * 被动模式 (`PASV`/`EPSV`) 绑定固定端口池 `20000-20050`，与 `service.sh` iptables 规则严格一致；
  * 补齐 `REST` 断点续传指令与可选账号密码认证 (`ftp_auth`)；
  * 会话结束通过 RAII 自动回收监听句柄，杜绝文件描述符泄漏。
* **真实传感器汇报**：真实读取 SELinux 状态、CPU Governor、默认网关与 MTU；无电池传感器时如实显示 `--`，不再伪造假容量/假功耗数据。

---

### 🎨 3. 前端模块化重构与单二进制内嵌
* **前端资产编译内嵌 (`rust-embed`)**：消除原 `web/` 与 `server/web/` 双份拷贝，运行期零磁盘 I/O（同时支持 `--web-dir` 热覆盖调试）。
* **零构建 ES Modules 拆分**：将原 1,277 行单文件 `app.js` 拆分为 `main.js`、`state.js`、`render.js`、`charts.js`、`speedtest.js`、`utils.js`。
* **离线极速与安全加固**：移除外部 Google Fonts CDN 依赖，局域网离线秒开；全面采用 `escapeHtml` + 事件委托，消除 XSS 隐患；远程互联卡片加入脏检查，解决 2 秒轮询重绘闪烁问题。
