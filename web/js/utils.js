export function escapeHtml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function setText(id, val) {
  const el = document.getElementById(id);
  if (el && el.textContent !== String(val)) {
    el.textContent = val;
  }
}

export function parseSpeedToKB(str) {
  if (!str) return 0;
  const num = parseFloat(str) || 0;
  if (str.includes("GB")) return num * 1048576;
  if (str.includes("MB")) return num * 1024;
  if (str.includes("KB")) return num;
  return num / 1024;
}

let toastTimer = null;
export function showToast(msg) {
  const toast = document.getElementById("toast");
  const textEl = document.getElementById("toast-text");
  if (!toast || !textEl) return;
  textEl.textContent = msg;
  toast.classList.add("show");
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.remove("show"), 2400);
}

export function safeHref(url) {
  const s = String(url ?? "").trim();
  if (!s) return "#";
  if (/^(https?:|ftp:|\/)/i.test(s)) return s;
  return "#";
}

export async function copyText(text, label = "内容") {
  if (!text || text === "--" || text.includes("[未配置") || text.includes("[请先")) {
    showToast("请先填写有效的 IP 地址");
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
    showToast(`已复制 ${label}: ${text}`);
  } catch {
    showToast("复制失败，请手动选择复制");
  }
}
