import { drawCpuChart, drawNetChart } from "./charts.js";
import {
  renderCpuClusters,
  renderInlineFrameView,
  renderOverviewServices,
  renderRemoteAccessTab,
  renderServicesHub,
  renderStorageCategories,
} from "./render.js";
import { handleSpeedtestToggle } from "./speedtest.js";
import { getEffectiveStarIP, isSmbVisible, state } from "./state.js";
import { copyText, parseSpeedToKB, setText, showToast } from "./utils.js";

let pollTimer = null;

function initTheme() {
  const savedTheme = localStorage.getItem("pocket_nas_theme") || "dark";
  document.documentElement.setAttribute("data-theme", savedTheme);
  updateThemeIcon(savedTheme);
}

function updateThemeIcon(theme) {
  const icon = document.getElementById("theme-icon-svg");
  if (!icon) return;
  icon.innerHTML =
    theme === "light"
      ? `<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>`
      : `<circle cx="12" cy="12" r="5"></circle><line x1="12" y1="1" x2="12" y2="3"></line><line x1="12" y1="21" x2="12" y2="23"></line><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line><line x1="1" y1="12" x2="3" y2="12"></line><line x1="21" y1="12" x2="23" y2="12"></line><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line>`;
}

function toggleThemeNext() {
  const cur = document.documentElement.getAttribute("data-theme") || "dark";
  const next = cur === "dark" ? "light" : "dark";
  document.documentElement.setAttribute("data-theme", next);
  localStorage.setItem("pocket_nas_theme", next);
  updateThemeIcon(next);
  if (state.drawerOpen) {
    drawCpuChart();
    drawNetChart();
  }
  showToast(`已切换为${next === "dark" ? "深色" : "浅色"}主题`);
}

function switchTab(tabId) {
  state.activeTab = tabId;
  document.querySelectorAll(".nav-tab-btn").forEach((b) => {
    b.classList.toggle("active", b.getAttribute("data-tab") === tabId);
  });
  document.querySelectorAll(".tab-view").forEach((v) => {
    v.classList.toggle("active", v.id === tabId);
  });
  if (tabId === "tab-alist") {
    if (state.currentConfig.ui?.embedding?.alist) state.inlineFrameState.alist = true;
    renderInlineFrameView("alist");
  }
  if (tabId === "tab-fsend") {
    if (state.currentConfig.ui?.embedding?.fsend) state.inlineFrameState.fsend = true;
    renderInlineFrameView("fsend");
  }
}

async function loadBackendConfig() {
  try {
    const res = await fetch("/api/config?t=" + Date.now());
    if (res.ok) {
      const data = await res.json();
      if (data && data.ui) {
        state.currentConfig = data;
      }
    }
  } catch (e) {
    console.warn("读取配置失败，使用默认配置:", e);
  }
  syncSettingsCheckboxes();
}

function syncSettingsCheckboxes() {
  const chkSmb = document.getElementById("chk-show-smb");
  if (chkSmb) chkSmb.checked = isSmbVisible();
  const chkAlist = document.getElementById("chk-embed-alist");
  if (chkAlist) chkAlist.checked = !!state.currentConfig.ui?.embedding?.alist;
  const chkFsend = document.getElementById("chk-embed-fsend");
  if (chkFsend) chkFsend.checked = !!state.currentConfig.ui?.embedding?.fsend;
}

async function persistUIConfig(successMsg) {
  try {
    const res = await fetch("/api/config", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ ui: state.currentConfig.ui }),
    });
    if (res.ok) {
      showToast(successMsg || "✅ 设置已保存");
      renderRemoteAccessTab(true);
      return true;
    }
    showToast("❌ 保存失败");
  } catch {
    showToast("❌ 网络请求异常");
  }
  return false;
}

function updateExternalLinks() {
  const portAlist = state.currentConfig.alist_port || 5244;
  state.alistUrl = `http://${state.currentIP}:${portAlist}`;
  state.fsendUrl = `http://${state.currentIP}:2333`;

  const btnAlist = document.getElementById("btn-open-alist");
  if (btnAlist) btnAlist.href = state.alistUrl;
  const btnFsend = document.getElementById("btn-open-fsend");
  if (btnFsend) btnFsend.href = state.fsendUrl;

  setText("alist-current-url-code", state.alistUrl);
  setText("fsend-current-url-code", state.fsendUrl);
}

async function fetchStatus() {
  const res = await fetch("/api/status?t=" + Date.now()).catch(() => null);
  if (!res || !res.ok) return;
  const data = await res.json();
  state.latestStatus = data;

  if (data.network?.ip && data.network.ip !== "127.0.0.1") {
    state.currentIP = data.network.ip;
  } else if (
    window.location.hostname &&
    window.location.hostname !== "localhost" &&
    window.location.hostname !== "127.0.0.1"
  ) {
    state.currentIP = window.location.hostname;
  }
  updateExternalLinks();

  if (data.remote_access) {
    state.detectedStarIP = data.remote_access.starvpn_ip || "";
    state.detectedTsIP = data.remote_access.tailscale_ip || "";
  }
  renderRemoteAccessTab(false);

  const socName = (data.cpu?.model || "ARM64")
    .replace(/Qualcomm/gi, "")
    .replace(/Snapdragon/gi, "骁龙")
    .trim();
  setText("chip-soc-val", socName);
  setText("soc-full-name", `${socName} (${data.cpu?.cores || 8} 核)`);

  const osVer = (data.device?.android_version || data.system || "Android")
    .replace(/Android/gi, "")
    .trim();
  setText("chip-os-val", osVer ? `Android ${osVer}` : "Android");

  if (data.device?.market_name || data.device?.model) {
    setText("device-market-name", data.device.market_name || data.device.model);
  }
  if (data.time) {
    setText("last-update", data.time.split(" ")[1] || data.time);
  }
  setText("net-ip-tag", state.currentIP);

  if (data.storage) {
    setText("storage-pct-badge", `${data.storage.percent || "--"}% 已用`);
    setText("storage-used", data.storage.used || "--");
    setText("storage-total", data.storage.total || "--");
    setText("storage-free", data.storage.free || "--");
  }
  if (data.storage_categories) {
    renderStorageCategories(data.storage_categories, data.storage);
  }

  if (data.battery) {
    const b = data.battery;
    const lvlNum = parseInt(b.level, 10);
    setText("bat-level-val", Number.isFinite(lvlNum) ? `${lvlNum}%` : "--%");
    setText("power-main-val", b.power || "-- W");
    setText("bat-health-pct", b.health_percent || "--");

    if (b.health_energy_wh > 0) {
      setText(
        "bat-health-wh",
        `${Number(b.health_energy_wh).toFixed(1)} Wh (${b.health_capacity_mah} mAh)`
      );
    } else {
      setText("bat-health-wh", "--");
    }
    if (b.design_energy_wh > 0) {
      setText(
        "bat-design-wh",
        `${Number(b.design_energy_wh).toFixed(1)} Wh (${b.design_capacity_mah} mAh)`
      );
    } else {
      setText("bat-design-wh", "--");
    }

    const tempVal = String(b.temperature || data.temperature?.battery || "--").replace(/°C/g, "");
    setText("bat-temp-val", tempVal === "--" ? "--°C" : `${tempVal}°C`);
    setText("bat-cycle-count", b.cycle_count || "--");
    setText("power-vi-val", `${b.voltage || "--"} / ${b.current || "--"}`);
    setText(
      "bat-endurance-val",
      b.charging ? b.estimated_endurance : `预计剩余: ${b.estimated_endurance || "--"}`
    );

    const batBadge = document.getElementById("bat-status-badge");
    if (batBadge) {
      batBadge.textContent = b.charging_status_text || (b.charging ? "充电中" : "电池供电");
      batBadge.className = b.charging ? "badge-pill emerald" : "badge-pill amber";
    }
    const batBar = document.getElementById("bat-bar-fill");
    if (batBar) {
      batBar.style.width = Number.isFinite(lvlNum) ? `${Math.min(100, Math.max(0, lvlNum))}%` : "0%";
    }
  }

  const cpuUsage = Number(data.cpu?.usage || 0);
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

  state.cpuHistory.push(cpuUsage);
  if (state.cpuHistory.length > 20) state.cpuHistory.shift();
  state.netDownHistory.push(parseSpeedToKB(data.network?.download));
  if (state.netDownHistory.length > 20) state.netDownHistory.shift();
  state.netUpHistory.push(parseSpeedToKB(data.network?.upload));
  if (state.netUpHistory.length > 20) state.netUpHistory.shift();

  if (state.drawerOpen) {
    renderCpuClusters(data.cpu?.clusters || []);
    drawCpuChart();
    drawNetChart();
  }

  if (Array.isArray(data.services) && data.services.length > 0) {
    state.latestServices = data.services;
    renderOverviewServices(state.latestServices);
    renderServicesHub(state.latestServices);
  }
}

async function pollStep() {
  if (!state.isFetching && !state.isSpeedtesting) {
    state.isFetching = true;
    await fetchStatus().catch(() => null);
    state.isFetching = false;
  }
  const refreshSec = state.currentConfig?.refresh_seconds || 2;
  const interval = document.hidden ? 6000 : refreshSec * 1000;
  pollTimer = setTimeout(pollStep, interval);
}

// Global delegated click handler for all dynamically rendered action buttons (zero inline onclick XSS)
function initDelegatedEvents() {
  document.addEventListener("click", async (e) => {
    const btn = e.target.closest("[data-action]");
    if (!btn) return;
    const action = btn.getAttribute("data-action");
    if (action === "copy") {
      copyText(btn.getAttribute("data-copy") || "", btn.getAttribute("data-label") || "内容");
    } else if (action === "toggle-frame") {
      const t = btn.getAttribute("data-target");
      if (t) {
        state.inlineFrameState[t] = !state.inlineFrameState[t];
        renderInlineFrameView(t);
      }
    } else if (action === "edit-link") {
      openEditCustomLinkModal(btn.getAttribute("data-id"));
    } else if (action === "delete-link") {
      await deleteCustomLink(btn.getAttribute("data-id"));
    } else if (action === "delete-service") {
      await deleteCustomService(btn.getAttribute("data-id"));
    }
  });
}

function openAddCustomLinkModal() {
  document.getElementById("form-custom-link")?.reset();
  document.getElementById("cl-id").value = "";
  document.getElementById("cl-icon").value = "🌐";
  document.getElementById("cl-modal-title").textContent = "添加常用链接";
  document.getElementById("modal-custom-link")?.classList.add("show");
}

function openEditCustomLinkModal(id) {
  const links = state.currentConfig.ui?.remote_access?.custom_links || [];
  const target = links.find((l) => l.id === id);
  if (!target) return;
  document.getElementById("cl-id").value = target.id;
  document.getElementById("cl-name").value = target.name || "";
  document.getElementById("cl-icon").value = target.icon || "🌐";
  document.getElementById("cl-url").value = target.url || "";
  document.getElementById("cl-desc").value = target.desc || "";
  document.getElementById("cl-modal-title").textContent = "编辑常用链接";
  document.getElementById("modal-custom-link")?.classList.add("show");
}

async function deleteCustomLink(id) {
  if (!confirm("确定要删除此链接吗？")) return;
  if (!state.currentConfig.ui?.remote_access?.custom_links) return;
  state.currentConfig.ui.remote_access.custom_links =
    state.currentConfig.ui.remote_access.custom_links.filter((l) => l.id !== id);
  await persistUIConfig("✅ 链接已删除");
}

async function deleteCustomService(id) {
  if (!confirm("确定删除该自定义服务吗？")) return;
  try {
    const res = await fetch(`/api/services?id=${encodeURIComponent(id)}`, { method: "DELETE" });
    if (res.ok) {
      showToast("✅ 已删除该服务");
      fetchStatus();
    }
  } catch {
    showToast("❌ 删除失败");
  }
}

// Expose static HTML handlers cleanly
Object.assign(window, {
  switchTab,
  toggleThemeNext,
  handleQuickRun: () => {
    if (pollTimer) clearTimeout(pollTimer);
    pollStep();
    showToast("⚡ 状态已刷新");
  },
  openHelpModal: () => document.getElementById("modal-help")?.classList.add("show"),
  closeHelpModal: () => document.getElementById("modal-help")?.classList.remove("show"),
  closeModalOnMask: (e, modalId) => {
    if (e.target && e.target.id === modalId) {
      document.getElementById(modalId)?.classList.remove("show");
    }
  },
  copyCurrentLANIP: () => copyText(state.currentIP, "局域网 IP"),
  copyCurrentStarIP: () => {
    const ip = getEffectiveStarIP();
    if (!ip) {
      switchTab("tab-remote");
      showToast("💡 请先登录星空组网客户端或填写虚拟 IP");
      return;
    }
    copyText(ip, "星空组网 IP");
  },
  copyQuickWebDAV: () => {
    const host = getEffectiveStarIP() || state.currentIP;
    copyText(`http://${host}:${state.currentConfig.alist_port || 5244}/dav`, "WebDAV 地址");
  },
  copyQuickAList: () => {
    const host = getEffectiveStarIP() || state.currentIP;
    copyText(`http://${host}:${state.currentConfig.alist_port || 5244}`, "AList 地址");
  },
  copyQuickFSend: () => {
    const host = getEffectiveStarIP() || state.currentIP;
    copyText(`http://${host}:2333`, "文件闪传地址");
  },
  copyQuickFTP: () => {
    const host = getEffectiveStarIP() || state.currentIP;
    copyText(`ftp://${host}:${state.currentConfig.ftp_port || 2121}`, "FTP 地址");
  },
  toggleInlineFrame: (type) => {
    state.inlineFrameState[type] = !state.inlineFrameState[type];
    renderInlineFrameView(type);
  },
  toggleHardwareDrawer: () => {
    state.drawerOpen = !state.drawerOpen;
    document.getElementById("hardware-drawer-body")?.classList.toggle("open", state.drawerOpen);
    setText("drawer-arrow-txt", state.drawerOpen ? "收起 ▲" : "展开 ▼");
    if (state.drawerOpen) {
      renderCpuClusters(state.latestStatus?.cpu?.clusters || []);
      setTimeout(() => {
        drawCpuChart();
        drawNetChart();
      }, 50);
    }
  },
  triggerStorageRescan: async () => {
    showToast("🔍 已启动存储空间分类统计...");
    try {
      await fetch("/api/storage/rescan", { method: "POST" });
      setTimeout(fetchStatus, 1000);
    } catch {}
  },
  switchRemoteProvider: (provider) => {
    state.currentConfig.ui.remote_access.active_provider = provider;
    document.getElementById("btn-prov-starvpn")?.classList.toggle("active", provider === "starvpn");
    document.getElementById("btn-prov-tailscale")?.classList.toggle("active", provider === "tailscale");
    const ps = document.getElementById("panel-starvpn");
    const pt = document.getElementById("panel-tailscale");
    if (ps) ps.style.display = provider === "starvpn" ? "flex" : "none";
    if (pt) pt.style.display = provider === "tailscale" ? "flex" : "none";
    renderRemoteAccessTab(true);
  },
  saveStarVPNConfig: async () => {
    const input = document.getElementById("input-starvpn-ip");
    if (!input) return;
    state.currentConfig.ui.remote_access.starvpn.ip = input.value.trim();
    state.currentConfig.ui.remote_access.active_provider = "starvpn";
    await persistUIConfig("✅ 星空组网 IP 已保存");
  },
  saveTailscaleIP: async () => {
    const input = document.getElementById("input-tailscale-ip");
    if (!input) return;
    const ipVal = input.value.trim();
    state.currentConfig.ui.remote_access.tailscale.ip = ipVal;
    if (!state.currentConfig.ui.tailscale) state.currentConfig.ui.tailscale = {};
    state.currentConfig.ui.tailscale.ip = ipVal;
    await persistUIConfig("✅ Tailscale IP 已保存");
  },
  openAddCustomLinkModal,
  closeCustomLinkModal: () => document.getElementById("modal-custom-link")?.classList.remove("show"),
  handleSaveCustomLink: async (e) => {
    e.preventDefault();
    const id = document.getElementById("cl-id").value.trim();
    const name = document.getElementById("cl-name").value.trim();
    const icon = document.getElementById("cl-icon").value.trim() || "🌐";
    const url = document.getElementById("cl-url").value.trim();
    const desc = document.getElementById("cl-desc").value.trim();
    const links = (state.currentConfig.ui.remote_access.custom_links ||= []);
    if (id) {
      const idx = links.findIndex((l) => l.id === id);
      if (idx !== -1) links[idx] = { id, name, icon, url, desc };
    } else {
      links.push({ id: `link_${Date.now()}`, name, icon, url, desc });
    }
    if (await persistUIConfig("✅ 链接已保存")) {
      document.getElementById("modal-custom-link")?.classList.remove("show");
    }
  },
  handleSmbTogglePreview: () => {
    const chk = document.getElementById("chk-show-smb");
    if (!chk) return;
    state.currentConfig.ui.services.visible.smb = chk.checked;
    renderOverviewServices(state.latestServices);
    renderServicesHub(state.latestServices);
    renderRemoteAccessTab(true);
  },
  saveAllSettingsToBackend: async () => {
    const chkSmb = document.getElementById("chk-show-smb");
    const chkAlist = document.getElementById("chk-embed-alist");
    const chkFsend = document.getElementById("chk-embed-fsend");
    if (chkSmb) state.currentConfig.ui.services.visible.smb = chkSmb.checked;
    if (chkAlist) state.currentConfig.ui.embedding.alist = chkAlist.checked;
    if (chkFsend) state.currentConfig.ui.embedding.fsend = chkFsend.checked;
    renderOverviewServices(state.latestServices);
    renderServicesHub(state.latestServices);
    renderRemoteAccessTab(true);
    await persistUIConfig("✅ 设置已保存");
  },
  openAddServiceModal: () => {
    document.getElementById("form-custom-service")?.reset();
    document.getElementById("cs-id").value = "";
    document.getElementById("modal-custom-service")?.classList.add("show");
  },
  closeCustomServiceModal: () =>
    document.getElementById("modal-custom-service")?.classList.remove("show"),
  handleSaveCustomService: async (e) => {
    e.preventDefault();
    const payload = {
      name: document.getElementById("cs-name").value.trim(),
      process: document.getElementById("cs-process").value.trim(),
      port: parseInt(document.getElementById("cs-port").value, 10) || 0,
      detect: "PROCESS_OR_PORT",
      web: true,
      web_url:
        document.getElementById("cs-weburl").value.trim() ||
        `http://{ip}:${document.getElementById("cs-port").value}`,
      description: document.getElementById("cs-desc").value.trim(),
    };
    try {
      const res = await fetch("/api/services", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });
      if (res.ok) {
        showToast("✅ 自定义服务已添加");
        document.getElementById("modal-custom-service")?.classList.remove("show");
        fetchStatus();
      } else {
        showToast("❌ 添加失败");
      }
    } catch {
      showToast("❌ 网络异常");
    }
  },
  handleSpeedtestToggle,
});

document.addEventListener("DOMContentLoaded", async () => {
  initTheme();
  initDelegatedEvents();
  document.querySelectorAll(".nav-tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.getAttribute("data-tab")));
  });
  await loadBackendConfig();
  updateExternalLinks();
  renderInlineFrameView("alist");
  renderInlineFrameView("fsend");
  renderRemoteAccessTab(true);
  pollStep();
});
