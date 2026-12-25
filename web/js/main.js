import { drawCpuChart, drawNetChart, initChartInteractions } from "./charts.js";
import { initCommandPalette } from "./command.js";
import { closePreviewModal, initFileBrowserEvents, loadFileList } from "./files.js";
import { generateQrSvg } from "./qrcode.js";
import {
  renderRemoteAccessTab,
  renderServicesLists,
  renderStorageCategories,
  renderSystemTab,
} from "./render.js";
import { handleSpeedtestToggle } from "./speedtest.js";
import { getEffectiveStarIP, isSmbVisible, state } from "./state.js";
import { copyText, parseSpeedToKB, setText, showToast } from "./utils.js";

let pollTimer = null;
let eventSource = null;
let failStreak = 0;
let activeLogSource = "service"; // "service" | "openlist"

const TAB_TITLES = {
  "tab-overview": "系统概览",
  "tab-files": "文件服务",
  "tab-remote": "远程互联",
  "tab-system": "系统与日志",
  "tab-settings": "设置",
};

function initTheme() {
  const saved = localStorage.getItem("pocket_nas_theme") || "dark";
  document.documentElement.setAttribute("data-theme", saved);
}

function toggleTheme() {
  const cur = document.documentElement.getAttribute("data-theme") || "dark";
  const next = cur === "dark" ? "light" : "dark";
  document.documentElement.setAttribute("data-theme", next);
  localStorage.setItem("pocket_nas_theme", next);
  drawCpuChart();
  drawNetChart();
  showToast(`已切换为${next === "dark" ? "深色" : "浅色"}主题`);
}

function setOnlineUI(online) {
  document.getElementById("offline-banner")?.classList.toggle("show", !online);
  const d1 = document.getElementById("sidebar-online-dot");
  const d2 = document.getElementById("mobile-online-dot");
  if (d1) d1.className = online ? "dot ok live" : "dot err";
  if (d2) d2.className = online ? "dot ok live mobile-only" : "dot err mobile-only";
}

function switchTab(tabId) {
  state.activeTab = tabId;
  document.querySelectorAll(".nav-btn").forEach((b) => {
    b.classList.toggle("active", b.getAttribute("data-tab") === tabId);
  });
  document.querySelectorAll(".tab-view").forEach((v) => {
    v.classList.toggle("active", v.id === tabId);
  });
  setText("topbar-page-title", TAB_TITLES[tabId] || "PocketNAS Pro");
  window.scrollTo({ top: 0, behavior: "instant" });

  if (tabId === "tab-overview") {
    setTimeout(() => {
      drawCpuChart();
      drawNetChart();
    }, 30);
  } else if (tabId === "tab-files") {
    loadFileList();
    fetchOpenListStatus();
    pullClipboard(true);
  } else if (tabId === "tab-system") {
    if (state.latestStatus) renderSystemTab(state.latestStatus);
    fetchLogs();
  }
}

function updateQuickLinks() {
  const host = getEffectiveStarIP() || state.currentIP;
  const alistPort = state.currentConfig.alist_port || 5244;
  const ftpPort = state.currentConfig.ftp_port || 2121;

  const aOpen = document.getElementById("quick-open-alist");
  if (aOpen) aOpen.href = `http://${host}:${alistPort}`;
  const fOpen = document.getElementById("quick-open-fsend");
  if (fOpen) fOpen.href = `http://${host}:2333`;

  setText("quick-alist-sub", `${host}:${alistPort}`);
  setText("quick-webdav-sub", `${host}:${alistPort}/dav`);
  setText("quick-ftp-sub", `${host}:${ftpPort}`);
  setText("quick-fsend-sub", `${host}:2333`);
}

async function checkAuthAndBoot() {
  try {
    const res = await fetch("/api/auth/status?t=" + Date.now());
    if (res.ok) {
      const info = await res.json();
      state.authRequired = !!info.auth_required;
      const logoutBtn = document.getElementById("btn-logout");
      if (logoutBtn) logoutBtn.style.display = state.authRequired ? "inline-flex" : "none";

      if (info.auth_required && !info.authenticated) {
        document.getElementById("auth-overlay")?.classList.add("show");
        return false;
      }
      document.getElementById("auth-overlay")?.classList.remove("show");
      return true;
    }
  } catch {}
  return true;
}

async function loadBackendConfig() {
  try {
    const res = await fetch("/api/config?t=" + Date.now());
    if (res.status === 401) {
      document.getElementById("auth-overlay")?.classList.add("show");
      return;
    }
    if (res.ok) {
      const data = await res.json();
      if (data && data.ui) {
        state.currentConfig = data;
      }
    }
  } catch {}
  syncSettingsUI();
  updateQuickLinks();
}

function syncSettingsUI() {
  const cfg = state.currentConfig;
  setText("sidebar-version", `${cfg.version || "v4.4.0"} · Rust`);

  const ftp = cfg.ftp_auth || {};
  const chkFtp = document.getElementById("chk-ftp-auth");
  if (chkFtp) chkFtp.checked = !!ftp.enabled;
  const chkRo = document.getElementById("chk-ftp-readonly");
  if (chkRo) chkRo.checked = !!ftp.read_only;
  const ftpUser = document.getElementById("input-ftp-user");
  if (ftpUser) ftpUser.value = ftp.username || "pocketnas";
  setText("ftp-pass-hint", ftp.password_set ? "(已设置密码)" : "(未设置)");

  const ftpBadge = document.getElementById("badge-ftp-sec");
  if (ftpBadge) {
    ftpBadge.className = ftp.enabled ? "badge ok" : "badge warn";
    ftpBadge.textContent = ftp.enabled
      ? ftp.read_only
        ? "FTP: 认证+只读"
        : "FTP: 密码认证"
      : ftp.read_only
        ? "FTP: 匿名只读"
        : "FTP: 匿名读写";
  }

  const cl = cfg.charge_limit || {};
  const chkCl = document.getElementById("chk-charge-limit");
  if (chkCl) chkCl.checked = !!cl.enabled;
  const clStop = document.getElementById("input-charge-stop");
  if (clStop) clStop.value = cl.stop_percent ?? 80;
  const clRes = document.getElementById("input-charge-resume");
  if (clRes) clRes.value = cl.resume_percent ?? 50;
  const clTempMax = document.getElementById("input-charge-temp-max");
  if (clTempMax) clTempMax.value = cl.max_temp_c ?? 42;
  const clTempRes = document.getElementById("input-charge-temp-resume");
  if (clTempRes) clTempRes.value = cl.resume_temp_c ?? 36;

  const wa = cfg.web_auth || {};
  const chkWa = document.getElementById("chk-web-auth");
  if (chkWa) chkWa.checked = !!wa.enabled;
  setText("web-pass-hint", wa.password_set ? "(已设置密码)" : "(未设置)");

  const chkSmb = document.getElementById("chk-show-smb");
  if (chkSmb) chkSmb.checked = isSmbVisible();
}

async function persistUIConfig(msg) {
  try {
    const res = await fetch("/api/config", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ ui: state.currentConfig.ui }),
    });
    if (res.ok) {
      showToast(msg || "配置已保存");
      updateQuickLinks();
      renderRemoteAccessTab(true);
      renderServicesLists(state.latestServices);
      return true;
    }
    showToast("保存失败");
  } catch {
    showToast("网络请求异常");
  }
  return false;
}

async function saveSecurityPartial(payload, successMsg) {
  try {
    const res = await fetch("/api/settings/security", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok) {
      showToast(data.error || "保存失败");
      return;
    }
    if (data.config) {
      state.currentConfig = data.config;
    }
    if (payload.ftp_auth) {
      const el = document.getElementById("input-ftp-pass");
      if (el) el.value = "";
    }
    if (payload.web_auth) {
      const el = document.getElementById("input-web-pass");
      if (el) el.value = "";
    }
    syncSettingsUI();
    renderServicesLists(state.latestServices);
    showToast(successMsg || data.message || "已保存并即时生效");
    if (payload.web_auth) {
      await checkAuthAndBoot();
    }
  } catch {
    showToast("网络请求异常");
  }
}

function exportConfigBackup() {
  const link = document.createElement("a");
  link.href = `/api/config/export?t=${Date.now()}`;
  link.download = "pocketnas-backup.json";
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  showToast("正在下载配置备份 (不含密码)");
}

async function importConfigBackupFile(file) {
  if (!file) return;
  try {
    const text = await file.text();
    const parsed = JSON.parse(text);
    const res = await fetch("/api/config/import", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(parsed),
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok) {
      showToast(data.error || "导入失败，请确认备份文件格式正确");
      return;
    }
    if (data.config) {
      state.currentConfig = data.config;
    }
    syncSettingsUI();
    updateQuickLinks();
    renderRemoteAccessTab(true);
    renderServicesLists(state.latestServices);
    showToast(data.message || "配置备份已导入并生效");
  } catch {
    showToast("备份文件解析失败，请选择有效的 JSON 备份");
  }
}

async function fetchStatus() {
  const res = await fetch("/api/status?t=" + Date.now()).catch(() => null);
  if (!res) {
    failStreak++;
    if (failStreak >= 2) setOnlineUI(false);
    return;
  }
  if (res.status === 401) {
    disconnectSse();
    document.getElementById("auth-overlay")?.classList.add("show");
    return;
  }
  if (!res.ok) return;

  const data = await res.json();
  applyStatusSnapshot(data);
}

function applyStatusSnapshot(data) {
  if (!data) return;
  failStreak = 0;
  setOnlineUI(true);
  state.latestStatus = data;

  if (data.network?.ip && data.network.ip !== "127.0.0.1") {
    state.currentIP = data.network.ip;
  }
  if (data.remote_access) {
    state.detectedStarIP = data.remote_access.starvpn_ip || "";
    state.detectedTsIP = data.remote_access.tailscale_ip || "";
  }
  updateQuickLinks();
  renderRemoteAccessTab(false);

  const socName = (data.cpu?.model || "ARM64")
    .replace(/Qualcomm/gi, "")
    .replace(/Snapdragon/gi, "骁龙")
    .trim();
  setText("chip-soc-val", socName);
  setText("chip-os-val", data.device?.android_version || data.system || "Android");
  setText("sidebar-device", data.device?.market_name || data.device?.model || "Android NAS");
  setText("sidebar-power-mode", state.sseConnected ? "sse" : data.power_mode || "active");
  if (data.time) setText("last-update", data.time.split(" ")[1] || data.time);
  setText("net-ip-tag", state.currentIP);
  setText("uptime-val", data.uptime || "--");

  if (data.storage) {
    const pct = parseFloat(data.storage.percent) || 0;
    const stTone = pct >= 92 ? "err" : pct >= 80 ? "warn" : "info";
    const stBadge = document.getElementById("storage-pct-badge");
    if (stBadge) {
      stBadge.textContent = `${data.storage.percent || "--"}%`;
      stBadge.className = pct >= 92 ? "badge err" : pct >= 80 ? "badge warn" : "badge";
    }
    setText("storage-used", data.storage.used || "--");
    setText("storage-total", data.storage.total || "--");
    setText("storage-free", data.storage.free || "--");
    const stBar = document.getElementById("storage-bar-fill");
    if (stBar) {
      stBar.className = `bar-fill ${stTone}`;
      stBar.style.width = `${Math.min(100, Math.max(0, pct))}%`;
    }
  }
  if (data.storage_categories) {
    renderStorageCategories(data.storage_categories, data.storage);
  }

  if (data.battery) {
    const b = data.battery;
    const lvlNum = parseInt(b.level, 10);
    setText("bat-level-val", Number.isFinite(lvlNum) ? `${lvlNum}%` : "--%");
    setText("power-main-val", b.power || "-- W");
    setText("bat-endurance-val", b.estimated_endurance || "--");
    const batBadge = document.getElementById("bat-status-badge");
    if (batBadge) {
      batBadge.textContent = b.charging_status_text || "--";
      batBadge.className = b.charging ? "badge ok" : "badge warn";
    }
    const batBar = document.getElementById("bat-bar-fill");
    if (batBar) {
      const batTone = !Number.isFinite(lvlNum) ? "ok" : lvlNum < 15 ? "err" : lvlNum < 30 ? "warn" : "ok";
      batBar.className = `bar-fill ${batTone}`;
      batBar.style.width = Number.isFinite(lvlNum) ? `${Math.min(100, Math.max(0, lvlNum))}%` : "0%";
    }
  }

  if (data.charge_limit) {
    const cl = data.charge_limit;
    const clTopBadge = document.getElementById("badge-charge-limit");
    const clNodeBadge = document.getElementById("charge-node-badge");
    const tempInfo = cl.battery_temp_c !== null && cl.battery_temp_c !== undefined ? ` · 当前 ${cl.battery_temp_c}°C` : "";
    setText("charge-node-path", `控制节点: ${cl.control_node}${tempInfo}`);
    if (clTopBadge) {
      if (!cl.supported) {
        clTopBadge.className = "badge";
        clTopBadge.textContent = "充电保护: 不支持";
      } else if (cl.enabled) {
        if (cl.state === "charging_paused" && cl.pause_reason === "thermal") {
          clTopBadge.className = "badge err";
          clTopBadge.textContent = `高温停充 (${cl.battery_temp_c ?? cl.max_temp_c}°C)`;
        } else if (cl.state === "charging_paused") {
          clTopBadge.className = "badge warn";
          clTopBadge.textContent = `电量停充 (${cl.stop_percent}%)`;
        } else {
          clTopBadge.className = "badge ok";
          clTopBadge.textContent = `充电保护 ${cl.resume_percent}-${cl.stop_percent}%`;
        }
      } else {
        clTopBadge.className = "badge";
        clTopBadge.textContent = "充电保护: 关";
      }
    }
    if (clNodeBadge) {
      if (!cl.supported) {
        clNodeBadge.className = "badge warn";
        clNodeBadge.textContent = "不支持";
      } else if (cl.state === "charging_paused" && cl.pause_reason === "thermal") {
        clNodeBadge.className = "badge err";
        clNodeBadge.textContent = "高温停充";
      } else if (cl.state === "charging_paused") {
        clNodeBadge.className = "badge warn";
        clNodeBadge.textContent = "电量停充";
      } else {
        clNodeBadge.className = "badge ok";
        clNodeBadge.textContent = cl.enabled ? "保护运行中" : "节点可用";
      }
    }
  }

  const cpuUsage = Number(data.cpu?.usage || 0);
  setText("cpu-val-sub", `${cpuUsage}%`);
  const cpuTempNum = parseFloat(data.temperature?.cpu);
  const cpuTempBadge = document.getElementById("cpu-temp-badge");
  if (cpuTempBadge) {
    cpuTempBadge.textContent = `${data.temperature?.cpu || "--"}°C`;
    cpuTempBadge.className =
      Number.isFinite(cpuTempNum) && cpuTempNum >= 70
        ? "badge err"
        : Number.isFinite(cpuTempNum) && cpuTempNum >= 55
          ? "badge warn"
          : "badge";
  }
  setText("loadavg-text", `负载: ${data.loadavg || "--"}`);
  const cpuBar = document.getElementById("cpu-bar-fill");
  if (cpuBar) {
    const cpuTone = cpuUsage >= 85 ? "err" : cpuUsage >= 65 ? "warn" : "info";
    cpuBar.className = `bar-fill ${cpuTone}`;
    cpuBar.style.width = `${Math.min(100, Math.max(0, cpuUsage))}%`;
  }

  if (data.memory) {
    setText("ram-used", data.memory.used || "--");
    setText("ram-pct-sub", `${data.memory.percent ?? 0}%`);
  }

  if (data.network) {
    setText("net-if", data.network.interface || "wlan0");
    setText("net-down", data.network.download || "0 B/s");
    setText("net-up", data.network.upload || "0 B/s");
    setText("net-total-down", `累计 ${data.network.total_download || "--"}`);
  }

  state.cpuHistory.push(cpuUsage);
  if (state.cpuHistory.length > 24) state.cpuHistory.shift();
  state.netDownHistory.push(parseSpeedToKB(data.network?.download));
  if (state.netDownHistory.length > 24) state.netDownHistory.shift();
  state.netUpHistory.push(parseSpeedToKB(data.network?.upload));
  if (state.netUpHistory.length > 24) state.netUpHistory.shift();

  if (state.activeTab === "tab-overview") {
    drawCpuChart();
    drawNetChart();
  } else if (state.activeTab === "tab-system") {
    renderSystemTab(data);
  }

  if (Array.isArray(data.services)) {
    state.latestServices = data.services;
    renderServicesLists(state.latestServices);
  }
}

function stopPolling() {
  if (pollTimer) {
    clearTimeout(pollTimer);
    pollTimer = null;
  }
}

function disconnectSse() {
  if (eventSource) {
    eventSource.close();
    eventSource = null;
  }
  state.sseConnected = false;
}

function connectSse() {
  if (typeof EventSource === "undefined" || document.hidden) return false;
  disconnectSse();
  stopPolling();

  try {
    const es = new EventSource("/api/events");
    eventSource = es;

    es.onopen = () => {
      state.sseConnected = true;
      setText("sidebar-power-mode", "sse");
      stopPolling();
    };

    es.addEventListener("status", (ev) => {
      if (state.isSpeedtesting) return;
      try {
        const data = JSON.parse(ev.data);
        applyStatusSnapshot(data);
      } catch {}
    });

    es.onerror = () => {
      state.sseConnected = false;
      setText("sidebar-power-mode", "poll");
      if (!pollTimer) pollStep();
    };
    return true;
  } catch {
    return false;
  }
}

function startTelemetry() {
  if (!connectSse()) {
    pollStep();
  }
}

async function pollStep() {
  if (state.sseConnected) {
    stopPolling();
    return;
  }
  if (!state.isFetching && !state.isSpeedtesting) {
    state.isFetching = true;
    await fetchStatus().catch(() => null);
    state.isFetching = false;
  }
  if (state.sseConnected) return;
  const refreshSec = state.currentConfig?.refresh_seconds || 2;
  const interval = document.hidden ? 6000 : refreshSec * 1000;
  pollTimer = setTimeout(pollStep, interval);
}

function openQrModal(title, url) {
  if (!url) return;
  const svg = generateQrSvg(url, 212);
  if (!svg) {
    showToast("地址过长，无法生成二维码");
    return;
  }
  setText("qr-modal-title", title ? `${title} · 扫码直连` : "扫码直连");
  setText("qr-modal-url", url);
  const box = document.getElementById("qr-svg-container");
  if (box) box.innerHTML = svg;
  const copyBtn = document.getElementById("btn-qr-copy");
  if (copyBtn) {
    copyBtn.setAttribute("data-copy", url);
    copyBtn.setAttribute("data-label", title || "链接");
  }
  document.getElementById("modal-qr")?.classList.add("show");
}

async function fetchOpenListStatus() {
  try {
    const res = await fetch("/api/openlist/status?t=" + Date.now());
    if (!res.ok) return;
    const ol = await res.json();
    const badge = document.getElementById("ol-status-badge");
    if (badge) {
      if (ol.downloading) {
        badge.className = "badge warn";
        badge.textContent = "下载中...";
      } else if (ol.managed_by_us) {
        badge.className = "badge ok";
        badge.textContent = `运行中 · PID ${ol.pid}`;
      } else if (ol.external_detected) {
        badge.className = "badge ok";
        badge.textContent = "外部 AListLite";
      } else if (ol.installed) {
        badge.className = "badge warn";
        badge.textContent = "已停止";
      } else {
        badge.className = "badge";
        badge.textContent = "未安装";
      }
    }
    const edLabel = ol.edition === "bundled" ? "Full 内置" : ol.edition === "downloaded" ? "在线安装" : "Lite";
    setText("ol-meta-line", `${edLabel} · ${ol.version || "--"} · :${ol.port}`);
    setText("ol-data-dir", `持久化目录: ${ol.data_dir || "--"}`);
    const chk = document.getElementById("chk-ol-autostart");
    if (chk) chk.checked = !!ol.auto_start;
    const mirror = document.getElementById("input-ol-mirror");
    if (mirror && document.activeElement !== mirror && ol.mirror_prefix) {
      mirror.value = ol.mirror_prefix;
    }
    const msgBox = document.getElementById("ol-msg-box");
    if (msgBox) {
      if (ol.last_error) {
        msgBox.style.color = "var(--err)";
        msgBox.textContent = ol.last_error;
      } else if (ol.progress_msg) {
        msgBox.style.color = "var(--ok)";
        msgBox.textContent = ol.progress_msg;
      } else if (ol.external_detected) {
        msgBox.style.color = "var(--fg-muted)";
        msgBox.textContent = "检测到外部 AListLite 正在运行于 :5244，已自动兼容";
      } else if (ol.managed_by_us) {
        msgBox.style.color = "var(--ok)";
        msgBox.textContent = `内置 OpenList 正常运行于 :${ol.port}`;
      } else if (ol.installed) {
        msgBox.style.color = "var(--fg-muted)";
        msgBox.textContent = "内核已就绪，点击「启动」即可运行";
      } else {
        msgBox.style.color = "var(--fg-muted)";
        msgBox.textContent = "展开下方高级设置，点击「下载 / 更新」一键安装 OpenList";
      }
    }
    if (ol.downloading) {
      setTimeout(fetchOpenListStatus, 2000);
    }
  } catch {}
}

async function openlistAction(endpoint, body = null) {
  try {
    const opts = { method: "POST" };
    if (body !== null) {
      opts.headers = { "Content-Type": "application/json" };
      opts.body = JSON.stringify(body);
    }
    const res = await fetch(endpoint, opts);
    const data = await res.json().catch(() => ({}));
    if (res.ok) {
      showToast(data.message || "操作成功");
      const msgBox = document.getElementById("ol-msg-box");
      if (msgBox && data.message) {
        msgBox.style.color = "var(--ok)";
        msgBox.textContent = data.message;
      }
    } else {
      showToast(data.error || "操作失败");
    }
    setTimeout(fetchOpenListStatus, 600);
    setTimeout(fetchStatus, 1200);
  } catch {
    showToast("网络请求异常");
  }
}

async function pullClipboard(silent = false) {
  try {
    const res = await fetch("/api/clipboard?t=" + Date.now());
    if (res.ok) {
      const data = await res.json();
      const ta = document.getElementById("clipboard-textarea");
      if (ta) ta.value = data.text || "";
      setText("clipboard-updated", data.updated_at ? `已同步 ${data.updated_at}` : "未同步");
      if (!silent) showToast("已拉取最新内容");
    }
  } catch {}
}

async function pushClipboard() {
  const text = document.getElementById("clipboard-textarea")?.value || "";
  try {
    const res = await fetch("/api/clipboard", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ text }),
    });
    if (res.ok) {
      const data = await res.json();
      setText("clipboard-updated", `已同步 ${data.updated_at}`);
      showToast("已推送到局域网剪贴板");
    }
  } catch {
    showToast("推送失败");
  }
}

async function fetchLogs() {
  const endpoint = activeLogSource === "openlist" ? "/api/openlist/logs" : "/api/logs";
  try {
    const res = await fetch(`${endpoint}?t=${Date.now()}`);
    if (res.ok) {
      const data = await res.json();
      setText("log-path-desc", `${data.path} (最近 ${data.lines} 行)`);
      const box = document.getElementById("log-content");
      if (box) {
        box.textContent = data.content || "(空)";
        box.scrollTop = box.scrollHeight;
      }
    }
  } catch {}
}

async function clearActiveLogs() {
  const label = activeLogSource === "openlist" ? "OpenList" : "PocketNAS";
  if (!confirm(`确定清空 ${label} 运行日志吗？`)) return;
  const endpoint = activeLogSource === "openlist" ? "/api/openlist/logs" : "/api/logs";
  const res = await fetch(endpoint, { method: "DELETE" }).catch(() => null);
  const data = await res?.json().catch(() => ({}));
  if (res?.ok) {
    showToast(data.message || "日志已清空");
    fetchLogs();
  } else {
    showToast(data.error || "清空日志失败");
  }
}

function switchLogSource(src) {
  activeLogSource = src === "openlist" ? "openlist" : "service";
  document.getElementById("btn-log-src-service")?.classList.toggle("active", activeLogSource === "service");
  document.getElementById("btn-log-src-openlist")?.classList.toggle("active", activeLogSource === "openlist");
  fetchLogs();
}

function bindEvents() {
  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.getAttribute("data-tab")));
  });
  document.querySelectorAll("[data-switch-tab]").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.getAttribute("data-switch-tab")));
  });
  document.querySelectorAll("[data-close-modal]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.getAttribute("data-close-modal");
      if (id === "modal-preview") closePreviewModal();
      else document.getElementById(id)?.classList.remove("show");
    });
  });

  const doRefresh = async () => {
    await fetchStatus();
    if (state.activeTab === "tab-files") {
      loadFileList();
      fetchOpenListStatus();
    } else if (state.activeTab === "tab-system") {
      fetchLogs();
    }
    showToast("已刷新实时数据");
  };
  document.getElementById("btn-theme-toggle")?.addEventListener("click", toggleTheme);
  document.getElementById("btn-mobile-theme")?.addEventListener("click", toggleTheme);
  document.getElementById("btn-refresh-now")?.addEventListener("click", doRefresh);
  document.getElementById("btn-mobile-refresh")?.addEventListener("click", doRefresh);

  const copyWebDAV = () => {
    const host = getEffectiveStarIP() || state.currentIP;
    copyText(`http://${host}:${state.currentConfig.alist_port || 5244}/dav`, "WebDAV 地址");
  };
  const copyFTP = () => {
    const host = getEffectiveStarIP() || state.currentIP;
    copyText(`ftp://${host}:${state.currentConfig.ftp_port || 2121}`, "FTP 地址");
  };
  document.getElementById("btn-copy-webdav")?.addEventListener("click", copyWebDAV);
  document.getElementById("quick-copy-webdav")?.addEventListener("click", copyWebDAV);
  document.getElementById("btn-copy-ftp")?.addEventListener("click", copyFTP);
  document.getElementById("quick-copy-ftp")?.addEventListener("click", copyFTP);

  document.getElementById("chip-lan-ip")?.addEventListener("click", () => copyText(state.currentIP, "局域网 IP"));
  document.getElementById("chip-star-ip")?.addEventListener("click", () => {
    const ip = getEffectiveStarIP();
    if (!ip) {
      switchTab("tab-remote");
      showToast("请先登录星空组网或配置虚拟 IP");
    } else {
      copyText(ip, "星空组网 IP");
    }
  });

  document.getElementById("btn-trigger-rescan")?.addEventListener("click", async () => {
    showToast("已触发后台存储扫描");
    await fetch("/api/storage/rescan", { method: "POST" }).catch(() => null);
    setTimeout(fetchStatus, 1000);
  });

  // OpenList manager
  document.getElementById("btn-ol-start")?.addEventListener("click", () => openlistAction("/api/openlist/start"));
  document.getElementById("btn-ol-stop")?.addEventListener("click", () => openlistAction("/api/openlist/stop"));
  document.getElementById("btn-ol-restart")?.addEventListener("click", () => openlistAction("/api/openlist/restart"));
  document.getElementById("btn-ol-install")?.addEventListener("click", () => {
    const mirror = document.getElementById("input-ol-mirror")?.value.trim() || "";
    openlistAction("/api/openlist/install", { mirror_prefix: mirror });
  });
  document.getElementById("btn-ol-setpass")?.addEventListener("click", () => {
    const pw = document.getElementById("input-ol-admin-pass")?.value || "";
    openlistAction("/api/openlist/password", { password: pw });
  });
  document.getElementById("chk-ol-autostart")?.addEventListener("change", async (e) => {
    const mirror = document.getElementById("input-ol-mirror")?.value.trim() || "";
    const res = await fetch("/api/openlist/config", {
      method: "PUT",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ auto_start: !!e.target.checked, mirror_prefix: mirror }),
    }).catch(() => null);
    if (res?.ok) showToast("OpenList 开机自启配置已保存");
  });

  // Clipboard
  document.getElementById("btn-clipboard-pull")?.addEventListener("click", () => pullClipboard(false));
  document.getElementById("btn-clipboard-push")?.addEventListener("click", pushClipboard);
  document.getElementById("btn-clipboard-copy")?.addEventListener("click", () => {
    copyText(document.getElementById("clipboard-textarea")?.value || "", "剪贴板文本");
  });

  // Remote provider switcher
  document.getElementById("btn-prov-starvpn")?.addEventListener("click", () => switchProvider("starvpn"));
  document.getElementById("btn-prov-tailscale")?.addEventListener("click", () => switchProvider("tailscale"));
  document.getElementById("btn-save-starvpn")?.addEventListener("click", async () => {
    state.currentConfig.ui.remote_access.starvpn.ip =
      document.getElementById("input-starvpn-ip")?.value.trim() || "";
    state.currentConfig.ui.remote_access.active_provider = "starvpn";
    await persistUIConfig("星空组网 IP 已保存");
  });
  document.getElementById("btn-save-tailscale")?.addEventListener("click", async () => {
    state.currentConfig.ui.remote_access.tailscale.ip =
      document.getElementById("input-tailscale-ip")?.value.trim() || "";
    state.currentConfig.ui.remote_access.active_provider = "tailscale";
    await persistUIConfig("Tailscale IP 已保存");
  });

  // Speedtest
  document.getElementById("btn-speedtest-run")?.addEventListener("click", handleSpeedtestToggle);

  // Logs & System control
  document.getElementById("btn-log-src-service")?.addEventListener("click", () => switchLogSource("service"));
  document.getElementById("btn-log-src-openlist")?.addEventListener("click", () => switchLogSource("openlist"));
  document.getElementById("btn-refresh-logs")?.addEventListener("click", fetchLogs);
  document.getElementById("btn-clear-logs")?.addEventListener("click", clearActiveLogs);
  document.getElementById("btn-restart-daemon")?.addEventListener("click", async () => {
    if (!confirm("确定重启 PocketNAS 守护进程吗？看门狗会在 2 秒内自动拉起。")) return;
    const res = await fetch("/api/system/restart", { method: "POST" }).catch(() => null);
    if (res?.ok) showToast("已发送平滑重启指令，2 秒后自动恢复");
  });
  document.getElementById("btn-reboot-device")?.addEventListener("click", async () => {
    if (!confirm("警告：确定要重启这台 Android 设备吗？")) return;
    const res = await fetch("/api/system/reboot", { method: "POST" }).catch(() => null);
    const data = await res?.json().catch(() => ({}));
    showToast(data?.message || data?.error || "已发送设备重启指令");
  });

  // Independent per-card Settings saves (crystal clear UX!)
  document.getElementById("btn-save-ftp")?.addEventListener("click", () => {
    saveSecurityPartial(
      {
        ftp_auth: {
          enabled: !!document.getElementById("chk-ftp-auth")?.checked,
          read_only: !!document.getElementById("chk-ftp-readonly")?.checked,
          username: document.getElementById("input-ftp-user")?.value.trim() || "pocketnas",
          password: document.getElementById("input-ftp-pass")?.value || "",
        },
      },
      "FTP 安全策略已保存并即时热生效"
    );
  });

  document.getElementById("btn-save-charge")?.addEventListener("click", () => {
    const rawMaxT = parseInt(document.getElementById("input-charge-temp-max")?.value, 10);
    const rawResT = parseInt(document.getElementById("input-charge-temp-resume")?.value, 10);
    saveSecurityPartial(
      {
        charge_limit: {
          enabled: !!document.getElementById("chk-charge-limit")?.checked,
          stop_percent: parseInt(document.getElementById("input-charge-stop")?.value, 10) || 80,
          resume_percent: parseInt(document.getElementById("input-charge-resume")?.value, 10) || 50,
          max_temp_c: Number.isFinite(rawMaxT) ? rawMaxT : 42,
          resume_temp_c: Number.isFinite(rawResT) ? rawResT : 36,
        },
      },
      "智能充电与温控保护策略已保存"
    );
  });

  document.getElementById("btn-save-webauth")?.addEventListener("click", () => {
    saveSecurityPartial(
      {
        web_auth: {
          enabled: !!document.getElementById("chk-web-auth")?.checked,
          password: document.getElementById("input-web-pass")?.value || "",
        },
      },
      "控制台访问锁已更新"
    );
  });

  document.getElementById("chk-show-smb")?.addEventListener("change", async (e) => {
    state.currentConfig.ui.services.visible.smb = !!e.target.checked;
    await persistUIConfig("SMB 显示偏好已保存");
  });

  // Config Backup Export / Import
  document.getElementById("btn-export-config")?.addEventListener("click", exportConfigBackup);
  const importInput = document.getElementById("input-import-config");
  document.getElementById("btn-import-config")?.addEventListener("click", () => {
    if (importInput) {
      importInput.value = "";
      importInput.click();
    }
  });
  importInput?.addEventListener("change", (e) => importConfigBackupFile(e.target.files?.[0]));

  // Modals: Custom Links & Services
  document.getElementById("btn-add-link")?.addEventListener("click", () => {
    document.getElementById("form-custom-link")?.reset();
    document.getElementById("cl-id").value = "";
    setText("cl-modal-title", "添加常用链接");
    document.getElementById("modal-custom-link")?.classList.add("show");
  });
  document.getElementById("form-custom-link")?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const id = document.getElementById("cl-id").value.trim();
    const name = document.getElementById("cl-name").value.trim();
    const url = document.getElementById("cl-url").value.trim();
    const desc = document.getElementById("cl-desc").value.trim();
    const links = (state.currentConfig.ui.remote_access.custom_links ||= []);
    if (id) {
      const idx = links.findIndex((l) => l.id === id);
      if (idx !== -1) links[idx] = { id, name, icon: "link", url, desc };
    } else {
      links.push({ id: `link_${Date.now()}`, name, icon: "link", url, desc });
    }
    if (await persistUIConfig("书签已保存")) {
      document.getElementById("modal-custom-link")?.classList.remove("show");
    }
  });

  document.getElementById("btn-add-service")?.addEventListener("click", () => {
    document.getElementById("form-custom-service")?.reset();
    document.getElementById("modal-custom-service")?.classList.add("show");
  });
  document.getElementById("form-custom-service")?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const port = parseInt(document.getElementById("cs-port").value, 10) || 0;
    const payload = {
      name: document.getElementById("cs-name").value.trim(),
      process: document.getElementById("cs-process").value.trim(),
      port,
      detect: "PROCESS_OR_PORT",
      web: true,
      web_url: document.getElementById("cs-weburl").value.trim() || `http://{ip}:${port}`,
      description: document.getElementById("cs-desc").value.trim(),
    };
    const res = await fetch("/api/services", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    }).catch(() => null);
    if (res?.ok) {
      showToast("自定义服务已添加");
      document.getElementById("modal-custom-service")?.classList.remove("show");
      fetchStatus();
    } else {
      showToast("添加失败");
    }
  });

  // Auth login & logout
  document.getElementById("form-auth-login")?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const pw = document.getElementById("auth-password-input")?.value || "";
    const errEl = document.getElementById("auth-error-msg");
    const res = await fetch("/api/auth/login", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ password: pw }),
    }).catch(() => null);
    if (res?.ok) {
      if (errEl) errEl.style.display = "none";
      document.getElementById("auth-password-input").value = "";
      document.getElementById("auth-overlay")?.classList.remove("show");
      await loadBackendConfig();
      renderRemoteAccessTab(true);
      startTelemetry();
    } else {
      const errData = await res?.json().catch(() => null);
      if (errEl) {
        errEl.textContent = errData?.message || "密码不正确，请重试";
        errEl.style.display = "block";
      }
    }
  });

  document.getElementById("btn-logout")?.addEventListener("click", async () => {
    disconnectSse();
    stopPolling();
    await fetch("/api/auth/logout", { method: "POST" }).catch(() => null);
    document.getElementById("auth-overlay")?.classList.add("show");
  });

  document.getElementById("btn-qr-console")?.addEventListener("click", () => {
    const host = getEffectiveStarIP() || state.currentIP;
    const port = state.currentConfig.port || 8080;
    openQrModal("NAS 控制台", `http://${host}:${port}`);
  });

  // Pause SSE when browser tab is hidden so the Android phone can enter Deep Eco Sleep
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      disconnectSse();
      stopPolling();
    } else {
      startTelemetry();
    }
  });

  // Delegated click handler (tap URL or buttons)
  document.addEventListener("click", async (e) => {
    const el = e.target.closest("[data-action]");
    if (!el) return;
    const action = el.getAttribute("data-action");
    if (action === "copy") {
      copyText(el.getAttribute("data-copy") || "", el.getAttribute("data-label") || "内容");
    } else if (action === "qr") {
      openQrModal(el.getAttribute("data-label") || "", el.getAttribute("data-url") || "");
    } else if (action === "edit-link") {
      const id = el.getAttribute("data-id");
      const target = (state.currentConfig.ui?.remote_access?.custom_links || []).find((l) => l.id === id);
      if (!target) return;
      document.getElementById("cl-id").value = target.id;
      document.getElementById("cl-name").value = target.name || "";
      document.getElementById("cl-url").value = target.url || "";
      document.getElementById("cl-desc").value = target.desc || "";
      setText("cl-modal-title", "编辑常用链接");
      document.getElementById("modal-custom-link")?.classList.add("show");
    } else if (action === "delete-link") {
      if (!confirm("确定删除此书签吗？")) return;
      const id = el.getAttribute("data-id");
      state.currentConfig.ui.remote_access.custom_links =
        (state.currentConfig.ui.remote_access.custom_links || []).filter((l) => l.id !== id);
      await persistUIConfig("书签已删除");
    } else if (action === "delete-service") {
      if (!confirm("确定删除该自定义服务吗？")) return;
      const id = el.getAttribute("data-id");
      const res = await fetch(`/api/services?id=${encodeURIComponent(id)}`, { method: "DELETE" }).catch(() => null);
      if (res?.ok) {
        showToast("已删除该服务");
        fetchStatus();
      }
    }
  });
}

function switchProvider(provider) {
  state.currentConfig.ui.remote_access.active_provider = provider;
  document.getElementById("btn-prov-starvpn")?.classList.toggle("active", provider === "starvpn");
  document.getElementById("btn-prov-tailscale")?.classList.toggle("active", provider === "tailscale");
  const ps = document.getElementById("panel-starvpn");
  const pt = document.getElementById("panel-tailscale");
  if (ps) ps.style.display = provider === "starvpn" ? "flex" : "none";
  if (pt) pt.style.display = provider === "tailscale" ? "flex" : "none";
  renderRemoteAccessTab(true);
}

document.addEventListener("DOMContentLoaded", async () => {
  initTheme();
  bindEvents();
  initFileBrowserEvents();
  initChartInteractions();
  initCommandPalette({
    switchTab,
    openQr: openQrModal,
    toggleTheme,
    triggerRescan: () => document.getElementById("btn-trigger-rescan")?.click(),
    exportConfig: exportConfigBackup,
    onCloseModals: closePreviewModal,
  });

  // Close any modal when clicking its dimmed backdrop
  document.querySelectorAll(".modal-mask").forEach((mask) => {
    mask.addEventListener("click", (e) => {
      if (e.target === mask) {
        if (mask.id === "modal-preview") closePreviewModal();
        else mask.classList.remove("show");
      }
    });
  });

  const authed = await checkAuthAndBoot();
  if (authed) {
    await loadBackendConfig();
    renderRemoteAccessTab(true);
    startTelemetry();
  }
});
