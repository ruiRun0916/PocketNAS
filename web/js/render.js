import {
  CAT_META,
  getActiveRemoteIP,
  getEffectiveStarIP,
  getEffectiveTailscaleIP,
  isSmbVisible,
  state,
} from "./state.js";
import { escapeHtml, setText } from "./utils.js";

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

export function renderServicesTables(services) {
  const filtered = (services || []).filter((s) => !(s.id === "smb" && !isSmbVisible()));

  // 1. Overview table
  const ovBody = document.getElementById("overview-services-tbody");
  if (ovBody) {
    ovBody.innerHTML = filtered
      .map((s) => {
        const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
        const badgeCls = s.running ? "badge ok" : "badge warn";
        const statusTxt = s.running ? "运行中" : "未启动";
        const resTxt = s.pid ? `PID ${s.pid} · ${Number(s.rss_mb || 0).toFixed(1)} MB` : `:${s.port}`;
        return `
          <tr>
            <td>
              <div style="font-weight:500;">${escapeHtml(s.name)}</div>
              <div style="font-size:11.5px; color:var(--fg-dim);">${escapeHtml(s.description || "")}</div>
            </td>
            <td><span class="${badgeCls}">${statusTxt}</span></td>
            <td><code style="font-size:12px;">${escapeHtml(url)}</code></td>
            <td class="mono" style="font-size:12px; color:var(--fg-muted);">${escapeHtml(resTxt)}</td>
            <td>
              <div class="cell-actions">
                <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">复制</button>
                ${s.web ? `<a class="btn btn-sm btn-primary" href="${escapeHtml(url)}" target="_blank" rel="noopener">打开</a>` : ""}
              </div>
            </td>
          </tr>
        `;
      })
      .join("");
  }

  // 2. Files tab table
  const filesBody = document.getElementById("files-services-tbody");
  if (filesBody) {
    const ftpAuth = state.currentConfig.ftp_auth || {};
    filesBody.innerHTML = filtered
      .map((s) => {
        const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
        let extra = "";
        if (s.id === "ftp") {
          const authTag = ftpAuth.enabled ? `认证: ${ftpAuth.username}` : "匿名访问";
          const roTag = ftpAuth.read_only ? " · 只读" : " · 读写";
          extra = ` <span class="badge">${escapeHtml(authTag + roTag)}</span>`;
        }
        return `
          <tr>
            <td><span style="font-weight:500;">${escapeHtml(s.name)}</span>${extra}</td>
            <td style="color:var(--fg-muted);">${escapeHtml(s.description || "")}</td>
            <td><code style="font-size:12px;">${escapeHtml(url)}</code></td>
            <td>
              <div class="cell-actions">
                <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">复制地址</button>
                ${s.web ? `<a class="btn btn-sm btn-primary" href="${escapeHtml(url)}" target="_blank" rel="noopener">新窗口打开</a>` : ""}
                ${s.id === "fsend" ? `<a class="btn btn-sm" href="https://www.xiaolifaa.com/" target="_blank" rel="noopener">官网</a>` : ""}
              </div>
            </td>
          </tr>
        `;
      })
      .join("");
  }

  // 3. Settings custom services table
  const hubBody = document.getElementById("services-hub-tbody");
  if (hubBody) {
    hubBody.innerHTML = filtered
      .map((s) => {
        const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
        const badgeCls = s.running ? "badge ok" : "badge warn";
        return `
          <tr>
            <td><span style="font-weight:500;">${escapeHtml(s.name)}</span> <span class="mono" style="color:var(--fg-dim);">:${Number(s.port || 0)}</span></td>
            <td><span class="${badgeCls}">${s.running ? "运行中" : "已停止"}</span></td>
            <td class="mono" style="font-size:12px; color:var(--fg-muted);">${escapeHtml(url)}</td>
            <td>
              <div class="cell-actions">
                <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">复制</button>
                ${!s.builtin ? `<button class="btn btn-sm btn-danger" data-action="delete-service" data-id="${escapeHtml(s.id)}">删除</button>` : ""}
              </div>
            </td>
          </tr>
        `;
      })
      .join("");
  }
}

export function renderRemoteAccessTab(force = false) {
  const ra = state.currentConfig.ui?.remote_access || {};
  const effStarIP = getEffectiveStarIP();
  const effTsIP = getEffectiveTailscaleIP();
  const sig = JSON.stringify({
    effStarIP,
    effTsIP,
    cur: state.currentIP,
    smb: isSmbVisible(),
    prov: ra.active_provider,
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
      starBadge.textContent = !ra.starvpn?.ip && state.detectedStarIP ? `自动识别: ${effStarIP}` : `已绑定: ${effStarIP}`;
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

  renderEndpointsTable("starvpn-endpoints-tbody", effStarIP, "[未配置星空组网IP]");
  renderEndpointsTable("tailscale-endpoints-tbody", effTsIP, "[未配置Tailscale_IP]");
  renderCustomLinks(ra.custom_links || []);
}

function renderEndpointsTable(tbodyId, ipVal, placeholder) {
  const tbody = document.getElementById(tbodyId);
  if (!tbody) return;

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

  tbody.innerHTML = endpoints
    .map(
      (ep) => `
      <tr>
        <td style="font-weight:500;">${escapeHtml(ep.name)}</td>
        <td><code style="font-size:12px;">${escapeHtml(ep.url)}</code></td>
        <td>
          <div class="cell-actions">
            <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(ep.url)}" data-label="${escapeHtml(ep.name)}">复制</button>
            ${ep.open && isSet ? `<a class="btn btn-sm btn-primary" href="${escapeHtml(ep.url)}" target="_blank" rel="noopener">打开</a>` : ""}
          </div>
        </td>
      </tr>
    `
    )
    .join("");
}

function renderCustomLinks(links) {
  const tbody = document.getElementById("custom-links-tbody");
  if (!tbody) return;
  if (!links.length) {
    tbody.innerHTML = `<tr><td style="color:var(--fg-dim); text-align:center; padding:18px;">暂无自定义书签，点击右上角「+ 添加链接」创建</td></tr>`;
    return;
  }

  const starIp = getEffectiveStarIP() || state.currentIP;
  const tsIp = getEffectiveTailscaleIP() || state.currentIP;
  const remoteIp = getActiveRemoteIP();

  tbody.innerHTML = links
    .map((item) => {
      const realUrl = (item.url || "")
        .replace(/{remote_ip}/g, remoteIp)
        .replace(/{star_ip}/g, starIp)
        .replace(/{ts_ip}/g, tsIp)
        .replace(/{ip}/g, state.currentIP);
      return `
        <tr>
          <td>
            <div style="font-weight:500;">${escapeHtml(item.name)}</div>
            <div style="font-size:11.5px; color:var(--fg-dim);">${escapeHtml(item.desc || "")}</div>
          </td>
          <td><code style="font-size:12px;">${escapeHtml(realUrl)}</code></td>
          <td>
            <div class="cell-actions">
              <button class="btn btn-sm" data-action="copy" data-copy="${escapeHtml(realUrl)}" data-label="${escapeHtml(item.name)}">复制</button>
              <a class="btn btn-sm btn-primary" href="${escapeHtml(realUrl)}" target="_blank" rel="noopener">打开</a>
              <button class="btn btn-sm" data-action="edit-link" data-id="${escapeHtml(item.id)}">编辑</button>
              <button class="btn btn-sm btn-danger" data-action="delete-link" data-id="${escapeHtml(item.id)}">删除</button>
            </div>
          </td>
        </tr>
      `;
    })
    .join("");
}

export function renderSystemTab(data) {
  const clBody = document.getElementById("cpu-clusters-tbody");
  const clusters = data.cpu?.clusters || [];
  setText("cpu-gov-badge", data.cpu?.governor || "--");
  setText("selinux-badge", `SELinux: ${data.selinux || "--"}`);

  if (clBody) {
    if (!clusters.length) {
      clBody.innerHTML = `<tr><td colspan="4" style="color:var(--fg-dim); text-align:center;">未检测到独立多簇核心拓扑</td></tr>`;
    } else {
      clBody.innerHTML = clusters
        .map(
          (c) => `
          <tr>
            <td style="font-weight:500;">${escapeHtml(c.role || "Cluster")}</td>
            <td class="mono">${escapeHtml(c.microarch || c.core_model || "--")} × ${Number(c.cores || 0)}</td>
            <td class="mono">${escapeHtml(c.max_freq_ghz || "--")}</td>
            <td class="mono" style="text-align:right; font-weight:600;">${Number(c.usage_percent ?? c.usage ?? 0)}%</td>
          </tr>
        `
        )
        .join("");
    }
  }

  const hwBody = document.getElementById("hw-detail-tbody");
  if (hwBody) {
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
      ["网关 / MTU / MAC", `${data.network?.gateway || "--"} · MTU ${data.network?.mtu || "--"} · ${data.network?.mac || "--"}`],
      ["ZRAM / 缓存", `${data.memory?.zram || "--"} · 缓存 ${data.memory?.cached || "--"}`],
    ];
    hwBody.innerHTML = rows
      .map(
        ([k, v]) => `
        <tr>
          <td style="color:var(--fg-dim); width:136px;">${escapeHtml(k)}</td>
          <td class="mono" style="font-size:12px;">${escapeHtml(v)}</td>
        </tr>
      `
      )
      .join("");
  }
}
