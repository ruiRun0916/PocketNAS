import { getEffectiveStarIP, state } from "./state.js";
import { copyText, escapeHtml } from "./utils.js";

let isOpen = false;
let activeIndex = 0;
let filteredItems = [];
let callbacks = {};

function buildCommandItems() {
  const host = getEffectiveStarIP() || state.currentIP;
  const alistPort = state.currentConfig.alist_port || 5244;
  const ftpPort = state.currentConfig.ftp_port || 2121;
  const webPort = state.currentConfig.port || 8080;

  const items = [
    {
      group: "页面导航",
      title: "系统概览",
      sub: "KPI、存储分类、实时图表与服务状态",
      kbd: "1",
      run: () => callbacks.switchTab?.("tab-overview"),
    },
    {
      group: "页面导航",
      title: "文件服务与 Web 文件快传",
      sub: "目录浏览、上传下载、OpenList 与局域网剪贴板",
      kbd: "2",
      run: () => callbacks.switchTab?.("tab-files"),
    },
    {
      group: "页面导航",
      title: "远程互联与测速",
      sub: "星空组网、Tailscale、零拷贝测速与自定义书签",
      kbd: "3",
      run: () => callbacks.switchTab?.("tab-remote"),
    },
    {
      group: "页面导航",
      title: "系统拓扑与运行日志",
      sub: "核心簇负载、电池硬件参数、实时日志与重启",
      kbd: "4",
      run: () => callbacks.switchTab?.("tab-system"),
    },
    {
      group: "页面导航",
      title: "安全、充电保护与设置",
      sub: "FTP 认证与只读、防鼓包停充、Web 密码锁",
      kbd: "5",
      run: () => callbacks.switchTab?.("tab-settings"),
    },
    {
      group: "快捷操作",
      title: "扫码直连 NAS 控制台",
      sub: `http://${host}:${webPort}`,
      kbd: "QR",
      run: () => callbacks.openQr?.("NAS 控制台", `http://${host}:${webPort}`),
    },
    {
      group: "快捷操作",
      title: "复制 WebDAV 挂载地址",
      sub: `http://${host}:${alistPort}/dav`,
      run: () => copyText(`http://${host}:${alistPort}/dav`, "WebDAV 地址"),
    },
    {
      group: "快捷操作",
      title: "复制 FTP 连接地址",
      sub: `ftp://${host}:${ftpPort}`,
      run: () => copyText(`ftp://${host}:${ftpPort}`, "FTP 地址"),
    },
    {
      group: "快捷操作",
      title: "切换深色 / 浅色主题",
      sub: "即时切换工业极简深浅配色",
      run: () => callbacks.toggleTheme?.(),
    },
    {
      group: "快捷操作",
      title: "重新统计存储空间分类",
      sub: "后台异步扫描 8 类文件容量占比",
      run: () => callbacks.triggerRescan?.(),
    },
    {
      group: "快捷操作",
      title: "开始零拷贝网络测速",
      sub: "跳转到远程互联页并执行 Ping/下行/上行测速",
      run: () => {
        callbacks.switchTab?.("tab-remote");
        setTimeout(() => document.getElementById("btn-speedtest-run")?.click(), 80);
      },
    },
    {
      group: "快捷操作",
      title: "导出配置备份 (JSON)",
      sub: "不含密码的安全配置快照，便于换机或恢复",
      run: () => callbacks.exportConfig?.(),
    },
    {
      group: "项目与生态",
      title: "打开 PocketNAS GitHub 仓库",
      sub: "https://github.com/ruiRun0916/PocketNAS",
      run: () => window.open("https://github.com/ruiRun0916/PocketNAS", "_blank", "noopener"),
    },
    {
      group: "项目与生态",
      title: "查看 GitHub Releases 更新",
      sub: "https://github.com/ruiRun0916/PocketNAS/releases",
      run: () => window.open("https://github.com/ruiRun0916/PocketNAS/releases", "_blank", "noopener"),
    },
  ];

  for (const s of state.latestServices || []) {
    const url = (s.web_url || "").replace(/{ip}/g, state.currentIP);
    if (!url) continue;
    items.push({
      group: "运行服务",
      title: `${s.name} ${s.running ? "· 运行中" : "· 未启动"}`,
      sub: url,
      run: () => {
        if (s.web) window.open(url, "_blank", "noopener");
        else copyText(url, s.name);
      },
    });
  }

  return items;
}

function renderList(query = "") {
  const listEl = document.getElementById("cmd-list");
  if (!listEl) return;

  const q = query.trim().toLowerCase();
  const all = buildCommandItems();
  filteredItems = q
    ? all.filter(
        (it) =>
          it.title.toLowerCase().includes(q) ||
          it.sub.toLowerCase().includes(q) ||
          it.group.toLowerCase().includes(q)
      )
    : all;

  if (activeIndex >= filteredItems.length) activeIndex = 0;

  if (!filteredItems.length) {
    listEl.innerHTML = `<div class="cmd-empty">没有匹配「${escapeHtml(query)}」的命令或服务</div>`;
    return;
  }

  let lastGroup = "";
  const html = [];
  filteredItems.forEach((it, idx) => {
    if (it.group !== lastGroup) {
      lastGroup = it.group;
      html.push(`<div class="cmd-group">${escapeHtml(it.group)}</div>`);
    }
    html.push(`
      <button type="button" class="cmd-item${idx === activeIndex ? " active" : ""}" data-cmd-idx="${idx}">
        <div class="cmd-item-main">
          <div class="cmd-item-title">${escapeHtml(it.title)}</div>
          <div class="cmd-item-sub">${escapeHtml(it.sub)}</div>
        </div>
        ${it.kbd ? `<kbd class="kbd">${escapeHtml(it.kbd)}</kbd>` : ""}
      </button>
    `);
  });
  listEl.innerHTML = html.join("");
}

export function openCommandPalette() {
  const modal = document.getElementById("modal-cmd");
  const input = document.getElementById("cmd-input");
  if (!modal || !input) return;
  isOpen = true;
  activeIndex = 0;
  input.value = "";
  renderList("");
  modal.classList.add("show");
  requestAnimationFrame(() => input.focus());
}

export function closeCommandPalette() {
  const modal = document.getElementById("modal-cmd");
  if (modal) modal.classList.remove("show");
  isOpen = false;
}

function executeIndex(idx) {
  const item = filteredItems[idx];
  if (!item) return;
  closeCommandPalette();
  item.run();
}

export function initCommandPalette(cbs) {
  callbacks = cbs || {};
  const input = document.getElementById("cmd-input");
  const listEl = document.getElementById("cmd-list");

  document.getElementById("btn-cmd-palette")?.addEventListener("click", openCommandPalette);

  input?.addEventListener("input", () => {
    activeIndex = 0;
    renderList(input.value);
  });

  input?.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (filteredItems.length) {
        activeIndex = (activeIndex + 1) % filteredItems.length;
        renderList(input.value);
        listEl?.querySelector(".cmd-item.active")?.scrollIntoView({ block: "nearest" });
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (filteredItems.length) {
        activeIndex = (activeIndex - 1 + filteredItems.length) % filteredItems.length;
        renderList(input.value);
        listEl?.querySelector(".cmd-item.active")?.scrollIntoView({ block: "nearest" });
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      executeIndex(activeIndex);
    } else if (e.key === "Escape") {
      e.preventDefault();
      closeCommandPalette();
    }
  });

  listEl?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-cmd-idx]");
    if (!btn) return;
    executeIndex(parseInt(btn.getAttribute("data-cmd-idx"), 10));
  });

  // Global keyboard shortcuts: Cmd/Ctrl+K, Escape to close modals, 1-5 to switch tabs
  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (isOpen) closeCommandPalette();
      else openCommandPalette();
      return;
    }

    if (e.key === "Escape") {
      if (isOpen) {
        closeCommandPalette();
        return;
      }
      callbacks.onCloseModals?.();
      document.querySelectorAll(".modal-mask.show").forEach((m) => m.classList.remove("show"));
      return;
    }

    // Ignore single-key shortcuts when typing in inputs or when any modal is open
    const tag = (document.activeElement?.tagName || "").toLowerCase();
    if (tag === "input" || tag === "textarea" || tag === "select") return;
    if (isOpen || document.querySelector(".modal-mask.show") || document.getElementById("auth-overlay")?.classList.contains("show")) return;
    if (e.metaKey || e.ctrlKey || e.altKey) return;

    const tabMap = {
      "1": "tab-overview",
      "2": "tab-files",
      "3": "tab-remote",
      "4": "tab-system",
      "5": "tab-settings",
    };
    if (tabMap[e.key]) {
      callbacks.switchTab?.(tabMap[e.key]);
    }
  });
}
