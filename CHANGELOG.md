# 📦 PocketNAS Pro v4.3.0 Release Notes (正式版)

> **版本**：`v4.3.0` (versionCode: `432` · 正式版 · Lite & Full 双版本)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)  
> **核心升级**：管理器 OTA 在线更新推送 (`update.json`) · Axum 原生 SSE 实时流 · 零内存流式 Web 文件快传 · 纯前端 SVG 扫码直连 · Beszel/Linear/Vercel 级 UI 精雕

---

### 🔄 1. KernelSU / Magisk / APatch 原生在线更新推送 (`update.json`)
* **`module.prop` 接入 `updateJson`**：刷入 `v4.3.0` 后，后续每次 GitHub 发布正式版时，KernelSU / Magisk / APatch 管理器均可自动收到更新提示并一键在线更新；
* **CI 自动同步**：`.github/workflows/release.yml` 在发布正式版 Tag 时自动同步最新版本号、刷机包直链与更新日志至 `update.json`。

### 🔗 2. 控制台内置项目主页与生态原项目导航
* **设置页新增「关于 PocketNAS Pro 与生态原项目」卡片**：一键直达 PocketNAS GitHub 仓库与 Releases 更新页，并集中收录 **OpenList**、**AListLite (Android)**、**文件闪传 (FastSend)**、**星空组网 (StarVPN)** 与 **Tailscale** 的官网与 GitHub 地址；
* 桌面端侧边栏底部与 `⌘K` 命令面板同步新增 GitHub 快捷入口。

### ⚡ 3. Axum 原生 SSE 实时推送 + 零内存流式 Web 文件快传 + SVG 扫码直连
* **原生 SSE (`/api/events`)**：毫秒级实时推送遥测数据，后台标签页自动释放连接恢复 `60s Deep Eco Sleep`，弱网无缝降级 HTTP 轮询；
* **Web 文件快传**：免装客户端直连手机存储，支持流式上传/拖拽/实时进度条、文件名即时筛选、类型语义 SVG 图标、在线预览与安全删空目录；
* **纯前端 SVG 扫码直连**：零外部依赖离线生成二维码，覆盖顶栏、服务卡片、异地组网端点与书签。

### 🎨 4. Beszel / Linear / Vercel 级 UI 审美与交互升级
* **高精度平滑交互图表**：平滑贝塞尔曲线、动态 Y 轴刻度与鼠标/触屏十字准星悬浮读数；
* **全局 `⌘K` / `Ctrl+K` 命令面板** + `1`–`5` 数字键快速切页 + `Esc`/遮罩点击关闭弹窗；
* **动态语义健康阈值**：存储、CPU 负载、温度与电量按阈值自动切换状态色，深色卡片顶部 1px 内高光与磨砂吸顶顶栏。

---

## 前序测试版：v4.3.0-beta.2

> **版本**：`v4.3.0-beta.2` (versionCode: `431` · Prerelease · Lite & Full 双版本)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)  
> **审美参考**：深度借鉴 GitHub 开源标杆 **Beszel (`henrygd/beszel`)**、**Linear**、**Vercel Geist** 与 **shadcn/ui**，零外部依赖纯离线实现

---

### 🎨 1. 工业级审美与表面质感精雕
* **金属拉丝级暗色层级**：深色模式下卡片与快捷按钮新增 `1px` 顶部内高光（`inset 0 1px 0 rgba(255,255,255,0.035)`），顶栏采用 `saturate(140%) blur(10px)` 半透明磨砂吸顶，克制通透且零廉价发光渐变。
* **动态语义健康阈值**：存储空间（≥80% 警告 / ≥92% 危险）、CPU 负载（≥65% / ≥85%）、SoC 温度（≥55°C / ≥70°C）与电池电量（<30% / <15%）进度条与徽章自动随状态变色；在线状态点增加克制的 Vercel 风格呼吸脉冲环。
* **细腻微动效**：Tab 切换平滑淡入上移、弹窗弹簧微缩放进场、键盘焦点高对比度 Focus Ring。

### 📈 2. Beszel 级高精度实时图表升级 (`web/js/charts.js`)
* **平滑贝塞尔曲线 + 右对齐 Y 轴刻度**：告别锯齿折线，自动换算 `KB/s` / `MB/s` 纵轴标尺，实时末端数据点标记；
* **交互式十字准星悬浮提示**：桌面端鼠标悬停、移动端手指拖动图表即可实时读取任意历史采样点的精确 CPU 占用或下行/上行速率，窗口缩放与横竖屏旋转自动重绘。

### ⌨️ 3. Linear / Vercel 级全局命令面板与键盘流 (`web/js/command.js`)
* **`⌘K` / `Ctrl+K` 一键唤起命令面板**：模糊搜索快速切换页面、扫码直连、复制 WebDAV/FTP、切换深浅主题、触发测速/存储重扫，或直接跳转任意在线服务；
* **全键盘高效交互**：数字键 `1`–`5` 秒切五大标签页、`Esc` 或点击遮罩空白处关闭任意弹窗。

### 📂 4. Web 文件快传交互升级 (`web/js/files.js`)
* 新增 **当前目录文件名即时筛选框**（零网络请求毫秒级过滤）；
* 新增 **按文件类型语义着色的 1.5px 线框 SVG 图标**（文件夹 / 图片 / 视频 / 音频 / 压缩包 / 文档代码），点击整行目录区域即可直接进入。

---

## 前序测试版：v4.3.0-beta.1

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
