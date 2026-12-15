# 📦 PocketNAS Pro v4.3.0-beta.1 Release Notes (测试版)

> **版本**：`v4.3.0-beta.1` (versionCode: `430` · Prerelease · Lite & Full 双版本)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)  
> **核心升级**：Axum 原生 SSE 实时流 · 零内存流式 Web 文件快传 · 纯前端 SVG 扫码直连 · CI 自动区分测试版与 SHA256 校验

---

### ⚡ 1. Axum 原生 SSE 实时遥测推送 (`/api/events`)
* **告别高频 HTTP 轮询**：后端基于 `tokio::sync::broadcast` + 零额外依赖的 Axum SSE 流实时推送遥测快照，前端通过 `EventSource` 毫秒级同步。
* **深度休眠无缝联动**：浏览器切入后台（`visibilitychange`）时自动释放 SSE 连接，无活跃订阅超过 30 秒后设备自动回归 `60s Deep Eco Sleep`；弱网或代理环境自动无缝降级回 HTTP 轮询。

### 📂 2. 内置零内存流式 Web 文件快传（文件服务页）
* **免装客户端直连手机存储**：在「文件服务」页直接浏览目录、在线预览图片/文本/PDF/音视频、一键下载、新建目录与安全删除（仅允许删除单个文件或空目录，与 FTP `RMD` 同样防误删），并完全适配 v4.2.1 移动端卡片堆叠布局（零横向滚动）。
* **流式大文件上传与拖拽**：支持拖拽或多选文件上传，后端边收边落盘并原子重命名（零整文件内存缓冲，常驻 RSS 保持 ~6 MB），附带实时进度条。
* **严格路径沙箱**：全链路 `canonicalize` 路径越权与符号链接逃逸校验，自动受 Web 控制台访问密码保护。

### 📱 3. 零依赖纯前端 SVG 扫码直连
* **内置 ISO/IEC 18004 二维码引擎 (`web/js/qrcode.js`)**：无任何第三方库或外部 CDN 依赖，纯离线秒级生成高清矢量 SVG 二维码。
* **全场景一键扫码**：顶栏控制台、概览/文件服务卡片、星空组网 / Tailscale 远程端点与自定义书签均支持一键「扫码」，手机/平板/电视扫码即连。

### 🤖 4. CI/CD 发布流水线升级
* `.github/workflows/release.yml` 新增自动识别预发布标签（`-beta` / `-rc` 自动标记 GitHub Prerelease）、Rust 构建缓存加速与 `SHA256SUMS.txt` 校验文件发布。
* `Makefile` 自动兼容 macOS 与 Linux 宿主机 Android NDK 路径。

---

## 历史版本：v4.2.1 (Mobile-First UX Upgrade)

> **版本**：`v4.2.1` (versionCode: `421`)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)

---

### 📱 1. 手机移动端与交互逻辑深度重构（借鉴 Beszel / CasaOS / 1Panel）
* **彻底消灭手机端横向滚动表格**：
  * 将「概览」「文件服务」「远程互联」「设置」中的所有多列表格全面重构为 **响应式卡片堆叠列表（Card-Stack Pattern）**：桌面端保持紧凑高效行布局，手机端自动展开为全宽拇指友好操作卡片，点击地址条本身即可直接复制。
* **高频操作 1 秒直达**：
  * 「概览」页顶部新增 **2×2 快捷入口**（打开 AList / 复制 WebDAV / 复制 FTP / 文件闪传）；
  * 「文件服务」页倒置优化信息层级：**常用协议链接置顶**，内置 OpenList 引擎的「开机自启 / 镜像更新 / 重置密码」收进可折叠高级面板，不再霸占首屏。
* **设置页保存逻辑彻底清晰化**：
  * 将原本隐蔽的单一保存按钮拆分为 **每张卡片独立保存**（FTP 安全策略 / 智能充电保护 / Web 访问密码锁各司其职），开关操作即时反馈。
* **原生级移动端触控体验**：
  * 移动端按钮触控区统一放大至 `36px ~ 42px`，输入框字号 `16px` 防止 iOS/Android 浏览器聚焦缩放；
  * 移动端顶栏精简去噪，底栏支持 `env(safe-area-inset-bottom)` 全面屏安全区，切换 Tab 自动滚回顶部；
  * 弹窗在手机端自动变为底部抽屉（Bottom Sheet），并新增断网自动重连提示条。
