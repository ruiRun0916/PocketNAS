import {
  CAT_META,
  getActiveRemoteIP,
  getEffectiveStarIP,
  getEffectiveTailscaleIP,
  isSmbVisible,
  state,
} from "./state.js";
import { escapeHtml, safeHref, setText } from "./utils.js";

export function renderStorageCategories(sc, basicStorage) {
  const usedStr =
    sc.total_used_format && sc.total_used_format !== "--"
      ? sc.total_used_format
      : basicStorage?.used || "--";
  const freeStr =
    sc.total_free_format && sc.total_free_format !== "--"
      ? sc.total_free_format
      : basicStorage?.free || "--";
  const totalStr =
    sc.total_size_format && sc.total_size_format !== "--"
      ? sc.total_size_format
      : basicStorage?.total || "--";
  const usedPct =
    sc.used_percent > 0
      ? `${sc.used_percent.toFixed(1)}%`
      : basicStorage?.percent
        ? `${basicStorage.percent}%`
        : "";
  setText(
    "storage-hero-desc",
    `已用 ${usedStr}${usedPct ? ` (${usedPct})` : ""} · 可用 ${freeStr} · 总容量 ${totalStr}`
  );

  const scanTag = document.getElementById("storage-scan-status-tag");
  if (scanTag) {
    scanTag.className = sc.is_scanning ? "badge warn" : "badge ok";
    scanTag.textContent = sc.is_scanning ? "扫描中" : "已就绪";
  }

  const cats = sc.categories || [];
  const bar = document.getElementById("overview-storage-bar");
  const legend = document.getElementById("storage-legend-grid");
  if (!bar || !legend || !cats.length) return;

  bar.innerHTML = cats
    .map((c) => {
      const meta = CAT_META[c.id] || { name: c.name || c.id, color: c.color || "#71717a" };
      const pct = Math.max(0, Number(c.percent || 0));
      return `<div class="storage-seg" style="width:${pct}%; background:${escapeHtml(meta.color)};" title="${escapeHtml(meta.name)}: ${escapeHtml(c.size_format || "0 B")} (${pct.toFixed(1)}%)"></div>`;
    })
    .join("");

  legend.innerHTML = cats
    .map((c) => {
      const meta = CAT_META[c.id] || { name: c.name || c.id, color: c.color || "#71717a" };
      const pct = Number(c.used_percent ?? c.percent ?? 0);
      return `
        <div class="legend-item">
          <div class="legend-top">
            <span class="legend-name"><span class="swatch" style="background:${escapeHtml(meta.color)};"></span>${escapeHtml(meta.name)}</span>
            <span class="mono">${pct.toFixed(1)}%</span>
          </div>
          <div class="legend-val">${escapeHtml(c.size_format || "0 B")}</div>
        </div>
      `;
    })
    .join("");
}

function buildServiceRow(s, { showResources = false, showDelete = false } = {}) {
  const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
  const href = safeHref(url);
  const badgeCls = s.running ? "badge ok" : "badge warn";
  const statusTxt = s.running ? "运行中" : "未启动";

  let extraBadge = "";
  if (s.id === "ftp") {
    const ftpAuth = state.currentConfig.ftp_auth || {};
    const authTag = ftpAuth.enabled ? `认证:${ftpAuth.username}` : "匿名";
    const roTag = ftpAuth.read_only ? "只读" : "读写";
    extraBadge = `<span class="badge">${escapeHtml(`${authTag} · ${roTag}`)}</span>`;
  } else if (showResources && s.pid) {
    extraBadge = `<span class="badge">PID ${s.pid} · ${Number(s.rss_mb || 0).toFixed(1)} MB</span>`;
  }

  return `
    <div class="item-row">
      <div class="item-main">
        <div class="item-head">
          <span class="item-name">${escapeHtml(s.name)}</span>
          <span class="${badgeCls}">${statusTxt}</span>
          ${extraBadge}
        </div>
        ${s.description ? `<div class="item-desc">${escapeHtml(s.description)}</div>` : ""}
        <div class="item-url" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}" title="点击复制">${escapeHtml(url)}</div>
      </div>
      <div class="item-actions">
        <button class="btn btn-sm" data-action="qr" data-url="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">扫码</button>
        <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">复制</button>
        ${s.web && href !== "#" ? `<a class="btn btn-sm btn-primary" href="${escapeHtml(href)}" target="_blank" rel="noopener">打开</a>` : ""}
        ${showDelete && !s.builtin ? `<button class="btn btn-sm btn-danger" data-action="delete-service" data-id="${escapeHtml(s.id)}">删除</button>` : ""}
      </div>
    </div>
  `;
}

export function renderServicesLists(services) {
  const filtered = (services || []).filter((s) => !(s.id === "smb" && !isSmbVisible()));

  const ovList = document.getElementById("overview-services-list");
  if (ovList) {
    ovList.innerHTML = filtered.map((s) => buildServiceRow(s, { showResources: true })).join("");
  }

  const filesList = document.getElementById("files-services-list");
  if (filesList) {
    filesList.innerHTML = filtered.map((s) => buildServiceRow(s)).join("");
  }

  const hubList = document.getElementById("services-hub-list");
  if (hubList) {
    hubList.innerHTML = filtered.map((s) => buildServiceRow(s, { showDelete: true })).join("");
  }
}

export function renderRemoteAccessTab(force = false) {
  const ra = state.currentConfig.ui?.remote_access || {};
  const prov = ra.active_provider || "starvpn";
  const effStarIP = getEffectiveStarIP();
  const effTsIP = getEffectiveTailscaleIP();
  const sig = JSON.stringify({
    effStarIP,
    effTsIP,
    cur: state.currentIP,
    smb: isSmbVisible(),
    prov,
    links: ra.custom_links,
  });

  if (!force && sig === state.lastRemoteSig) return;
  state.lastRemoteSig = sig;

  const starInput = document.getElementById("input-starvpn-ip");
  if (starInput && document.activeElement !== starInput) starInput.value = ra.starvpn?.ip || "";
  const tsInput = document.getElementById("input-tailscale-ip");
  if (tsInput && document.activeElement !== tsInput) tsInput.value = ra.tailscale?.ip || "";

  const starDot = document.getElementById("star-ip-dot");
  const starBadge = document.getElementById("starvpn-detect-badge");
  if (effStarIP) {
    setText("hero-star-ip-val", effStarIP);
    if (starDot) starDot.className = "dot ok";
    if (starBadge) {
      starBadge.className = "badge ok";
      starBadge.textContent =
        !ra.starvpn?.ip && state.detectedStarIP ? `自动识别: ${effStarIP}` : `已绑定: ${effStarIP}`;
    }
  } else {
    setText("hero-star-ip-val", "未配置");
    if (starDot) starDot.className = "dot warn";
    if (starBadge) {
      starBadge.className = "badge warn";
      starBadge.textContent = "未检测到虚拟 IP";
    }
  }

  const tsBadge = document.getElementById("tailscale-detect-badge");
  if (tsBadge) {
    tsBadge.className = effTsIP ? "badge ok" : "badge";
    tsBadge.textContent = effTsIP ? `在线: ${effTsIP}` : "未设置";
  }

  const activeIP = prov === "tailscale" ? effTsIP : effStarIP;
  const placeholder = prov === "tailscale" ? "[未配置Tailscale_IP]" : "[未配置星空组网IP]";
  renderRemoteEndpoints(activeIP, placeholder);
  renderCustomLinks(ra.custom_links || []);
}

function renderRemoteEndpoints(ipVal, placeholder) {
  const list = document.getElementById("remote-endpoints-list");
  if (!list) return;

  const isSet = ipVal.trim().length > 0;
  const host = isSet ? ipVal.trim() : placeholder;
  const alistPort = state.currentConfig.alist_port || 5244;
  const webPort = state.currentConfig.port || 8080;
  const ftpPort = state.currentConfig.ftp_port || 2121;

  const endpoints = [
    { name: "远程 WebDAV 挂载", url: `http://${host}:${alistPort}/dav`, open: false },
    { name: "远程 AList 文件管理", url: `http://${host}:${alistPort}`, open: true },
    { name: "远程文件闪传", url: `http://${host}:2333`, open: true },
    { name: "远程 FTP 传输", url: `ftp://${host}:${ftpPort}`, open: false },
    { name: "远程 NAS 控制台", url: `http://${host}:${webPort}`, open: true },
  ];
  if (isSmbVisible()) {
    endpoints.push({ name: "远程 SMB 共享", url: `\\\\${host}\\PocketNAS`, open: false });
  }

  list.innerHTML = endpoints
    .map(
      (ep) => `
      <div class="item-row">
        <div class="item-main">
          <div class="item-name">${escapeHtml(ep.name)}</div>
          <div class="item-url" data-action="copy" data-copy="${escapeHtml(ep.url)}" data-label="${escapeHtml(ep.name)}">${escapeHtml(ep.url)}</div>
        </div>
        <div class="item-actions">
          ${isSet ? `<button class="btn btn-sm" data-action="qr" data-url="${escapeHtml(ep.url)}" data-label="${escapeHtml(ep.name)}">扫码</button>` : ""}
          <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(ep.url)}" data-label="${escapeHtml(ep.name)}">复制</button>
          ${ep.open && isSet && safeHref(ep.url) !== "#" ? `<a class="btn btn-sm btn-primary" href="${escapeHtml(safeHref(ep.url))}" target="_blank" rel="noopener">打开</a>` : ""}
        </div>
      </div>
    `
    )
    .join("");
}

function renderCustomLinks(links) {
  const list = document.getElementById("custom-links-list");
  if (!list) return;
  if (!links.length) {
    list.innerHTML = `<div style="color:var(--fg-dim); text-align:center; padding:18px; font-size:12.5px;">暂无自定义书签，点击右上角「+ 添加链接」创建</div>`;
    return;
  }

  const starIp = getEffectiveStarIP() || state.currentIP;
  const tsIp = getEffectiveTailscaleIP() || state.currentIP;
  const remoteIp = getActiveRemoteIP();

  list.innerHTML = links
    .map((item) => {
      const realUrl = (item.url || "")
        .replace(/{remote_ip}/g, remoteIp)
        .replace(/{star_ip}/g, starIp)
        .replace(/{ts_ip}/g, tsIp)
        .replace(/{ip}/g, state.currentIP);
      const href = safeHref(realUrl);
      return `
        <div class="item-row">
          <div class="item-main">
            <div class="item-name">${escapeHtml(item.name)}</div>
            ${item.desc ? `<div class="item-desc">${escapeHtml(item.desc)}</div>` : ""}
            <div class="item-url" data-action="copy" data-copy="${escapeHtml(realUrl)}" data-label="${escapeHtml(item.name)}">${escapeHtml(realUrl)}</div>
          </div>
          <div class="item-actions">
            <button class="btn btn-sm" data-action="qr" data-url="${escapeHtml(realUrl)}" data-label="${escapeHtml(item.name)}">扫码</button>
            <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(realUrl)}" data-label="${escapeHtml(item.name)}">复制</button>
            ${href !== "#" ? `<a class="btn btn-sm btn-primary" href="${escapeHtml(href)}" target="_blank" rel="noopener">打开</a>` : ""}
            <button class="btn btn-sm" data-action="edit-link" data-id="${escapeHtml(item.id)}">编辑</button>
            <button class="btn btn-sm btn-danger" data-action="delete-link" data-id="${escapeHtml(item.id)}">删除</button>
          </div>
        </div>
      `;
    })
    .join("");
}

export function renderSystemTab(data) {
  const clList = document.getElementById("cpu-clusters-list");
  const clusters = data.cpu?.clusters || [];
  setText("cpu-gov-badge", data.cpu?.governor || "--");
  setText("selinux-badge", `SELinux: ${data.selinux || "--"}`);

  if (clList) {
    if (!clusters.length) {
      clList.innerHTML = `<div style="color:var(--fg-dim); text-align:center; padding:16px; font-size:12.5px;">未检测到独立多簇核心拓扑</div>`;
    } else {
      clList.innerHTML = clusters
        .map(
          (c) => `
          <div class="kv-row">
            <div>
              <div style="font-weight:500;">${escapeHtml(c.role || "Cluster")}</div>
              <div class="mono" style="font-size:11.5px; color:var(--fg-dim);">${escapeHtml(c.microarch || c.core_model || "--")} × ${Number(c.cores || 0)} · ${escapeHtml(c.max_freq_ghz || "--")}</div>
            </div>
            <span class="badge">${Number(c.usage_percent ?? c.usage ?? 0)}%</span>
          </div>
        `
        )
        .join("");
    }
  }

  const hwList = document.getElementById("hw-detail-list");
  if (hwList) {
    const b = data.battery || {};
    const capStr =
      b.health_energy_wh > 0
        ? `${Number(b.health_energy_wh).toFixed(1)} Wh / ${b.health_capacity_mah} mAh (${b.health_percent || "--"})`
        : "--";
    const rows = [
      ["设备型号", `${data.device?.market_name || "--"} (${data.device?.android_version || "--"})`],
      ["芯片 / GPU", `${data.cpu?.model || "--"} · ${data.cpu?.gpu_model || "--"}`],
      ["内核版本", data.kernel || "--"],
      ["电池实际容量", `${capStr} · 循环 ${b.cycle_count || "--"}`],
      ["电压 / 电流 / 温度", `${b.voltage || "--"} / ${b.current || "--"} / ${b.temperature || "--"}°C`],
      ["网关 / MTU", `${data.network?.gateway || "--"} · MTU ${data.network?.mtu || "--"}`],
      ["ZRAM / 缓存", `${data.memory?.zram || "--"} · 缓存 ${data.memory?.cached || "--"}`],
    ];
    hwList.innerHTML = rows
      .map(
        ([k, v]) => `
        <div class="kv-row">
          <span class="kv-key">${escapeHtml(k)}</span>
          <span class="kv-val">${escapeHtml(v)}</span>
        </div>
      `
      )
      .join("");
  }
}
