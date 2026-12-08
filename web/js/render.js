import {
  CAT_META,
  OV_ID_MAPPING,
  SEG_CLASS_MAPPING,
  getActiveRemoteIP,
  getEffectiveStarIP,
  getEffectiveTailscaleIP,
  isSmbVisible,
  state,
} from "./state.js";
import { escapeHtml, setText } from "./utils.js";

export function renderCpuClusters(clusters) {
  const container = document.getElementById("cpu-clusters-container");
  if (!container) return;
  if (!clusters || !clusters.length) {
    container.innerHTML = `<div class="mini-stat-box"><span class="mini-stat-label">未检测到独立核心簇拓扑</span><span class="mini-stat-val">--</span></div>`;
    return;
  }
  container.innerHTML = clusters
    .map((c) => {
      const role = escapeHtml(c.role || "Cluster");
      const arch = escapeHtml(c.microarch || c.core_model || "ARM");
      const cores = escapeHtml(c.cores ?? "");
      const freq = escapeHtml(c.max_freq_ghz || "--");
      const usage = Number(c.usage_percent ?? c.usage ?? 0);
      return `
        <div class="mini-stat-box">
          <span class="mini-stat-label"><strong>${role}</strong> · ${arch} (${cores} 核)</span>
          <span class="mini-stat-val">${freq} · 负载 ${usage}%</span>
        </div>
      `;
    })
    .join("");
}

export function renderStorageCategories(sc, basicStorage) {
  const heroDesc = document.getElementById("storage-hero-desc");
  if (heroDesc) {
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
    heroDesc.textContent = `已用 ${usedStr}${usedPct ? ` (${usedPct})` : ""} · 可用 ${freeStr} · 总容量 ${totalStr}`;
  }

  const scanTag = document.getElementById("storage-scan-status-tag");
  if (scanTag) {
    scanTag.className = sc.is_scanning ? "badge-pill amber" : "badge-pill emerald";
    scanTag.textContent = sc.is_scanning ? "○ 正在统计..." : "● 已就绪";
  }

  const cats = sc.categories || [];
  const bar = document.getElementById("overview-storage-bar");

  cats.forEach((c) => {
    const catKey = c.id || c.key;
    const totalPct = c.percent !== undefined ? c.percent : c.percent_of_total || 0;
    const segClass = SEG_CLASS_MAPPING[catKey];
    if (bar && segClass) {
      const segEl = bar.querySelector("." + segClass);
      if (segEl) segEl.style.width = `${Math.max(0, totalPct)}%`;
    }
    const ovId = OV_ID_MAPPING[catKey];
    if (ovId) setText(ovId, c.size_format || "0 B");
  });

  const chartContainer = document.getElementById("storage-bar-chart");
  if (chartContainer && cats.length > 0) {
    const maxUsedPct = Math.max(5, ...cats.map((c) => c.used_percent ?? c.percent ?? 0));
    chartContainer.innerHTML = cats
      .map((c) => {
        const catKey = c.id || c.key;
        const meta = CAT_META[catKey] || {
          name: c.name || catKey,
          short: c.name || catKey,
          icon: "📁",
          color: c.color || "#64748b",
        };
        const usedPct = c.used_percent ?? c.percent ?? 0;
        const totalPct = c.percent ?? 0;
        const displayPct = usedPct > 0 ? usedPct : totalPct;
        const barHeightPct =
          displayPct > 0 ? Math.max(8, Math.min(100, (displayPct / maxUsedPct) * 100)) : 5;

        return `
          <div class="bar-col" title="${escapeHtml(meta.name)}: ${escapeHtml(c.size_format || "0 B")} (占已用空间 ${displayPct.toFixed(1)}%)">
            <span class="bar-pct-top">${displayPct.toFixed(1)}%</span>
            <div class="bar-pillar-wrap">
              <div class="bar-pillar-fill" style="height:${barHeightPct}%; background:${escapeHtml(meta.color)};"></div>
            </div>
            <span class="bar-col-label">${escapeHtml(meta.icon)} ${escapeHtml(meta.short)}</span>
            <span class="bar-col-size">${escapeHtml(c.size_format || "0 B")}</span>
          </div>
        `;
      })
      .join("");
  }

  const detailGrid = document.getElementById("storage-categories-detail-grid");
  if (detailGrid && cats.length > 0) {
    detailGrid.innerHTML = cats
      .map((c) => {
        const catKey = c.id || c.key;
        const meta = CAT_META[catKey] || {
          name: c.name || catKey,
          icon: "📁",
          color: c.color || "#64748b",
        };
        const usedPct = c.used_percent ?? c.percent ?? 0;
        const totalPct = c.percent ?? 0;
        return `
          <div class="service-item-card">
            <div class="srv-top">
              <div>
                <div class="srv-name">${escapeHtml(meta.icon)} ${escapeHtml(meta.name)}</div>
                <div class="srv-desc">文件数: ${Number(c.file_count || 0)} 个 · 占已用 ${usedPct.toFixed(1)}% (总盘 ${totalPct.toFixed(1)}%)</div>
              </div>
              <span class="mini-stat-val" style="color:${escapeHtml(meta.color)}; font-size:1rem;">${escapeHtml(c.size_format || "0 B")}</span>
            </div>
            <div class="progress-track" style="height:7px;">
              <div class="progress-fill" style="width:${Math.min(100, Math.max(2, usedPct))}%; background:${escapeHtml(meta.color)};"></div>
            </div>
          </div>
        `;
      })
      .join("");
  }
}

export function renderOverviewServices(services) {
  const container = document.getElementById("overview-services-grid");
  if (!container) return;

  const filtered = (services || []).filter((s) => !(s.id === "smb" && !isSmbVisible()));
  container.innerHTML = filtered
    .map((s) => {
      const badgeClass = s.running ? "emerald" : "amber";
      const statusTxt = s.running ? "● 运行中" : "○ 未启动";
      const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
      return `
        <div class="service-item-card">
          <div class="srv-top">
            <div>
              <div class="srv-name">${escapeHtml(s.name)}</div>
              <div class="srv-desc">${escapeHtml(s.description || `端口 :${s.port}`)}</div>
            </div>
            <span class="badge-pill ${badgeClass}" style="flex-shrink:0;">${statusTxt}</span>
          </div>
          <div class="srv-url-bar">
            <code title="${escapeHtml(url)}">${escapeHtml(url)}</code>
            <div class="srv-btn-group">
              <button class="btn-xs primary" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">复制</button>
              ${s.web ? `<a class="btn-xs" href="${escapeHtml(url)}" target="_blank" rel="noopener">打开 ↗</a>` : ""}
            </div>
          </div>
        </div>
      `;
    })
    .join("");
}

export function renderServicesHub(services) {
  const container = document.getElementById("services-hub-grid");
  if (!container) return;

  const filtered = (services || []).filter((s) => !(s.id === "smb" && !isSmbVisible()));
  container.innerHTML = filtered
    .map((s) => {
      const badgeClass = s.running ? "emerald" : "amber";
      const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
      return `
        <div class="service-item-card">
          <div class="srv-top">
            <div>
              <div class="srv-name">${escapeHtml(s.name)} <span style="font-family:var(--font-mono); font-size:0.78rem; color:var(--text-secondary);">:${Number(s.port || 0)}</span></div>
              <div class="srv-desc">PID: ${escapeHtml(s.pid || "--")} · 内存: ${Number(s.rss_mb || 0).toFixed(1)} MB · 运行: ${escapeHtml(s.uptime || "--")}</div>
            </div>
            <div style="display:flex; align-items:center; gap:6px;">
              <span class="badge-pill ${badgeClass}">${escapeHtml(s.status_text || "检测中")}</span>
              ${!s.builtin ? `<button class="btn-xs" style="color:var(--accent-rose);" data-action="delete-service" data-id="${escapeHtml(s.id)}">删除</button>` : ""}
            </div>
          </div>
          <div class="srv-url-bar">
            <code>${escapeHtml(url)}</code>
            <div class="srv-btn-group">
              <button class="btn-xs primary" data-action="copy" data-copy="${escapeHtml(url)}" data-label="${escapeHtml(s.name)}">复制</button>
              ${s.web ? `<a class="btn-xs" href="${escapeHtml(url)}" target="_blank" rel="noopener">打开 ↗</a>` : ""}
            </div>
          </div>
        </div>
      `;
    })
    .join("");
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

  if (!force && sig === state.lastRemoteRenderSig) {
    return;
  }
  state.lastRemoteRenderSig = sig;

  const starInput = document.getElementById("input-starvpn-ip");
  if (starInput && document.activeElement !== starInput) {
    starInput.value = ra.starvpn?.ip || "";
  }
  const tsInput = document.getElementById("input-tailscale-ip");
  if (tsInput && document.activeElement !== tsInput) {
    tsInput.value = ra.tailscale?.ip || state.currentConfig.ui?.tailscale?.ip || "";
  }

  const starBadge = document.getElementById("starvpn-detect-badge");
  const heroStarBadge = document.getElementById("hero-starvpn-badge");
  const heroStarIpVal = document.getElementById("hero-star-ip-val");

  if (effStarIP) {
    const isAuto = !ra.starvpn?.ip && !!state.detectedStarIP;
    if (starBadge) {
      starBadge.className = "badge-pill emerald";
      starBadge.textContent = isAuto ? `● 已自动识别: ${effStarIP}` : `● 已绑定: ${effStarIP}`;
    }
    if (heroStarBadge) {
      heroStarBadge.className = "badge-pill star";
      heroStarBadge.textContent = "✨ 星空组网已连接";
    }
    if (heroStarIpVal) heroStarIpVal.textContent = effStarIP;
  } else {
    if (starBadge) {
      starBadge.className = "badge-pill amber";
      starBadge.textContent = "○ 未检测到虚拟 IP";
    }
    if (heroStarBadge) {
      heroStarBadge.className = "badge-pill amber";
      heroStarBadge.textContent = "✨ 星空组网待配置";
    }
    if (heroStarIpVal) heroStarIpVal.textContent = "点击设置";
  }

  const tsBadge = document.getElementById("tailscale-detect-badge");
  if (tsBadge) {
    tsBadge.className = effTsIP ? "badge-pill emerald" : "badge-pill primary";
    tsBadge.textContent = effTsIP ? `● 在线: ${effTsIP}` : "○ 未设置";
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
  const alistPort = state.currentConfig.alist_port || 5244;
  const webPort = state.currentConfig.port || 8080;
  const ftpPort = state.currentConfig.ftp_port || 2121;

  const endpoints = [
    { id: "webdav", title: `📁 ${prefixName} WebDAV 挂载`, tag: "WebDAV", desc: "用于电脑映射网络磁盘或播放器直接连接", url: `http://${host}:${alistPort}/dav`, open: false },
    { id: "alist", title: `📂 ${prefixName} AList 文件管理`, tag: "网页端", desc: "在浏览器中浏览、下载与管理手机文件", url: `http://${host}:${alistPort}`, open: true },
    { id: "fsend", title: `⚡ ${prefixName} 文件闪传`, tag: "网页互传", desc: "浏览器直接查看手机相册、互传文件与文本", url: `http://${host}:2333`, open: true },
    { id: "ftp", title: `🔄 ${prefixName} FTP 文件传输`, tag: "FTP", desc: "通过 FTP 客户端直接读写手机内部存储", url: `ftp://${host}:${ftpPort}`, open: false },
    { id: "webui", title: `🌐 ${prefixName} NAS 控制台`, tag: "后台管理", desc: "远程查看存储空间、电池状态与管理服务", url: `http://${host}:${webPort}`, open: true },
  ];

  if (isSmbVisible()) {
    endpoints.push({
      id: "smb",
      title: `💻 ${prefixName} SMB 局域网共享`,
      tag: "SMB",
      desc: "Windows 网络邻居远程共享目录",
      url: `\\\\${host}\\PocketNAS`,
      open: false,
    });
  }

  container.innerHTML = endpoints
    .map(
      (ep) => `
      <div class="service-item-card">
        <div class="srv-top">
          <div>
            <div class="srv-name">${escapeHtml(ep.title)}</div>
            <div class="srv-desc">${escapeHtml(ep.desc)}</div>
          </div>
          <span class="badge-pill star" style="flex-shrink:0;">${escapeHtml(ep.tag)}</span>
        </div>
        <div class="srv-url-bar">
          <code title="${escapeHtml(ep.url)}">${escapeHtml(ep.url)}</code>
          <div class="srv-btn-group">
            <button class="btn-xs primary" data-action="copy" data-copy="${escapeHtml(ep.url)}" data-label="${escapeHtml(ep.title)}">复制</button>
            ${ep.open && isSet ? `<a class="btn-xs" href="${escapeHtml(ep.url)}" target="_blank" rel="noopener">打开 ↗</a>` : ""}
          </div>
        </div>
      </div>
    `
    )
    .join("");
}

function renderCustomLinks(links) {
  const container = document.getElementById("custom-links-container");
  if (!container) return;

  const starIp = getEffectiveStarIP() || state.currentIP;
  const tsIp = getEffectiveTailscaleIP() || state.currentIP;
  const remoteIp = getActiveRemoteIP();

  if (!links || links.length === 0) {
    container.innerHTML = `<div style="grid-column: 1 / -1; padding: 20px; text-align:center; color:var(--text-secondary);">暂无自定义链接，点击右上角「+ 添加链接」即可添加</div>`;
    return;
  }

  container.innerHTML = links
    .map((item) => {
      const realUrl = (item.url || "")
        .replace(/{remote_ip}/g, remoteIp)
        .replace(/{star_ip}/g, starIp)
        .replace(/{ts_ip}/g, tsIp)
        .replace(/{ip}/g, state.currentIP);
      return `
        <div class="service-item-card">
          <div class="srv-top">
            <div>
              <div class="srv-name">${escapeHtml(item.icon || "🌐")} ${escapeHtml(item.name)}</div>
              <div class="srv-desc">${escapeHtml(item.desc || "快捷链接")}</div>
            </div>
            <div class="srv-btn-group">
              <button class="btn-xs" data-action="edit-link" data-id="${escapeHtml(item.id)}">编辑</button>
              <button class="btn-xs" style="color:var(--accent-rose);" data-action="delete-link" data-id="${escapeHtml(item.id)}">删除</button>
            </div>
          </div>
          <div class="srv-url-bar">
            <code title="${escapeHtml(realUrl)}">${escapeHtml(realUrl)}</code>
            <div class="srv-btn-group">
              <button class="btn-xs primary" data-action="copy" data-copy="${escapeHtml(realUrl)}" data-label="${escapeHtml(item.name)}">复制</button>
              <a class="btn-xs" href="${escapeHtml(realUrl)}" target="_blank" rel="noopener">打开 ↗</a>
            </div>
          </div>
        </div>
      `;
    })
    .join("");
}

export function renderInlineFrameView(type) {
  const wrapper = document.getElementById(`${type}-view-wrapper`);
  if (!wrapper) return;
  const isEmbed = state.inlineFrameState[type];
  const targetUrl = type === "alist" ? state.alistUrl : state.fsendUrl;

  if (isEmbed) {
    wrapper.className = "iframe-container";
    wrapper.innerHTML = `<iframe src="${escapeHtml(targetUrl)}"></iframe>`;
    return;
  }

  wrapper.className = "";
  if (type === "alist") {
    wrapper.innerHTML = `
      <div class="step-box" style="align-items:center; text-align:center; padding:32px 20px; gap:12px;">
        <div style="font-size:2.2rem;">📂</div>
        <div style="font-size:1.05rem; font-weight:700;">AList 文件管理 (${escapeHtml(targetUrl)})</div>
        <div style="font-size:0.84rem; color:var(--text-secondary); max-width:460px;">建议在新窗口打开以获得完整的全屏文件浏览体验，也可点击「页内预览切换」在当前页面直接加载。</div>
        <div style="display:flex; gap:10px; flex-wrap:wrap; justify-content:center; margin-top:4px;">
          <a class="btn-primary-grad" href="${escapeHtml(targetUrl)}" target="_blank" rel="noopener">↗ 新窗口打开 AList</a>
          <button class="btn-soft" data-action="toggle-frame" data-target="alist">在当前页内加载</button>
        </div>
      </div>
    `;
  } else {
    wrapper.innerHTML = `
      <div class="step-box" style="align-items:center; text-align:center; padding:32px 20px; gap:12px;">
        <div style="font-size:2.2rem;">⚡</div>
        <div style="font-size:1.05rem; font-weight:700;">文件闪传 (${escapeHtml(targetUrl)})</div>
        <div style="font-size:0.84rem; color:var(--text-secondary); max-width:480px;">无需安装电脑客户端，在浏览器打开 <code>${escapeHtml(targetUrl)}</code> 即可分类查看手机照片、视频、文档并双向互传文件。</div>
        <div style="display:flex; gap:10px; flex-wrap:wrap; justify-content:center; margin-top:4px;">
          <a class="btn-primary-grad" href="${escapeHtml(targetUrl)}" target="_blank" rel="noopener">↗ 新窗口打开文件闪传</a>
          <button class="btn-soft" data-action="copy" data-copy="${escapeHtml(targetUrl)}" data-label="文件闪传地址">复制闪传地址</button>
          <button class="btn-soft" data-action="toggle-frame" data-target="fsend">在当前页内加载</button>
          <a class="btn-soft" href="https://www.xiaolifaa.com/" target="_blank" rel="noopener">访问文件闪传官网 ↗</a>
        </div>
      </div>
    `;
  }
}
