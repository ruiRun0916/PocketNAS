import { escapeHtml, setText, showToast } from "./utils.js";

let currentPath = "/";
let isLoading = false;

const PREVIEW_EXTS = new Set([
  "jpg", "jpeg", "png", "gif", "webp", "svg", "txt", "log", "md", "json", "pdf", "mp4", "webm", "mp3",
]);

function isPreviewable(name) {
  const dot = name.lastIndexOf(".");
  if (dot < 0) return false;
  return PREVIEW_EXTS.has(name.slice(dot + 1).toLowerCase());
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

export async function loadFileList(path = currentPath) {
  if (isLoading) return;
  isLoading = true;
  const list = document.getElementById("fm-list");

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
    renderBreadcrumbs(currentPath);
    setText("fm-root-desc", `${data.root || ""} · 共 ${data.entries?.length || 0} 项`);

    if (!list) return;
    const rows = [];

    if (data.parent) {
      rows.push(`
        <div class="item-row">
          <div class="item-main">
            <button class="fm-entry-btn fm-dir" data-fm-dir="${escapeHtml(data.parent)}">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><polyline points="15 18 9 12 15 6"></polyline></svg>
              <span>返回上一级</span>
            </button>
          </div>
        </div>
      `);
    }

    const entries = data.entries || [];
    if (!entries.length && !data.parent) {
      rows.push(`<div style="text-align:center; color:var(--fg-dim); padding:20px; font-size:12.5px;">目录为空，可直接拖拽或点击「上传文件」</div>`);
    } else if (!entries.length) {
      rows.push(`<div style="text-align:center; color:var(--fg-dim); padding:16px; font-size:12.5px;">此目录为空</div>`);
    } else {
      for (const item of entries) {
        if (item.is_dir) {
          rows.push(`
            <div class="item-row">
              <div class="item-main">
                <button class="fm-entry-btn fm-dir" data-fm-dir="${escapeHtml(item.path)}">
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"></path></svg>
                  <span>${escapeHtml(item.name)}</span>
                </button>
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
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"></path><polyline points="14 2 14 8 20 8"></polyline></svg>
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

  // Drag & drop upload on the panel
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

  // Delegated clicks inside file browser
  panel.addEventListener("click", async (e) => {
    const dirBtn = e.target.closest("[data-fm-dir]");
    if (dirBtn) {
      loadFileList(dirBtn.getAttribute("data-fm-dir") || "/");
      return;
    }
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
    }
  });
}
