import { escapeHtml, setText, showToast } from "./utils.js";

let currentPath = "/";
let isLoading = false;
let lastListData = null;
let filterQuery = "";

const PREVIEW_EXTS = new Set([
  "jpg", "jpeg", "png", "gif", "webp", "svg", "txt", "log", "md", "json", "pdf", "mp4", "webm", "mp3",
]);
const IMG_EXTS = new Set(["jpg", "jpeg", "png", "gif", "webp", "svg", "heic", "bmp"]);
const VID_EXTS = new Set(["mp4", "mkv", "mov", "webm", "avi", "flv", "m4v"]);
const AUD_EXTS = new Set(["mp3", "flac", "wav", "aac", "ogg", "m4a"]);
const ARC_EXTS = new Set(["zip", "tar", "gz", "tgz", "7z", "rar", "xz", "apk"]);
const TXT_EXTS = new Set(["txt", "log", "md", "json", "yml", "yaml", "toml", "sh", "rs", "js", "css", "html", "pdf"]);

function getExt(name) {
  const dot = name.lastIndexOf(".");
  return dot < 0 ? "" : name.slice(dot + 1).toLowerCase();
}

function isPreviewable(name) {
  return PREVIEW_EXTS.has(getExt(name));
}

function fileIconSvg(name, isDir) {
  if (isDir) {
    return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#eab308" stroke-width="1.75"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"></path></svg>`;
  }
  const ext = getExt(name);
  if (IMG_EXTS.has(ext)) {
    return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#0ea5e9" stroke-width="1.75"><rect x="3" y="3" width="18" height="18" rx="2"></rect><circle cx="8.5" cy="8.5" r="1.5"></circle><polyline points="21 15 16 10 5 21"></polyline></svg>`;
  }
  if (VID_EXTS.has(ext)) {
    return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#3b82f6" stroke-width="1.75"><rect x="2" y="4" width="20" height="16" rx="2"></rect><polygon points="10 9 15 12 10 15 10 9"></polygon></svg>`;
  }
  if (AUD_EXTS.has(ext)) {
    return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#f43f5e" stroke-width="1.75"><path d="M9 18V5l12-2v13"></path><circle cx="6" cy="18" r="3"></circle><circle cx="18" cy="16" r="3"></circle></svg>`;
  }
  if (ARC_EXTS.has(ext)) {
    return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#14b8a6" stroke-width="1.75"><path d="M21 8v13H3V8"></path><path d="M1 3h22v5H1z"></path><path d="M10 12h4"></path></svg>`;
  }
  if (TXT_EXTS.has(ext)) {
    return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#10b981" stroke-width="1.75"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"></path><polyline points="14 2 14 8 20 8"></polyline><line x1="16" y1="13" x2="8" y2="13"></line><line x1="16" y1="17" x2="8" y2="17"></line></svg>`;
  }
  return `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"></path><polyline points="14 2 14 8 20 8"></polyline></svg>`;
}

function renderBreadcrumbs(path) {
  const wrap = document.getElementById("fm-breadcrumbs");
  if (!wrap) return;

  const segs = path.split("/").filter(Boolean);
  let html = `<button class="fm-crumb${segs.length === 0 ? " active" : ""}" data-fm-dir="/">根目录</button>`;
  let acc = "";
  for (let i = 0; i < segs.length; i++) {
    acc += "/" + segs[i];
    const isLast = i === segs.length - 1;
    html += `<span class="fm-sep">/</span><button class="fm-crumb${isLast ? " active" : ""}" data-fm-dir="${escapeHtml(acc)}">${escapeHtml(segs[i])}</button>`;
  }
  wrap.innerHTML = html;
}

function renderFileList() {
  const list = document.getElementById("fm-list");
  if (!list || !lastListData) return;

  const q = filterQuery.trim().toLowerCase();
  const allEntries = lastListData.entries || [];
  const entries = q ? allEntries.filter((e) => e.name.toLowerCase().includes(q)) : allEntries;

  const countText = q
    ? `${lastListData.root || ""} · 匹配 ${entries.length} / ${allEntries.length} 项`
    : `${lastListData.root || ""} · 共 ${allEntries.length} 项`;
  setText("fm-root-desc", countText);

  const rows = [];

  if (lastListData.parent && !q) {
    rows.push(`
      <div class="item-row">
        <div class="item-main">
          <button class="fm-entry-btn fm-dir" data-fm-dir="${escapeHtml(lastListData.parent)}">
            <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><polyline points="15 18 9 12 15 6"></polyline></svg>
            <span>返回上一级</span>
          </button>
        </div>
      </div>
    `);
  }

  if (!entries.length) {
    const emptyMsg = q
      ? `当前目录下未找到包含「${escapeHtml(filterQuery)}」的项目`
      : lastListData.parent
        ? "此目录为空"
        : "目录为空，可直接拖拽或点击「上传文件」";
    rows.push(`<div style="text-align:center; color:var(--fg-dim); padding:20px; font-size:12.5px;">${emptyMsg}</div>`);
  } else {
    for (const item of entries) {
      if (item.is_dir) {
        rows.push(`
          <div class="item-row">
            <div class="item-main" style="cursor:pointer;" data-fm-dir="${escapeHtml(item.path)}">
              <div class="fm-entry-btn fm-dir">
                ${fileIconSvg(item.name, true)}
                <span>${escapeHtml(item.name)}</span>
              </div>
              <div class="item-desc mono">目录 · ${escapeHtml(item.modified)}</div>
            </div>
            <div class="item-actions">
              <button class="btn btn-sm" data-fm-dir="${escapeHtml(item.path)}">进入</button>
              <button class="btn btn-sm btn-danger" data-fm-del="${escapeHtml(item.path)}" data-fm-name="${escapeHtml(item.name)}" data-fm-isdir="1">删除</button>
            </div>
          </div>
        `);
      } else {
        const dlUrl = `/api/files/download?path=${encodeURIComponent(item.path)}`;
        const inlineUrl = `${dlUrl}&inline=1`;
        rows.push(`
          <div class="item-row">
            <div class="item-main">
              <div class="fm-entry-btn">
                ${fileIconSvg(item.name, false)}
                <span style="word-break:break-all;">${escapeHtml(item.name)}</span>
              </div>
              <div class="item-desc mono">${escapeHtml(item.size_format)} · ${escapeHtml(item.modified)}</div>
            </div>
            <div class="item-actions">
              ${isPreviewable(item.name) ? `<a class="btn btn-sm" href="${inlineUrl}" target="_blank" rel="noopener">预览</a>` : ""}
              <a class="btn btn-sm btn-primary" href="${dlUrl}" download="${escapeHtml(item.name)}">下载</a>
              <button class="btn btn-sm btn-danger" data-fm-del="${escapeHtml(item.path)}" data-fm-name="${escapeHtml(item.name)}" data-fm-isdir="0">删除</button>
            </div>
          </div>
        `);
      }
    }
  }

  list.innerHTML = rows.join("");
}

export async function loadFileList(path = currentPath) {
  if (isLoading) return;
  isLoading = true;

  try {
    const res = await fetch(`/api/files/list?path=${encodeURIComponent(path)}&t=${Date.now()}`);
    if (res.status === 401) {
      document.getElementById("auth-overlay")?.classList.add("show");
      return;
    }
    const data = await res.json().catch(() => null);
    if (!res.ok || !data) {
      showToast(data?.error || "读取目录失败");
      return;
    }

    currentPath = data.path || "/";
    lastListData = data;
    filterQuery = "";
    const searchEl = document.getElementById("fm-search");
    if (searchEl) searchEl.value = "";
    renderBreadcrumbs(currentPath);
    renderFileList();
  } catch {
    showToast("读取目录网络异常");
  } finally {
    isLoading = false;
  }
}

function uploadSingleFile(file, onProgress) {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    const url = `/api/files/upload?path=${encodeURIComponent(currentPath)}&name=${encodeURIComponent(file.name)}`;
    xhr.open("POST", url, true);
    xhr.upload.onprogress = (e) => {
      if (e.lengthComputable && onProgress) {
        onProgress(Math.round((e.loaded / e.total) * 100));
      }
    };
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        resolve();
      } else {
        let msg = "上传失败";
        try {
          msg = JSON.parse(xhr.responseText)?.error || msg;
        } catch {}
        reject(new Error(msg));
      }
    };
    xhr.onerror = () => reject(new Error("网络中断"));
    xhr.send(file);
  });
}

async function handleUploadFiles(fileList) {
  const files = Array.from(fileList || []);
  if (!files.length) return;

  const progWrap = document.getElementById("fm-upload-progress");
  const progFill = document.getElementById("fm-upload-fill");
  const progLabel = document.getElementById("fm-upload-label");
  if (progWrap) progWrap.style.display = "flex";

  let okCount = 0;
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    if (progLabel) progLabel.textContent = `上传中 (${i + 1}/${files.length}): ${f.name} 0%`;
    if (progFill) progFill.style.width = "0%";
    try {
      await uploadSingleFile(f, (pct) => {
        if (progLabel) progLabel.textContent = `上传中 (${i + 1}/${files.length}): ${f.name} ${pct}%`;
        if (progFill) progFill.style.width = `${pct}%`;
      });
      okCount++;
    } catch (err) {
      showToast(`${f.name}: ${err.message || "上传失败"}`);
    }
  }

  if (progWrap) progWrap.style.display = "none";
  if (okCount > 0) {
    showToast(`成功上传 ${okCount} 个文件`);
    await loadFileList(currentPath);
  }
}

export function initFileBrowserEvents() {
  const panel = document.getElementById("fm-panel");
  if (!panel) return;

  document.getElementById("btn-fm-refresh")?.addEventListener("click", () => loadFileList(currentPath));

  document.getElementById("fm-search")?.addEventListener("input", (e) => {
    filterQuery = e.target.value || "";
    renderFileList();
  });

  document.getElementById("btn-fm-mkdir")?.addEventListener("click", async () => {
    const name = prompt("新建文件夹名称：");
    if (!name || !name.trim()) return;
    const res = await fetch("/api/files/mkdir", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ path: currentPath, name: name.trim() }),
    }).catch(() => null);
    const data = await res?.json().catch(() => ({}));
    if (res?.ok) {
      showToast("文件夹已创建");
      loadFileList(currentPath);
    } else {
      showToast(data?.error || "创建失败");
    }
  });

  const fileInput = document.getElementById("fm-file-input");
  document.getElementById("btn-fm-upload")?.addEventListener("click", () => {
    if (fileInput) {
      fileInput.value = "";
      fileInput.click();
    }
  });
  fileInput?.addEventListener("change", (e) => handleUploadFiles(e.target.files));

  panel.addEventListener("dragover", (e) => {
    e.preventDefault();
    panel.classList.add("fm-dragover");
  });
  panel.addEventListener("dragleave", (e) => {
    if (!panel.contains(e.relatedTarget)) panel.classList.remove("fm-dragover");
  });
  panel.addEventListener("drop", (e) => {
    e.preventDefault();
    panel.classList.remove("fm-dragover");
    if (e.dataTransfer?.files?.length) {
      handleUploadFiles(e.dataTransfer.files);
    }
  });

  panel.addEventListener("click", async (e) => {
    const delBtn = e.target.closest("[data-fm-del]");
    if (delBtn) {
      const targetPath = delBtn.getAttribute("data-fm-del");
      const name = delBtn.getAttribute("data-fm-name") || targetPath;
      const isDir = delBtn.getAttribute("data-fm-isdir") === "1";
      const tip = isDir
        ? `确定删除空目录「${name}」吗？（非空目录受保护无法删除）`
        : `确定永久删除文件「${name}」吗？`;
      if (!confirm(tip)) return;
      const res = await fetch(`/api/files?path=${encodeURIComponent(targetPath)}`, {
        method: "DELETE",
      }).catch(() => null);
      const data = await res?.json().catch(() => ({}));
      if (res?.ok) {
        showToast("已删除");
        loadFileList(currentPath);
      } else {
        showToast(data?.error || "删除失败");
      }
      return;
    }
    const dirBtn = e.target.closest("[data-fm-dir]");
    if (dirBtn) {
      loadFileList(dirBtn.getAttribute("data-fm-dir") || "/");
    }
  });
}
