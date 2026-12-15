import { state } from "./state.js";

const hoverState = {
  "cpu-chart": { active: false, x: 0 },
  "net-chart": { active: false, x: 0 },
};

function formatNetAxis(kb) {
  if (kb >= 1024) return `${(kb / 1024).toFixed(1)} MB/s`;
  return `${Math.round(kb)} KB/s`;
}

function drawSmoothPath(ctx, points) {
  if (points.length < 2) return;
  ctx.moveTo(points[0].x, points[0].y);
  for (let i = 0; i < points.length - 1; i++) {
    const p0 = points[i];
    const p1 = points[i + 1];
    const mx = (p0.x + p1.x) / 2;
    ctx.bezierCurveTo(mx, p0.y, mx, p1.y, p1.x, p1.y);
  }
}

function setupCanvas(id, yLabels) {
  const canvas = document.getElementById(id);
  if (!canvas) return null;
  const rect = canvas.parentElement.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return null;

  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);
  ctx.clearRect(0, 0, rect.width, rect.height);

  const isLight = document.documentElement.getAttribute("data-theme") === "light";
  const gridColor = isLight ? "rgba(9,9,11,0.06)" : "rgba(255,255,255,0.055)";
  const labelColor = isLight ? "rgba(82,82,91,0.75)" : "rgba(161,161,170,0.65)";

  const padTop = 10;
  const padBottom = 8;
  const plotH = rect.height - padTop - padBottom;

  ctx.font = '10px ui-monospace, "SF Mono", Menlo, Consolas, monospace';
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";

  const rows = 3;
  for (let i = 0; i <= rows; i++) {
    const y = Math.round(padTop + (plotH / rows) * i) + 0.5;
    ctx.strokeStyle = gridColor;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(rect.width, y);
    ctx.stroke();

    if (yLabels && yLabels[i] != null) {
      ctx.fillStyle = labelColor;
      ctx.fillText(yLabels[i], rect.width - 2, y - (i === 0 ? -7 : 7));
    }
  }

  return { ctx, w: rect.width, h: rect.height, padTop, padBottom, plotH, isLight };
}

function drawCrosshair(ctx, w, h, x, isLight, lines) {
  const cx = Math.round(x) + 0.5;
  ctx.save();
  ctx.strokeStyle = isLight ? "rgba(9,9,11,0.22)" : "rgba(250,250,250,0.22)";
  ctx.lineWidth = 1;
  ctx.setLineDash([3, 3]);
  ctx.beginPath();
  ctx.moveTo(cx, 4);
  ctx.lineTo(cx, h - 4);
  ctx.stroke();
  ctx.setLineDash([]);

  // Floating tooltip pill
  ctx.font = '11px ui-monospace, "SF Mono", Menlo, Consolas, monospace';
  const maxTextW = Math.max(...lines.map((l) => ctx.measureText(l.text).width));
  const boxW = maxTextW + 24;
  const boxH = lines.length * 16 + 10;
  let bx = cx + 10;
  if (bx + boxW > w - 4) bx = cx - boxW - 10;
  if (bx < 4) bx = 4;
  const by = 8;

  ctx.fillStyle = isLight ? "rgba(255,255,255,0.95)" : "rgba(24,24,27,0.95)";
  ctx.strokeStyle = isLight ? "rgba(228,228,231,1)" : "rgba(63,63,70,1)";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.roundRect(bx, by, boxW, boxH, 6);
  ctx.fill();
  ctx.stroke();

  ctx.textAlign = "left";
  ctx.textBaseline = "middle";
  lines.forEach((l, idx) => {
    const ly = by + 13 + idx * 16;
    ctx.fillStyle = l.color;
    ctx.beginPath();
    ctx.arc(bx + 9, ly, 3, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = isLight ? "#09090b" : "#fafafa";
    ctx.fillText(l.text, bx + 17, ly);
  });
  ctx.restore();
}

export function drawCpuChart() {
  const res = setupCanvas("cpu-chart", ["100%", "66%", "33%", null]);
  if (!res) return;
  const { ctx, w, h, padTop, plotH, isLight } = res;
  const pts = state.cpuHistory.length >= 2 ? state.cpuHistory : [0, 0];

  const step = w / (pts.length - 1);
  const coords = pts.map((v, i) => ({
    x: i * step,
    y: padTop + plotH - (Math.min(100, Math.max(0, v)) / 100) * plotH,
    v,
  }));

  const last = coords[coords.length - 1];
  const strokeColor = last.v >= 85 ? "#ef4444" : last.v >= 65 ? "#eab308" : "#3b82f6";
  const fillRgb = last.v >= 85 ? "239, 68, 68" : last.v >= 65 ? "234, 179, 8" : "59, 130, 246";

  // Area fill
  ctx.beginPath();
  drawSmoothPath(ctx, coords);
  ctx.lineTo(w, padTop + plotH);
  ctx.lineTo(0, padTop + plotH);
  ctx.closePath();
  const grad = ctx.createLinearGradient(0, padTop, 0, padTop + plotH);
  grad.addColorStop(0, `rgba(${fillRgb}, 0.18)`);
  grad.addColorStop(1, `rgba(${fillRgb}, 0.0)`);
  ctx.fillStyle = grad;
  ctx.fill();

  // Stroke
  ctx.beginPath();
  drawSmoothPath(ctx, coords);
  ctx.strokeStyle = strokeColor;
  ctx.lineWidth = 1.8;
  ctx.stroke();

  // Terminal live dot
  ctx.fillStyle = strokeColor;
  ctx.beginPath();
  ctx.arc(last.x - 1, last.y, 2.8, 0, Math.PI * 2);
  ctx.fill();

  // Hover crosshair
  const hs = hoverState["cpu-chart"];
  if (hs.active && coords.length >= 2) {
    const idx = Math.min(coords.length - 1, Math.max(0, Math.round(hs.x / step)));
    const pt = coords[idx];
    ctx.fillStyle = strokeColor;
    ctx.beginPath();
    ctx.arc(pt.x, pt.y, 3.8, 0, Math.PI * 2);
    ctx.fill();
    drawCrosshair(ctx, w, h, pt.x, isLight, [
      { color: strokeColor, text: `CPU ${Math.round(pt.v)}%` },
    ]);
  }
}

export function drawNetChart() {
  const down = state.netDownHistory.length >= 2 ? state.netDownHistory : [0, 0];
  const up = state.netUpHistory.length >= 2 ? state.netUpHistory : [0, 0];
  const maxVal = Math.max(16, ...down, ...up);

  const res = setupCanvas("net-chart", [
    formatNetAxis(maxVal),
    formatNetAxis((maxVal * 2) / 3),
    formatNetAxis(maxVal / 3),
    null,
  ]);
  if (!res) return;
  const { ctx, w, h, padTop, plotH, isLight } = res;

  const step = w / (down.length - 1);
  const downPts = down.map((v, i) => ({
    x: i * step,
    y: padTop + plotH - (v / maxVal) * plotH,
    v,
  }));
  const upPts = up.map((v, i) => ({
    x: i * step,
    y: padTop + plotH - (v / maxVal) * plotH,
    v,
  }));

  // Download area + stroke
  ctx.beginPath();
  drawSmoothPath(ctx, downPts);
  ctx.lineTo(w, padTop + plotH);
  ctx.lineTo(0, padTop + plotH);
  ctx.closePath();
  const gradD = ctx.createLinearGradient(0, padTop, 0, padTop + plotH);
  gradD.addColorStop(0, "rgba(59, 130, 246, 0.14)");
  gradD.addColorStop(1, "rgba(59, 130, 246, 0.0)");
  ctx.fillStyle = gradD;
  ctx.fill();

  ctx.beginPath();
  drawSmoothPath(ctx, downPts);
  ctx.strokeStyle = "#3b82f6";
  ctx.lineWidth = 1.8;
  ctx.stroke();

  // Upload stroke
  ctx.beginPath();
  drawSmoothPath(ctx, upPts);
  ctx.strokeStyle = "#22c55e";
  ctx.lineWidth = 1.5;
  ctx.stroke();

  // Live terminal dots
  const lastD = downPts[downPts.length - 1];
  const lastU = upPts[upPts.length - 1];
  ctx.fillStyle = "#3b82f6";
  ctx.beginPath();
  ctx.arc(lastD.x - 1, lastD.y, 2.5, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = "#22c55e";
  ctx.beginPath();
  ctx.arc(lastU.x - 1, lastU.y, 2.3, 0, Math.PI * 2);
  ctx.fill();

  // Hover crosshair
  const hs = hoverState["net-chart"];
  if (hs.active && downPts.length >= 2) {
    const idx = Math.min(downPts.length - 1, Math.max(0, Math.round(hs.x / step)));
    const pd = downPts[idx];
    const pu = upPts[idx];
    ctx.fillStyle = "#3b82f6";
    ctx.beginPath();
    ctx.arc(pd.x, pd.y, 3.5, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = "#22c55e";
    ctx.beginPath();
    ctx.arc(pu.x, pu.y, 3.2, 0, Math.PI * 2);
    ctx.fill();
    drawCrosshair(ctx, w, h, pd.x, isLight, [
      { color: "#3b82f6", text: `↓ ${formatNetAxis(pd.v)}` },
      { color: "#22c55e", text: `↑ ${formatNetAxis(pu.v)}` },
    ]);
  }
}

export function initChartInteractions() {
  const bind = (id, redraw) => {
    const canvas = document.getElementById(id);
    if (!canvas) return;
    const onMove = (clientX) => {
      const rect = canvas.getBoundingClientRect();
      hoverState[id].active = true;
      hoverState[id].x = Math.max(0, Math.min(rect.width, clientX - rect.left));
      redraw();
    };
    canvas.addEventListener("mousemove", (e) => onMove(e.clientX));
    canvas.addEventListener("mouseleave", () => {
      hoverState[id].active = false;
      redraw();
    });
    canvas.addEventListener(
      "touchmove",
      (e) => {
        if (e.touches[0]) onMove(e.touches[0].clientX);
      },
      { passive: true }
    );
    canvas.addEventListener("touchend", () => {
      hoverState[id].active = false;
      redraw();
    });
  };

  bind("cpu-chart", drawCpuChart);
  bind("net-chart", drawNetChart);

  let raf = 0;
  window.addEventListener("resize", () => {
    if (raf) cancelAnimationFrame(raf);
    raf = requestAnimationFrame(() => {
      if (state.activeTab === "tab-overview") {
        drawCpuChart();
        drawNetChart();
      }
    });
  });
}
