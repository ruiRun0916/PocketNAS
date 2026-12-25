# 📦 PocketNAS Pro v4.4.0 Release Notes (正式版 · 全链路审计与自主迭代)

> **版本**：`v4.4.0` (versionCode: `440` · 正式版 · Lite & Full 双版本)  
> **适用平台**：Android 9+ / API 28+ (KernelSU / Magisk / APatch)  
> **核心升级**：OTA 升级配置无损保留 · 零依赖密码学与防爆破加固 · 高温+电量双保险停充 · HTTP Range 206 流式音视频预览与在线重命名 · 零轮询 2 秒守护看门狗 · 15+ 底层缺陷深度修复

---

### 🛡️ 1. OTA 无损升级与安全体系深度加固
* **修复 OTA 升级配置丢失隐患 (`customize.sh`)**：安装器在刷入新版本时自动检测并保留 `/data/adb/modules/pocket_nas/config/config.json` 与 `services.json`，并以 `0600` 权限保护配置文件；从 `v4.3.0` 升级至 `v4.4.0` 即可无损保留原有密码、书签与策略；
* **零依赖密码学加固 (`server/src/crypto.rs`)**：纯 Rust 实现 FIPS 180-4 SHA-256、`/dev/urandom` CSPRNG 192-bit 随机会话令牌、恒定时间比对与加盐 2048 轮哈希（`sha256$<salt>$<hash>`），启动时自动将旧版明文密码静默升级为哈希存储；
* **Web 控制台防暴力破解**：`/api/auth/login` 新增连续 5 次密码错误自动锁定 30 秒机制，活跃会话池封顶 64 条 FIFO 淘汰；
* **FTP 深度安全修复 (`server/src/ftp.rs`)**：封堵中间路径软链接逃逸（`safe_resolve_path` 逐级 `canonicalize` 最近祖先）、开启/修改 FTP 密码时通过代际计数器立即吊销已建立的旧匿名/旧密码会话、新增每连接登录失败限速与 10 分钟空闲超时；
* **前端链接 XSS 净化 & 下载镜像校验**：动态书签与服务链接引入 `safeHref()` 协议白名单拦截 `javascript:` 注入；OpenList 下载镜像前缀强制校验 `http://`/`https://` 并对 `curl`/`wget` 加 `--` 参数分隔。

### 🔧 2. Android 系统、网络与进程监控关键 Bug 修复
* **修复默认网关字节序反转 Bug (`telemetry.rs`)**：修复 `/proc/net/route` 在小端 Linux/ARM64 上将网关反向解析（如 `192.168.0.1` 显示为 `1.0.168.192`）的问题；
* **排除代理 TUN 误识别为星空组网**：过滤 Clash / Mihomo / Sing-box / AdGuard 等本地代理虚拟网卡段（`198.18.0.0/15`、`172.19.0.1`、`172.16.0.2`、`169.254.0.0/16`），防止误生成错误的远程连接地址；
* **零轮询 2 秒守护看门狗 (`service.sh`)**：以内核 `wait` 阻塞监管循环替代 60 秒 `pgrep` 轮询（0% 巡检开销），控制台点击「重启守护服务」2 秒内自动恢复（并内置连续崩溃 15 秒退避）；支持动态读取 `ftp_pasv_min/max` 并对 IPv4/IPv6 防火墙规则使用 `-C || -I` 幂等去重；
* **消除重启遗留孤儿进程 (`openlist.rs` & `api.rs`)**：OpenList 增加 PID 文件接管机制，PocketNAS 重启或收到 `SIGTERM` 时自动优雅停止 OpenList 并恢复充电节点，避免重启后残留进程被误识别为外部 AListLite；Full 版升级自动优先选择较新时间戳的二进制；
* **修复内置 OpenList 服务监控 & `/proc/stat` 解析 (`services.rs`)**：`alist`/`webdav` 默认匹配 `openlist,droid.alistlite`，修复含空格或括号进程名解析错误；
* **适配 Android Treble/GKI 设备型号识别 (`hardware/mod.rs`)**：补充 `/vendor/etc/build.prop`、`/product/etc/build.prop`、`/system_ext/etc/build.prop`、`/odm/` 及一次性 `getprop` 兜底；
* **修复停充状态误显示为「电池供电」(`battery.rs`)**：准确区分插电停充保护状态（`Not charging` -> `已停充 (插电)`）。

### ⚡ 3. 实用功能与体验升级
* **高温 + 电量双保险停充保护 (`charge_limit.rs`)**：新增电池高温自动停充（默认 `42°C` 停充 / `36°C` 降温复充）与系统充电守护漂移自动重纠，扩展支持小米、Pixel/LineageOS、一加/OPPO、三星、华为、摩托罗拉等常见内核节点并校验可写权限；
* **HTTP Range 206 视频流与页内快速预览 (`files.rs` & `web/js/files.js`)**：Web 文件快传完整支持 RFC 9110 `206 Partial Content` 拖动播放，新增图片/视频/音频/文本/PDF 页内灯箱预览弹窗及文件/文件夹在线重命名（`POST /api/files/rename`）；
* **FTP 协议兼容增强**：支持 `LIST -la /path` 参数剥离、标准 `NLST` 纯文件名输出、`MDTM` 时间戳查询，并自动隐藏上传临时文件 `.pnas_upload_*`；
* **配置安全备份与迁移 & 双源日志管理**：新增 `/api/config/export` 与 `/api/config/import`（自动剔除密码），「系统与日志」页支持切换查看/清空 PocketNAS 与 OpenList 运行日志（后端采用 64KB 尾部寻道避免大日志 OOM）；
* **PWA 桌面图标 & 前端细节修复**：新增 `manifest.webmanifest` 与极简矢量 `icon.svg`；修复 SSE 连接下点击手动刷新按钮无响应、`copyText` 未拦截 `[未配置...]` 占位符、删除全部书签重启复活、以及测速忽略上传 HTTP 状态码等 5 项前端缺陷；
* **工程质量零警告**：全仓库通过 `cargo clippy --all-targets -- -D warnings` 零警告检查与 19 项 Rust 单元测试，CI 流水线新增 Clippy 门禁，清理历史误提交压缩包。

---

## 前序正式版：v4.3.0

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
