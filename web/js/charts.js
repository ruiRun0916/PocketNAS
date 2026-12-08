import { state } from "./state.js";

function setupCanvas(id) {
  const canvas = document.getElementById(id);
  if (!canvas) return null;
  const rect = canvas.parentElement.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return null;
  const dpr = window.devicePixelRatio || 1;
  canvas.width = rect.width * dpr;
  canvas.height = rect.height * dpr;
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);
  ctx.clearRect(0, 0, rect.width, rect.height);

  // Subtle horizontal hairline grid (Beszel style)
  const isLight = document.documentElement.getAttribute("data-theme") === "light";
  ctx.strokeStyle = isLight ? "rgba(0,0,0,0.06)" : "rgba(255,255,255,0.06)";
  ctx.lineWidth = 1;
  for (let i = 1; i <= 3; i++) {
    const y = Math.round((rect.height / 4) * i) + 0.5;
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(rect.width, y);
    ctx.stroke();
  }
  return { ctx, w: rect.width, h: rect.height };
}

export function drawCpuChart() {
  const res = setupCanvas("cpu-chart");
  if (!res) return;
  const { ctx, w, h } = res;
  const pts = state.cpuHistory.length >= 2 ? state.cpuHistory : [0, 0];

  const step = w / (pts.length - 1);
  ctx.beginPath();
  pts.forEach((v, i) => {
    const x = i * step;
    const y = h - (Math.min(100, Math.max(0, v)) / 100) * (h - 14) - 7;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#3b82f6";
  ctx.lineWidth = 1.75;
  ctx.stroke();

  ctx.lineTo(w, h);
  ctx.lineTo(0, h);
  ctx.closePath();
  const grad = ctx.createLinearGradient(0, 0, 0, h);
  grad.addColorStop(0, "rgba(59, 130, 246, 0.16)");
  grad.addColorStop(1, "rgba(59, 130, 246, 0.0)");
  ctx.fillStyle = grad;
  ctx.fill();
}

export function drawNetChart() {
  const res = setupCanvas("net-chart");
  if (!res) return;
  const { ctx, w, h } = res;
  const down = state.netDownHistory.length >= 2 ? state.netDownHistory : [0, 0];
  const up = state.netUpHistory.length >= 2 ? state.netUpHistory : [0, 0];

  const maxVal = Math.max(10, ...down, ...up);
  const step = w / (down.length - 1);

  ctx.beginPath();
  down.forEach((v, i) => {
    const x = i * step;
    const y = h - (v / maxVal) * (h - 14) - 7;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#3b82f6";
  ctx.lineWidth = 1.75;
  ctx.stroke();

  ctx.beginPath();
  up.forEach((v, i) => {
    const x = i * step;
    const y = h - (v / maxVal) * (h - 14) - 7;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#22c55e";
  ctx.lineWidth = 1.5;
  ctx.stroke();
}
