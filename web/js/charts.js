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
    const y = h - (Math.min(100, Math.max(0, v)) / 100) * (h - 16) - 8;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#818cf8";
  ctx.lineWidth = 2.2;
  ctx.stroke();

  ctx.lineTo(w, h);
  ctx.lineTo(0, h);
  ctx.closePath();
  const grad = ctx.createLinearGradient(0, 0, 0, h);
  grad.addColorStop(0, "rgba(129, 140, 248, 0.28)");
  grad.addColorStop(1, "rgba(129, 140, 248, 0.0)");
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
    const y = h - (v / maxVal) * (h - 16) - 8;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#38bdf8";
  ctx.lineWidth = 2.2;
  ctx.stroke();

  ctx.beginPath();
  up.forEach((v, i) => {
    const x = i * step;
    const y = h - (v / maxVal) * (h - 16) - 8;
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = "#34d399";
  ctx.lineWidth = 1.8;
  ctx.stroke();
}
