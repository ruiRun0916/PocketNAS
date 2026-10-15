// ==========================================================================
// PocketNAS Pro v3.4.1 — 现代五栏控制台 (概览 / AList / 文件闪传 / 远程互联 / 设置)
// 存储分类柱状图 · 实际电池容量与剩余时间估算 · 星空组网 (StarVPN) 融合 · SMB 按需开启
// ==========================================================================

let currentIP = (window.location.hostname && window.location.hostname !== "localhost") ? window.location.hostname : "10.120.181.238";
let detectedStarIP = "";
let detectedTsIP = "";
let alistUrl = "http://" + currentIP + ":5244";
let fsendUrl = "http://" + currentIP + ":2333";

const SEG_CLASS_MAPPING = {
  "video": "seg-vid",
  "image": "seg-img",
  "app": "seg-app",
  "doc": "seg-doc",
  "audio": "seg-aud",
  "archive": "seg-arch",
  "apk": "seg-apk",
  "other": "seg-oth"
};

const OV_ID_MAPPING = {
  "video": "ov-cat-vid",
  "image": "ov-cat-img",
  "app": "ov-cat-app",
  "other": "ov-cat-oth"
};

const CAT_META = {
  "video": { name: "视频媒体", short: "视频", icon: "🎬", color: "#8b5cf6" },
  "image": { name: "图片相册", short: "图片", icon: "🖼️", color: "#ec4899" },
  "app": { name: "应用数据", short: "应用", icon: "📦", color: "#f59e0b" },
  "doc": { name: "文档书籍", short: "文档", icon: "📄", color: "#10b981" },
  "audio": { name: "音乐音频", short: "音频", icon: "🎵", color: "#ef4444" },
  "archive": { name: "压缩归档", short: "压缩包", icon: "🗜️", color: "#06b6d4" },
  "apk": { name: "安装包", short: "安装包", icon: "🤖", color: "#3b82f6" },
  "other": { name: "系统/其他", short: "其他", icon: "⚙️", color: "#64748b" }
};

let currentConfig = {
  app_name: "PocketNAS Pro",
  version: "v3.4.1",
  port: 8080,
  ftp_port: 2121,
  refresh_seconds: 2,
  alist_port: 5244,
  ui: {
    theme: "dark",
    navigation: {
      order: ["overview", "alist", "fsend", "remote", "settings"],
      visible: { overview: true, alist: true, fsend: true, remote: true, settings: true }
    },
    services: {
      order: ["webdav", "alist", "ftp", "fsend", "smb"],
      visible: { webdav: true, alist: true, ftp: true, fsend: true, smb: false }
    },
    embedding: {
      alist: false,
      fsend: false
    },
    remote_access: {
      active_provider: "starvpn",
      starvpn: {
        ip: "",
        auto_detect: true,
        account: "",
        enabled: true
      },
      tailscale: {
        ip: "",
        magic_dns: ""
      },
      custom_links: [
        { id: "link_star_webdav", name: "远程 WebDAV 挂载", url: "http://{remote_ip}:5244/dav", icon: "📁", desc: "异地挂载网盘与播放媒体文件" },
        { id: "link_star_webui", name: "远程 NAS 控制台", url: "http://{remote_ip}:8080", icon: "🌐", desc: "异地查看设备状态与管理服务" },
        { id: "link_star_admin", name: "星空组网管理后台", url: "https://www.starvpn.cn/user/login.html", icon: "✨", desc: "管理星空组网成员账号与虚拟网络" }
      ]
    },
    tailscale: {
      ip: "",
      magic_dns: "",
      custom_links: []
    }
  }
};

let latestServices = [];
let latestStatus = null;
let isFetching = false;
let pollTimer = null;
let activeTab = "tab-overview";
let drawerOpen = false;
let isSpeedtesting = false;
let speedtestAbortCtrl = null;
let inlineFrameState = { alist: false, fsend: false };

const cpuHistory = [12, 15, 14, 18, 16, 21, 19, 15, 22, 18, 14, 17, 16, 15, 19, 17, 18, 20, 16, 15];
const netDownHistory = [1, 3, 5, 8, 6, 12, 15, 10, 18, 22, 14, 9, 11, 16, 20, 14, 8, 12, 15, 18];
const netUpHistory = [1, 2, 3, 2, 4, 3, 5, 4, 6, 5, 4, 3, 4, 5, 6, 3, 2, 4, 5, 5];

// ================= 初始化入口 =================
document.addEventListener("DOMContentLoaded", async () => {
  initTheme();
  initTabs();
  await loadBackendConfig();
  updateExternalLinks();
  renderInlineFrameView("alist");
  renderInlineFrameView("fsend");
  renderRemoteAccessTab();
  startChainedPolling();
});

// ================= 1. 主题与五栏导航 =================
function initTheme() {
  const savedTheme = localStorage.getItem("pocket_nas_theme") || "dark";
  document.documentElement.setAttribute("data-theme", savedTheme);
  updateThemeIcon(savedTheme);
}

function toggleThemeNext() {
  const cur = document.documentElement.getAttribute("data-theme") || "dark";
  const next = cur === "dark" ? "light" : "dark";
  document.documentElement.setAttribute("data-theme", next);
  localStorage.setItem("pocket_nas_theme", next);
  updateThemeIcon(next);
  if (drawerOpen) {
    drawCpuChart();
    drawNetChart();
  }
  showToast(`已切换为${next === "dark" ? "深色" : "浅色"}主题`);
}

function updateThemeIcon(theme) {
  const icon = document.getElementById("theme-icon-svg");
  if (!icon) return;
  if (theme === "light") {
    icon.innerHTML = `<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>`;
  } else {
    icon.innerHTML = `<circle cx="12" cy="12" r="5"></circle><line x1="12" y1="1" x2="12" y2="3"></line><line x1="12" y1="21" x2="12" y2="23"></line><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line><line x1="1" y1="12" x2="3" y2="12"></line><line x1="21" y1="12" x2="23" y2="12"></line><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line>`;
  }
}

function initTabs() {
  const tabBtns = document.querySelectorAll(".nav-tab-btn");
  tabBtns.forEach(btn => {
    btn.addEventListener("click", () => {
      const targetTabId = btn.getAttribute("data-tab");
      switchTab(targetTabId);
    });
  });
}

function switchTab(tabId) {
  activeTab = tabId;
  document.querySelectorAll(".nav-tab-btn").forEach(b => {
    b.classList.toggle("active", b.getAttribute("data-tab") === tabId);
  });
  document.querySelectorAll(".tab-view").forEach(v => {
    v.classList.toggle("active", v.id === tabId);
  });

  if (tabId === "tab-alist") {
    if (currentConfig.ui?.embedding?.alist) {
      inlineFrameState.alist = true;
    }
    renderInlineFrameView("alist");
  }
  if (tabId === "tab-fsend") {
    if (currentConfig.ui?.embedding?.fsend) {
      inlineFrameState.fsend = true;
    }
    renderInlineFrameView("fsend");
  }
}

// ================= 2. 后端配置与 SMB 显隐控制 =================
function isSmbVisible() {
  return currentConfig.ui?.services?.visible?.smb === true;
}

async function loadBackendConfig() {
  try {
    const res = await fetch("/api/config?t=" + Date.now()).catch(() => null);
    if (res && res.ok) {
      const data = await res.json();
      if (data && data.ui) {
        currentConfig = data;
        if (!currentConfig.ui.services) {
          currentConfig.ui.services = { order: ["webdav", "alist", "ftp", "fsend", "smb"], visible: { webdav: true, alist: true, ftp: true, fsend: true, smb: false } };
        }
        if (!currentConfig.ui.services.visible) {
          currentConfig.ui.services.visible = { webdav: true, alist: true, ftp: true, fsend: true, smb: false };
        }
        if (currentConfig.ui.services.visible.smb === undefined) {
          currentConfig.ui.services.visible.smb = false;
        }
        if (!currentConfig.ui.remote_access) {
          currentConfig.ui.remote_access = {
            active_provider: "starvpn",
            starvpn: { ip: "", auto_detect: true, account: "", enabled: true },
            tailscale: { ip: currentConfig.ui.tailscale?.ip || "", magic_dns: "" },
            custom_links: currentConfig.ui.tailscale?.custom_links || []
          };
        }
      }
    }
  } catch (e) {
    console.warn("读取配置失败，采用默认配置:", e);
  }
  syncSettingsCheckboxes();
}

function syncSettingsCheckboxes() {
  const chkSmb = document.getElementById("chk-show-smb");
  if (chkSmb) chkSmb.checked = isSmbVisible();
  const chkAlist = document.getElementById("chk-embed-alist");
  if (chkAlist) chkAlist.checked = !!currentConfig.ui?.embedding?.alist;
  const chkFsend = document.getElementById("chk-embed-fsend");
  if (chkFsend) chkFsend.checked = !!currentConfig.ui?.embedding?.fsend;
}

function handleSmbTogglePreview() {
  const chkSmb = document.getElementById("chk-show-smb");
  if (!chkSmb) return;
  if (!currentConfig.ui.services) currentConfig.ui.services = { order: ["webdav", "alist", "ftp", "fsend", "smb"], visible: {} };
  if (!currentConfig.ui.services.visible) currentConfig.ui.services.visible = {};
  currentConfig.ui.services.visible.smb = chkSmb.checked;

  renderOverviewServices(latestServices);
  renderServicesHub(latestServices);
  renderRemoteAccessTab();
}

async function saveAllSettingsToBackend() {
  if (!currentConfig.ui.embedding) currentConfig.ui.embedding = { alist: false, fsend: false };
  if (!currentConfig.ui.services) currentConfig.ui.services = { order: ["webdav", "alist", "ftp", "fsend", "smb"], visible: {} };
  if (!currentConfig.ui.services.visible) currentConfig.ui.services.visible = {};

  const chkSmb = document.getElementById("chk-show-smb");
  const chkAlist = document.getElementById("chk-embed-alist");
  const chkFsend = document.getElementById("chk-embed-fsend");

  if (chkSmb) currentConfig.ui.services.visible.smb = chkSmb.checked;
  if (chkAlist) currentConfig.ui.embedding.alist = chkAlist.checked;
  if (chkFsend) currentConfig.ui.embedding.fsend = chkFsend.checked;

  renderOverviewServices(latestServices);
  renderServicesHub(latestServices);
  renderRemoteAccessTab();
  await persistUIConfig("✅ 设置已保存");
}

async function persistUIConfig(successMsg) {
  try {
    const res = await fetch("/api/config", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ ui: currentConfig.ui })
    });
    if (res.ok) {
      showToast(successMsg || "✅ 设置已保存");
      renderRemoteAccessTab();
      return true;
    } else {
      showToast("❌ 保存失败");
    }
  } catch (err) {
    showToast("❌ 网络请求异常");
  }
  return false;
}

// ================= 3. 远程互联 (星空组网 StarVPN & Tailscale) =================
function getEffectiveStarIP() {
  const manual = (currentConfig.ui?.remote_access?.starvpn?.ip || "").trim();
  return manual || detectedStarIP || "";
}

function getEffectiveTailscaleIP() {
  const manual = (currentConfig.ui?.remote_access?.tailscale?.ip || currentConfig.ui?.tailscale?.ip || "").trim();
  return manual || detectedTsIP || "";
}

function getActiveRemoteIP() {
  const prov = currentConfig.ui?.remote_access?.active_provider || "starvpn";
  if (prov === "starvpn") {
    return getEffectiveStarIP() || getEffectiveTailscaleIP() || currentIP;
  }
  return getEffectiveTailscaleIP() || getEffectiveStarIP() || currentIP;
}

function switchRemoteProvider(provider) {
  if (!currentConfig.ui.remote_access) {
    currentConfig.ui.remote_access = { active_provider: provider, starvpn: { ip: "" }, tailscale: { ip: "" }, custom_links: [] };
  }
  currentConfig.ui.remote_access.active_provider = provider;

  const btnStar = document.getElementById("btn-prov-starvpn");
  const btnTs = document.getElementById("btn-prov-tailscale");
  const panelStar = document.getElementById("panel-starvpn");
  const panelTs = document.getElementById("panel-tailscale");

  if (btnStar) btnStar.classList.toggle("active", provider === "starvpn");
  if (btnTs) btnTs.classList.toggle("active", provider === "tailscale");
  if (panelStar) panelStar.style.display = provider === "starvpn" ? "flex" : "none";
  if (panelTs) panelTs.style.display = provider === "tailscale" ? "flex" : "none";

  renderRemoteAccessTab();
}

function renderRemoteAccessTab() {
  const ra = currentConfig.ui?.remote_access || {};
  const starInput = document.getElementById("input-starvpn-ip");
  if (starInput && document.activeElement !== starInput) {
    starInput.value = ra.starvpn?.ip || "";
  }
  const tsInput = document.getElementById("input-tailscale-ip");
  if (tsInput && document.activeElement !== tsInput) {
    tsInput.value = ra.tailscale?.ip || currentConfig.ui?.tailscale?.ip || "";
  }

  const effStarIP = getEffectiveStarIP();
  const effTsIP = getEffectiveTailscaleIP();

  const starBadge = document.getElementById("starvpn-detect-badge");
  const heroStarBadge = document.getElementById("hero-starvpn-badge");
  const heroStarIpVal = document.getElementById("hero-star-ip-val");

  if (effStarIP) {
    const isAuto = !ra.starvpn?.ip && !!detectedStarIP;
    if (starBadge) {
      starBadge.className = "badge-pill emerald";
      starBadge.innerText = isAuto ? `● 已自动识别: ${effStarIP}` : `● 已绑定: ${effStarIP}`;
    }
    if (heroStarBadge) {
      heroStarBadge.className = "badge-pill star";
      heroStarBadge.innerText = `✨ 星空组网已连接`;
    }
    if (heroStarIpVal) {
      heroStarIpVal.innerText = effStarIP;
    }
  } else {
    if (starBadge) {
      starBadge.className = "badge-pill amber";
      starBadge.innerText = "○ 未检测到虚拟 IP";
    }
    if (heroStarBadge) {
      heroStarBadge.className = "badge-pill amber";
      heroStarBadge.innerText = "✨ 星空组网待配置";
    }
    if (heroStarIpVal) {
      heroStarIpVal.innerText = "点击设置";
    }
  }

  const tsBadge = document.getElementById("tailscale-detect-badge");
  if (tsBadge) {
    if (effTsIP) {
      tsBadge.className = "badge-pill emerald";
      tsBadge.innerText = `● 在线: ${effTsIP}`;
    } else {
      tsBadge.className = "badge-pill primary";
      tsBadge.innerText = "○ 未设置";
    }
  }

  renderEndpointsGrid("starvpn-endpoints-grid", effStarIP, "[请先填入星空组网IP]", "远程");
  renderEndpointsGrid("tailscale-endpoints-grid", effTsIP, "[请先填入Tailscale_IP]", "远程");
  renderCustomLinks(ra.custom_links || []);
}

function renderEndpointsGrid(containerId, ipVal, placeholder, prefixName) {
  const container = document.getElementById(containerId);
  if (!container) return;

  const isSet = ipVal.trim().length > 0;
  const host = isSet ? ipVal.trim() : placeholder;
  const alistPort = currentConfig.alist_port || 5244;
  const webPort = currentConfig.port || 8080;
  const ftpPort = currentConfig.ftp_port || 2121;

  const endpoints = [
    { id: "webdav", title: `📁 ${prefixName} WebDAV 挂载`, tag: "WebDAV", desc: "用于电脑映射网络磁盘或播放器直接连接", url: `http://${host}:${alistPort}/dav`, open: false },
    { id: "alist", title: `📂 ${prefixName} AList 文件管理`, tag: "网页端", desc: "在浏览器中浏览、下载与管理手机文件", url: `http://${host}:${alistPort}`, open: true },
    { id: "fsend", title: `⚡ ${prefixName} 文件闪传`, tag: "网页互传", desc: "浏览器直接查看手机相册、互传文件与文本", url: `http://${host}:2333`, open: true },
    { id: "ftp", title: `🔄 ${prefixName} FTP 文件传输`, tag: "FTP", desc: "通过 FTP 客户端直接读写手机内部存储", url: `ftp://${host}:${ftpPort}`, open: false },
    { id: "webui", title: `🌐 ${prefixName} NAS 控制台`, tag: "后台管理", desc: "远程查看存储空间、电池状态与管理服务", url: `http://${host}:${webPort}`, open: true }
  ];

  // 仅当用户在「设置」中开启 SMB 显示时才加入 SMB 条目
  if (isSmbVisible()) {
    endpoints.push({
      id: "smb",
      title: `💻 ${prefixName} SMB 局域网共享`,
      tag: "SMB",
      desc: "Windows 网络邻居远程共享目录",
      url: `\\\\${host}\\PocketNAS`,
      open: false
    });
  }

  container.innerHTML = endpoints.map(ep => `
    <div class="service-item-card">
      <div class="srv-top">
        <div>
          <div class="srv-name">${ep.title}</div>
          <div class="srv-desc">${ep.desc}</div>
        </div>
        <span class="badge-pill star" style="flex-shrink:0;">${ep.tag}</span>
      </div>
      <div class="srv-url-bar">
        <code title="${ep.url}">${ep.url}</code>
        <div class="srv-btn-group">
          <button class="btn-xs primary" onclick="copyText('${ep.url.replace(/\\/g, "\\\\")}', '${ep.title}')">复制</button>
          ${ep.open && isSet ? `<a class="btn-xs" href="${ep.url}" target="_blank">打开 ↗</a>` : ""}
        </div>
      </div>
    </div>
  `).join("");
}

async function saveStarVPNConfig() {
  const input = document.getElementById("input-starvpn-ip");
  if (!input) return;
  if (!currentConfig.ui.remote_access) {
    currentConfig.ui.remote_access = { active_provider: "starvpn", starvpn: {}, tailscale: {}, custom_links: [] };
  }
  currentConfig.ui.remote_access.starvpn.ip = input.value.trim();
  currentConfig.ui.remote_access.active_provider = "starvpn";
  await persistUIConfig("✅ 星空组网 IP 已保存");
}

async function saveTailscaleIP() {
  const input = document.getElementById("input-tailscale-ip");
  if (!input) return;
  const ipVal = input.value.trim();
  if (!currentConfig.ui.remote_access) {
    currentConfig.ui.remote_access = { active_provider: "tailscale", starvpn: {}, tailscale: {}, custom_links: [] };
  }
  currentConfig.ui.remote_access.tailscale.ip = ipVal;
  if (!currentConfig.ui.tailscale) currentConfig.ui.tailscale = {};
  currentConfig.ui.tailscale.ip = ipVal;
  await persistUIConfig("✅ Tailscale IP 已保存");
}

// ================= 4. 常用链接书签 CRUD =================
function renderCustomLinks(links) {
  const container = document.getElementById("custom-links-container");
  if (!container) return;

  const starIp = getEffectiveStarIP() || currentIP;
  const tsIp = getEffectiveTailscaleIP() || currentIP;
  const remoteIp = getActiveRemoteIP();

  if (!links || links.length === 0) {
    container.innerHTML = `<div style="grid-column: 1 / -1; padding: 20px; text-align:center; color:var(--text-secondary);">暂无自定义链接，点击右上角「+ 添加链接」即可添加</div>`;
    return;
  }

  container.innerHTML = links.map(item => {
    const realUrl = (item.url || "")
      .replace(/{remote_ip}/g, remoteIp)
      .replace(/{star_ip}/g, starIp)
      .replace(/{ts_ip}/g, tsIp)
      .replace(/{ip}/g, currentIP);

    return `
      <div class="service-item-card">
        <div class="srv-top">
          <div>
            <div class="srv-name">${item.icon || "🌐"} ${item.name}</div>
            <div class="srv-desc">${item.desc || "快捷链接"}</div>
          </div>
          <div class="srv-btn-group">
            <button class="btn-xs" onclick="openEditCustomLinkModal('${item.id}')">编辑</button>
            <button class="btn-xs" style="color:var(--accent-rose);" onclick="deleteCustomLink('${item.id}')">删除</button>
          </div>
        </div>
        <div class="srv-url-bar">
          <code title="${realUrl}">${realUrl}</code>
          <div class="srv-btn-group">
            <button class="btn-xs primary" onclick="copyText('${realUrl}', '${item.name}')">复制</button>
            <a class="btn-xs" href="${realUrl}" target="_blank">打开 ↗</a>
          </div>
        </div>
      </div>
    `;
  }).join("");
}

function openAddCustomLinkModal() {
  document.getElementById("form-custom-link")?.reset();
  document.getElementById("cl-id").value = "";
  document.getElementById("cl-icon").value = "🌐";
  document.getElementById("cl-modal-title").innerText = "添加常用链接";
  document.getElementById("modal-custom-link")?.classList.add("show");
}

function openEditCustomLinkModal(id) {
  const links = currentConfig.ui?.remote_access?.custom_links || [];
  const target = links.find(l => l.id === id);
  if (!target) return;

  document.getElementById("cl-id").value = target.id;
  document.getElementById("cl-name").value = target.name || "";
  document.getElementById("cl-icon").value = target.icon || "🌐";
  document.getElementById("cl-url").value = target.url || "";
  document.getElementById("cl-desc").value = target.desc || "";
  document.getElementById("cl-modal-title").innerText = "编辑常用链接";
  document.getElementById("modal-custom-link")?.classList.add("show");
}

function closeCustomLinkModal() {
  document.getElementById("modal-custom-link")?.classList.remove("show");
}

async function handleSaveCustomLink(e) {
  e.preventDefault();
  const id = document.getElementById("cl-id").value.trim();
  const name = document.getElementById("cl-name").value.trim();
  const icon = document.getElementById("cl-icon").value.trim() || "🌐";
  const url = document.getElementById("cl-url").value.trim();
  const desc = document.getElementById("cl-desc").value.trim();

  if (!currentConfig.ui.remote_access) {
    currentConfig.ui.remote_access = { active_provider: "starvpn", starvpn: {}, tailscale: {}, custom_links: [] };
  }
  if (!currentConfig.ui.remote_access.custom_links) {
    currentConfig.ui.remote_access.custom_links = [];
  }

  const links = currentConfig.ui.remote_access.custom_links;
  if (id) {
    const idx = links.findIndex(l => l.id === id);
    if (idx !== -1) links[idx] = { id, name, icon, url, desc };
  } else {
    links.push({ id: `link_${Date.now()}`, name, icon, url, desc });
  }

  const ok = await persistUIConfig("✅ 链接已保存");
  if (ok) closeCustomLinkModal();
}

async function deleteCustomLink(id) {
  if (!confirm("确定要删除此链接吗？")) return;
  if (!currentConfig.ui?.remote_access?.custom_links) return;
  currentConfig.ui.remote_access.custom_links = currentConfig.ui.remote_access.custom_links.filter(l => l.id !== id);
  await persistUIConfig("✅ 链接已删除");
}

// ================= 5. 快捷复制与 AList / 文件闪传视图 =================
function copyCurrentLANIP() {
  copyText(currentIP, "局域网 IP");
}

function copyCurrentStarIP() {
  const starIp = getEffectiveStarIP();
  if (!starIp) {
    switchTab("tab-remote");
    showToast("💡 请先登录星空组网客户端或填写虚拟 IP");
    return;
  }
  copyText(starIp, "星空组网 IP");
}

function copyQuickWebDAV() {
  const starIp = getEffectiveStarIP();
  const host = starIp || currentIP;
  const port = currentConfig.alist_port || 5244;
  const url = `http://${host}:${port}/dav`;
  copyText(url, "WebDAV 地址");
}

function copyQuickAList() {
  const starIp = getEffectiveStarIP();
  const host = starIp || currentIP;
  const port = currentConfig.alist_port || 5244;
  const url = `http://${host}:${port}`;
  copyText(url, "AList 地址");
}

// 文件闪传是 HTTP 网页服务 (http://[IP]:2333)，无多余后缀
function copyQuickFSend() {
  const starIp = getEffectiveStarIP();
  const host = starIp || currentIP;
  const url = `http://${host}:2333`;
  copyText(url, "文件闪传地址");
}

function copyQuickFTP() {
  const starIp = getEffectiveStarIP();
  const host = starIp || currentIP;
  const port = currentConfig.ftp_port || 2121;
  const url = `ftp://${host}:${port}`;
  copyText(url, "FTP 地址");
}

function updateExternalLinks() {
  const portAlist = currentConfig.alist_port || 5244;
  alistUrl = `http://${currentIP}:${portAlist}`;
  fsendUrl = `http://${currentIP}:2333`;

  const btnAlist = document.getElementById("btn-open-alist");
  if (btnAlist) btnAlist.href = alistUrl;
  const btnFsend = document.getElementById("btn-open-fsend");
  if (btnFsend) btnFsend.href = fsendUrl;

  setText("alist-current-url-code", alistUrl);
  setText("fsend-current-url-code", fsendUrl);
}

function toggleInlineFrame(type) {
  inlineFrameState[type] = !inlineFrameState[type];
  renderInlineFrameView(type);
}

function renderInlineFrameView(type) {
  const wrapper = document.getElementById(`${type}-view-wrapper`);
  if (!wrapper) return;
  const isEmbed = inlineFrameState[type];
  const targetUrl = type === "alist" ? alistUrl : fsendUrl;

  if (isEmbed) {
    wrapper.className = "iframe-container";
    wrapper.innerHTML = `<iframe src="${targetUrl}"></iframe>`;
  } else {
    wrapper.className = "";
    if (type === "alist") {
      wrapper.innerHTML = `
        <div class="step-box" style="align-items:center; text-align:center; padding:32px 20px; gap:12px;">
          <div style="font-size:2.2rem;">📂</div>
          <div style="font-size:1.05rem; font-weight:700;">AList 文件管理 (${targetUrl})</div>
          <div style="font-size:0.84rem; color:var(--text-secondary); max-width:460px;">建议在新窗口打开以获得完整的全屏文件浏览体验，也可点击「页内预览切换」在当前页面直接加载。</div>
          <div style="display:flex; gap:10px; flex-wrap:wrap; justify-content:center; margin-top:4px;">
            <a class="btn-primary-grad" href="${targetUrl}" target="_blank">↗ 新窗口打开 AList</a>
            <button class="btn-soft" onclick="toggleInlineFrame('alist')">在当前页内加载</button>
          </div>
        </div>
      `;
    } else {
      wrapper.innerHTML = `
        <div class="step-box" style="align-items:center; text-align:center; padding:32px 20px; gap:12px;">
          <div style="font-size:2.2rem;">⚡</div>
          <div style="font-size:1.05rem; font-weight:700;">文件闪传 (${targetUrl})</div>
          <div style="font-size:0.84rem; color:var(--text-secondary); max-width:480px;">无需安装电脑客户端，在浏览器打开 <code>${targetUrl}</code> 即可分类查看手机照片、视频、文档并双向互传文件。</div>
          <div style="display:flex; gap:10px; flex-wrap:wrap; justify-content:center; margin-top:4px;">
            <a class="btn-primary-grad" href="${targetUrl}" target="_blank">↗ 新窗口打开文件闪传</a>
            <button class="btn-soft" onclick="copyQuickFSend()">复制闪传地址</button>
            <button class="btn-soft" onclick="toggleInlineFrame('fsend')">在当前页内加载</button>
            <a class="btn-soft" href="https://www.xiaolifaa.com/" target="_blank">访问文件闪传官网 ↗</a>
          </div>
        </div>
      `;
    }
  }
}

// ================= 6. 硬件折叠抽屉与实时图表 =================
function toggleHardwareDrawer() {
  drawerOpen = !drawerOpen;
  const body = document.getElementById("hardware-drawer-body");
  const arrow = document.getElementById("drawer-arrow-txt");
  if (body) body.classList.toggle("open", drawerOpen);
  if (arrow) arrow.innerText = drawerOpen ? "收起 ▲" : "展开 ▼";
  if (drawerOpen) {
    setTimeout(() => {
      drawCpuChart();
      drawNetChart();
    }, 50);
  }
}

function drawCpuChart() {
  const canvas = document.getElementById("cpu-chart");
  if (!canvas) return;
  const rect = canvas.parentElement.getBoundingClientRect();
  if (rect.width <= 0) return;
  const dpr = window.devicePixelRatio || 1;
  canvas.width = rect.width * dpr;
  canvas.height = rect.height * dpr;
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);

  const w = rect.width;
  const h = rect.height;
  ctx.clearRect(0, 0, w, h);

  const step = w / (cpuHistory.length - 1);
  ctx.beginPath();
  cpuHistory.forEach((v, i) => {
    const x = i * step;
    const y = h - (Math.min(100, Math.max(0, v)) / 100) * (h - 16) - 8;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#818cf8";
  ctx.lineWidth = 2.2;
  ctx.stroke();

  ctx.lineTo(w, h);
  ctx.lineTo(0, h);
  ctx.closePath();
  const grad = ctx.createLinearGradient(0, 0, 0, h);
  grad.addColorStop(0, "rgba(129, 140, 248, 0.28)");
  grad.addColorStop(1, "rgba(129, 140, 248, 0.0)");
  ctx.fillStyle = grad;
  ctx.fill();
}

function drawNetChart() {
  const canvas = document.getElementById("net-chart");
  if (!canvas) return;
  const rect = canvas.parentElement.getBoundingClientRect();
  if (rect.width <= 0) return;
  const dpr = window.devicePixelRatio || 1;
  canvas.width = rect.width * dpr;
  canvas.height = rect.height * dpr;
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);

  const w = rect.width;
  const h = rect.height;
  ctx.clearRect(0, 0, w, h);

  const maxVal = Math.max(10, ...netDownHistory, ...netUpHistory);
  const step = w / (netDownHistory.length - 1);

  ctx.beginPath();
  netDownHistory.forEach((v, i) => {
    const x = i * step;
    const y = h - (v / maxVal) * (h - 16) - 8;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#38bdf8";
  ctx.lineWidth = 2.2;
  ctx.stroke();

  ctx.beginPath();
  netUpHistory.forEach((v, i) => {
    const x = i * step;
    const y = h - (v / maxVal) * (h - 16) - 8;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#34d399";
  ctx.lineWidth = 1.8;
  ctx.stroke();
}

// ================= 7. 状态轮询与数据渲染 =================
function startChainedPolling() {
  if (pollTimer) clearTimeout(pollTimer);
  pollStep();
}

async function pollStep() {
  if (!isFetching && !isSpeedtesting) {
    isFetching = true;
    await fetchStatus().catch(() => null);
    isFetching = false;
  }
  const refreshSec = currentConfig?.refresh_seconds || 2;
  const interval = document.hidden ? 6000 : refreshSec * 1000;
  pollTimer = setTimeout(pollStep, interval);
}

function handleQuickRun() {
  pollStep();
  showToast("⚡ 状态已刷新");
}

function parseSpeedToKB(str) {
  if (!str) return 0;
  const num = parseFloat(str) || 0;
  if (str.includes("GB")) return num * 1048576;
  if (str.includes("MB")) return num * 1024;
  if (str.includes("KB")) return num;
  return num / 1024;
}

async function fetchStatus() {
  let res = await fetch("/api/status?t=" + Date.now()).catch(() => null);
  if (!res || !res.ok) {
    res = await fetch("status.json?t=" + Date.now()).catch(() => null);
  }
  if (!res || !res.ok) return;

  const data = await res.json();
  latestStatus = data;

  if (data.network?.ip && data.network.ip !== "127.0.0.1") {
    currentIP = data.network.ip;
  } else if (window.location.hostname && window.location.hostname !== "localhost" && window.location.hostname !== "127.0.0.1") {
    currentIP = window.location.hostname;
  }
  updateExternalLinks();

  if (data.remote_access) {
    detectedStarIP = data.remote_access.starvpn_ip || "";
    detectedTsIP = data.remote_access.tailscale_ip || "";
  }
  renderRemoteAccessTab();

  // 顶部与横幅信息
  const socName = (data.cpu?.model || "ARM64").replace(/Qualcomm/gi, "").replace(/Snapdragon/gi, "骁龙").trim();
  setText("chip-soc-val", socName);
  setText("soc-full-name", `${socName} (${data.cpu?.cores || 8} 核)`);

  const osVer = (data.device?.android_version || data.system || "14").replace(/Android/gi, "").trim();
  setText("chip-os-val", `Android ${osVer}`);

  if (data.device?.market_name || data.device?.model) {
    setText("device-market-name", data.device.market_name || data.device.model);
  }
  if (data.time) {
    setText("last-update", data.time.split(" ")[1] || data.time);
  }
  setText("net-ip-tag", currentIP);

  // 1. 存储空间
  if (data.storage) {
    setText("storage-pct-badge", `${data.storage.percent || "--"}% 已用`);
    setText("storage-used", data.storage.used || "--");
    setText("storage-total", data.storage.total || "--");
    setText("storage-free", data.storage.free || "--");
  }
  if (data.storage_categories) {
    renderStorageCategories(data.storage_categories, data.storage);
  }

  // 2. 供电与电池 (修复实际容量显示 + 预计剩余: ≈ X小时 Y分)
  if (data.battery) {
    const b = data.battery;
    const lvl = parseInt(b.level, 10) || 80;
    setText("bat-level-val", `${b.level || lvl}%`);
    setText("power-main-val", b.power || "0.42 W");

    // 健康度百分比
    const healthPctStr = b.health_percent && b.health_percent !== "暂不可获取" ? b.health_percent : "100%";
    setText("bat-health-pct", healthPctStr.includes("%") ? healthPctStr : `${healthPctStr}%`);

    // 实际容量与设计容量 (兼容 health_energy_wh / health_capacity_mah)
    const healthWh = b.health_energy_wh || b.design_energy_wh || 17.6;
    const healthMah = b.health_capacity_mah || b.design_capacity_mah || 4550;
    const designWh = b.design_energy_wh || healthWh || 19.3;
    const designMah = b.design_capacity_mah || healthMah || 5000;

    setText("bat-health-wh", `${Number(healthWh).toFixed(1)} Wh (${healthMah} mAh)`);
    setText("bat-design-wh", `${Number(designWh).toFixed(1)} Wh (${designMah} mAh)`);

    const tempVal = String(b.temperature || data.temperature?.battery || "31").replace(/°C/g, "");
    setText("bat-temp-val", `${tempVal}°C`);
    setText("bat-cycle-count", b.cycle_count && b.cycle_count !== "未知" ? b.cycle_count : "--");
    setText("power-vi-val", `${b.voltage || "--"} / ${b.current || "--"}`);

    // 预计剩余: ≈ X小时 Y分
    let enduranceStr = b.estimated_endurance || "";
    if (!enduranceStr || !enduranceStr.includes("小时")) {
      const pVal = parseFloat(b.power) || 0.85;
      const effP = pVal > 0.15 ? pVal : 0.85;
      const remWh = Number(healthWh) * (lvl / 100.0);
      const totalHrs = Math.min(99, Math.max(1, remWh / effP));
      const hrs = Math.floor(totalHrs);
      const mins = Math.floor((totalHrs - hrs) * 60);
      enduranceStr = `≈ ${hrs}小时 ${mins}分`;
    }
    setText("bat-endurance-val", `预计剩余: ${enduranceStr}`);

    const batBadge = document.getElementById("bat-status-badge");
    if (batBadge) {
      batBadge.innerText = b.charging ? (b.charging_status_text || "充电中") : "电池供电";
      batBadge.className = b.charging ? "badge-pill emerald" : "badge-pill amber";
    }
    const batBar = document.getElementById("bat-bar-fill");
    if (batBar) batBar.style.width = `${Math.min(100, Math.max(0, lvl))}%`;
  }

  // 3. 系统与网络
  const cpuUsage = data.cpu?.usage || 0;
  setText("cpu-val-sub", `${cpuUsage}%`);
  setText("cpu-chart-pct", `${cpuUsage}%`);
  setText("cpu-temp-badge", `${data.temperature?.cpu || "--"}°C`);
  setText("loadavg-text", `负载: ${data.loadavg || "--"}`);
  const cpuBar = document.getElementById("cpu-bar-fill");
  if (cpuBar) cpuBar.style.width = `${Math.min(100, Math.max(0, cpuUsage))}%`;

  if (data.memory) {
    setText("ram-used", data.memory.used || "--");
    setText("ram-total", data.memory.total || "--");
    setText("ram-free", data.memory.free || "--");
    setText("zram-used", data.memory.zram || "--");
    setText("cache-used", data.memory.cached || "--");
  }

  if (data.network) {
    setText("net-if", data.network.interface || "wlan0");
    setText("net-down", `↓ ${data.network.download || "0 B/s"}`);
    setText("net-up", `↑ ${data.network.upload || "0 B/s"}`);
    setText("net-total-down", data.network.total_download || "--");
    setText("net-total-up", data.network.total_upload || "--");
  }

  cpuHistory.push(cpuUsage);
  if (cpuHistory.length > 20) cpuHistory.shift();
  netDownHistory.push(parseSpeedToKB(data.network?.download));
  if (netDownHistory.length > 20) netDownHistory.shift();
  netUpHistory.push(parseSpeedToKB(data.network?.upload));
  if (netUpHistory.length > 20) netUpHistory.shift();

  if (drawerOpen) {
    renderCpuClusters(data.cpu?.clusters || []);
    drawCpuChart();
    drawNetChart();
  }

  // 4. 服务状态列表
  if (Array.isArray(data.services) && data.services.length > 0) {
    latestServices = data.services;
    renderOverviewServices(latestServices);
    renderServicesHub(latestServices);
  }
}

function setText(id, val) {
  const el = document.getElementById(id);
  if (el) el.innerText = val;
}

function renderCpuClusters(clusters) {
  const container = document.getElementById("cpu-clusters-container");
  if (!container || !clusters.length) return;
  container.innerHTML = clusters.map(c => `
    <div class="mini-stat-box">
      <span class="mini-stat-label"><strong>${c.role || "Cluster"}</strong> · ${c.microarch || "ARM"} (${c.cores || ""})</span>
      <span class="mini-stat-val">${c.max_freq_ghz || "--"} · 负载 ${c.usage_percent || 0}%</span>
    </div>
  `).join("");
}

// ================= 8. 存储空间分类渲染与柱状图 =================
function renderStorageCategories(sc, basicStorage) {
  const heroDesc = document.getElementById("storage-hero-desc");
  if (heroDesc) {
    const usedStr = sc.total_used_format && sc.total_used_format !== "--" ? sc.total_used_format : (basicStorage?.used || "--");
    const freeStr = sc.total_free_format && sc.total_free_format !== "--" ? sc.total_free_format : (basicStorage?.free || "--");
    const totalStr = sc.total_size_format && sc.total_size_format !== "--" ? sc.total_size_format : (basicStorage?.total || "--");
    const usedPct = sc.used_percent > 0 ? `${sc.used_percent.toFixed(1)}%` : (basicStorage?.percent ? `${basicStorage.percent}%` : "");
    heroDesc.innerText = `已用 ${usedStr}${usedPct ? " (" + usedPct + ")" : ""} · 可用 ${freeStr} · 总容量 ${totalStr}`;
  }

  const scanTag = document.getElementById("storage-scan-status-tag");
  if (scanTag) {
    scanTag.className = sc.is_scanning ? "badge-pill amber" : "badge-pill emerald";
    scanTag.innerText = sc.is_scanning ? "○ 正在统计..." : "● 已就绪";
  }

  const cats = sc.categories || [];
  const bar = document.getElementById("overview-storage-bar");

  cats.forEach(c => {
    const catKey = c.id || c.key;
    const totalPct = c.percent !== undefined ? c.percent : (c.percent_of_total || 0);
    const segClass = SEG_CLASS_MAPPING[catKey];
    if (bar && segClass) {
      const segEl = bar.querySelector("." + segClass);
      if (segEl) segEl.style.width = `${Math.max(0, totalPct)}%`;
    }
    const ovId = OV_ID_MAPPING[catKey];
    if (ovId) setText(ovId, c.size_format || "0 B");
  });

  // 渲染 8 列存储分类柱状图
  const chartContainer = document.getElementById("storage-bar-chart");
  if (chartContainer && cats.length > 0) {
    const maxUsedPct = Math.max(5, ...cats.map(c => c.used_percent !== undefined ? c.used_percent : (c.percent || 0)));
    chartContainer.innerHTML = cats.map(c => {
      const catKey = c.id || c.key;
      const meta = CAT_META[catKey] || { name: c.name || catKey, short: c.name || catKey, icon: "📁", color: c.color || "#64748b" };
      const usedPct = c.used_percent !== undefined ? c.used_percent : (c.percent || 0);
      const totalPct = c.percent !== undefined ? c.percent : 0;
      const displayPct = usedPct > 0 ? usedPct : totalPct;
      const barHeightPct = displayPct > 0 ? Math.max(8, Math.min(100, (displayPct / maxUsedPct) * 100)) : 5;

      return `
        <div class="bar-col" title="${meta.name}: ${c.size_format || '0 B'} (占已用空间 ${displayPct.toFixed(1)}%)">
          <span class="bar-pct-top">${displayPct.toFixed(1)}%</span>
          <div class="bar-pillar-wrap">
            <div class="bar-pillar-fill" style="height:${barHeightPct}%; background:${meta.color};"></div>
          </div>
          <span class="bar-col-label">${meta.icon} ${meta.short}</span>
          <span class="bar-col-size">${c.size_format || "0 B"}</span>
        </div>
      `;
    }).join("");
  }

  // 渲染设置页中的存储分类明细卡片
  const detailGrid = document.getElementById("storage-categories-detail-grid");
  if (detailGrid && cats.length > 0) {
    detailGrid.innerHTML = cats.map(c => {
      const catKey = c.id || c.key;
      const meta = CAT_META[catKey] || { name: c.name || catKey, icon: "📁", color: c.color || "#64748b" };
      const usedPct = c.used_percent !== undefined ? c.used_percent : (c.percent || 0);
      const totalPct = c.percent !== undefined ? c.percent : 0;
      return `
        <div class="service-item-card">
          <div class="srv-top">
            <div>
              <div class="srv-name">${meta.icon} ${meta.name}</div>
              <div class="srv-desc">文件数: ${c.file_count || 0} 个 · 占已用 ${usedPct.toFixed(1)}% (总盘 ${totalPct.toFixed(1)}%)</div>
            </div>
            <span class="mini-stat-val" style="color:${meta.color}; font-size:1rem;">${c.size_format || "0 B"}</span>
          </div>
          <div class="progress-track" style="height:7px;">
            <div class="progress-fill" style="width:${Math.min(100, Math.max(2, usedPct))}%; background:${meta.color};"></div>
          </div>
        </div>
      `;
    }).join("");
  }
}

async function triggerStorageRescan() {
  showToast("🔍 已启动存储空间分类统计...");
  try {
    await fetch("/api/storage/rescan", { method: "POST" });
    setTimeout(fetchStatus, 1000);
  } catch (e) {
    console.warn(e);
  }
}

// ================= 9. 服务渲染 (默认隐藏 SMB，按设置开关显示) =================
function renderOverviewServices(services) {
  const container = document.getElementById("overview-services-grid");
  if (!container) return;

  const filtered = (services || []).filter(s => {
    if (s.id === "smb" && !isSmbVisible()) return false;
    return true;
  });

  container.innerHTML = filtered.map(s => {
    const badgeClass = s.running ? "emerald" : "amber";
    const statusTxt = s.running ? "● 运行中" : "○ 未启动";
    const url = (s.web_url || "").replace(/{ip}/g, currentIP);
    return `
      <div class="service-item-card">
        <div class="srv-top">
          <div>
            <div class="srv-name">${s.name}</div>
            <div class="srv-desc">${s.description || `端口 :${s.port}`}</div>
          </div>
          <span class="badge-pill ${badgeClass}" style="flex-shrink:0;">${statusTxt}</span>
        </div>
        <div class="srv-url-bar">
          <code title="${url}">${url}</code>
          <div class="srv-btn-group">
            <button class="btn-xs primary" onclick="copyText('${url.replace(/\\/g, "\\\\")}', '${s.name}')">复制</button>
            ${s.web ? `<a class="btn-xs" href="${url}" target="_blank">打开 ↗</a>` : ""}
          </div>
        </div>
      </div>
    `;
  }).join("");
}

function renderServicesHub(services) {
  const container = document.getElementById("services-hub-grid");
  if (!container) return;

  const filtered = (services || []).filter(s => {
    if (s.id === "smb" && !isSmbVisible()) return false;
    return true;
  });

  container.innerHTML = filtered.map(s => {
    const badgeClass = s.running ? "emerald" : "amber";
    const url = (s.web_url || "").replace(/{ip}/g, currentIP);
    return `
      <div class="service-item-card">
        <div class="srv-top">
          <div>
            <div class="srv-name">${s.name} <span style="font-family:var(--font-mono); font-size:0.78rem; color:var(--text-secondary);">:${s.port}</span></div>
            <div class="srv-desc">PID: ${s.pid || "--"} · 内存: ${(s.rss_mb || 0).toFixed(1)} MB · 运行: ${s.uptime || "--"}</div>
          </div>
          <div style="display:flex; align-items:center; gap:6px;">
            <span class="badge-pill ${badgeClass}">${s.status_text || "检测中"}</span>
            ${!s.builtin ? `<button class="btn-xs" style="color:var(--accent-rose);" onclick="deleteCustomService('${s.id}')">删除</button>` : ""}
          </div>
        </div>
        <div class="srv-url-bar">
          <code>${url}</code>
          <div class="srv-btn-group">
            <button class="btn-xs primary" onclick="copyText('${url.replace(/\\/g, "\\\\")}', '${s.name}')">复制</button>
            ${s.web ? `<a class="btn-xs" href="${url}" target="_blank">打开 ↗</a>` : ""}
          </div>
        </div>
      </div>
    `;
  }).join("");
}

function openAddServiceModal() {
  document.getElementById("form-custom-service")?.reset();
  document.getElementById("cs-id").value = "";
  document.getElementById("modal-custom-service")?.classList.add("show");
}

function closeCustomServiceModal() {
  document.getElementById("modal-custom-service")?.classList.remove("show");
}

async function handleSaveCustomService(e) {
  e.preventDefault();
  const payload = {
    name: document.getElementById("cs-name").value.trim(),
    process: document.getElementById("cs-process").value.trim(),
    port: parseInt(document.getElementById("cs-port").value, 10) || 0,
    detect: "PROCESS_OR_PORT",
    web: true,
    web_url: document.getElementById("cs-weburl").value.trim() || `http://{ip}:${document.getElementById("cs-port").value}`,
    description: document.getElementById("cs-desc").value.trim()
  };

  try {
    const res = await fetch("/api/services", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload)
    });
    if (res.ok) {
      showToast("✅ 自定义服务已添加");
      closeCustomServiceModal();
      fetchStatus();
    } else {
      showToast("❌ 添加失败");
    }
  } catch (err) {
    showToast("❌ 网络异常");
  }
}

async function deleteCustomService(id) {
  if (!confirm("确定删除该自定义服务吗？")) return;
  try {
    const res = await fetch(`/api/services?id=${encodeURIComponent(id)}`, { method: "DELETE" });
    if (res.ok) {
      showToast("✅ 已删除该服务");
      fetchStatus();
    }
  } catch (err) {
    showToast("❌ 删除失败");
  }
}

// ================= 10. 网络测速工具 =================
async function handleSpeedtestToggle() {
  const btn = document.getElementById("btn-speedtest-run");
  if (isSpeedtesting) {
    if (speedtestAbortCtrl) speedtestAbortCtrl.abort();
    isSpeedtesting = false;
    if (btn) btn.innerText = "开始测速";
    setText("st-status-text", "测速已停止");
    return;
  }

  isSpeedtesting = true;
  speedtestAbortCtrl = new AbortController();
  if (btn) btn.innerText = "停止测速";

  try {
    setText("st-status-text", "1/3 正在测试网络延迟与抖动...");
    const pings = [];
    for (let i = 0; i < 6; i++) {
      const t0 = performance.now();
      await fetch("/api/ping?t=" + Date.now(), { signal: speedtestAbortCtrl.signal });
      pings.push(performance.now() - t0);
    }
    const avgPing = pings.reduce((a, b) => a + b, 0) / pings.length;
    const jitter = Math.max(...pings) - Math.min(...pings);
    setText("st-ping-val", `${avgPing.toFixed(1)} ms`);
    setText("st-jitter-val", `${jitter.toFixed(1)} ms`);

    setText("st-status-text", "2/3 正在测试下载速度...");
    const dlStart = performance.now();
    const dlRes = await fetch("/api/speedtest/download?size=64&t=" + Date.now(), { signal: speedtestAbortCtrl.signal });
    const reader = dlRes.body.getReader();
    let rxBytes = 0;
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      rxBytes += value.byteLength;
      const elapsedSec = (performance.now() - dlStart) / 1000;
      if (elapsedSec > 0.15) {
        const mbps = (rxBytes * 8) / (elapsedSec * 1000000);
        setText("st-dl-val", `${mbps.toFixed(1)} Mbps`);
      }
    }

    setText("st-status-text", "3/3 正在测试上传速度...");
    const ulChunk = new Uint8Array(16 * 1024 * 1024);
    const ulStart = performance.now();
    await fetch("/api/speedtest/upload?t=" + Date.now(), {
      method: "POST",
      body: ulChunk,
      signal: speedtestAbortCtrl.signal
    });
    const ulSec = (performance.now() - ulStart) / 1000;
    const ulMbps = (ulChunk.byteLength * 8) / (Math.max(0.05, ulSec) * 1000000);
    setText("st-ul-val", `${ulMbps.toFixed(1)} Mbps`);

    setText("st-status-text", "✅ 测速完成");
  } catch (err) {
    if (err.name !== "AbortError") {
      setText("st-status-text", "⚠️ 测速未完成，请确认后端服务正在运行");
    }
  } finally {
    isSpeedtesting = false;
    if (btn) btn.innerText = "重新测速";
  }
}

// ================= 11. 弹窗与剪贴板辅助 =================
function openHelpModal() {
  document.getElementById("modal-help")?.classList.add("show");
}

function closeHelpModal() {
  document.getElementById("modal-help")?.classList.remove("show");
}

function closeModalOnMask(e, modalId) {
  if (e.target && e.target.id === modalId) {
    document.getElementById(modalId)?.classList.remove("show");
  }
}

let toastTimer = null;
function showToast(msg) {
  const toast = document.getElementById("toast");
  const textEl = document.getElementById("toast-text");
  if (!toast || !textEl) return;
  textEl.innerText = msg;
  toast.classList.add("show");
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toast.classList.remove("show");
  }, 2400);
}

async function copyText(text, label = "内容") {
  if (!text || text === "--" || text.includes("[请先")) {
    showToast("⚠️ 请先填写有效的 IP 地址");
    return;
  }
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
    } else {
      const input = document.createElement("textarea");
      input.value = text;
      input.style.position = "fixed";
      input.style.opacity = "0";
      document.body.appendChild(input);
      input.focus();
      input.select();
      document.execCommand("copy");
      document.body.removeChild(input);
    }
    showToast(`✅ 已复制 ${label}: ${text}`);
  } catch (err) {
    showToast("❌ 复制失败，请手动选择复制");
  }
}
