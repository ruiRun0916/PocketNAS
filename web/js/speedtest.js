import { state } from "./state.js";
import { setText } from "./utils.js";

let speedtestAbortCtrl = null;

export async function handleSpeedtestToggle() {
  const btn = document.getElementById("btn-speedtest-run");
  if (state.isSpeedtesting) {
    if (speedtestAbortCtrl) speedtestAbortCtrl.abort();
    state.isSpeedtesting = false;
    if (btn) btn.textContent = "开始测速";
    setText("st-status-text", "测速已停止");
    return;
  }

  state.isSpeedtesting = true;
  speedtestAbortCtrl = new AbortController();
  if (btn) btn.textContent = "停止测速";

  try {
    setText("st-status-text", "1/3 正在测试网络延迟与抖动...");
    const pings = [];
    for (let i = 0; i < 6; i++) {
      const t0 = performance.now();
      const pingRes = await fetch("/api/ping?t=" + Date.now(), { signal: speedtestAbortCtrl.signal });
      if (!pingRes.ok) throw new Error("延迟测试请求失败");
      pings.push(performance.now() - t0);
    }
    const avgPing = pings.reduce((a, b) => a + b, 0) / pings.length;
    const jitter = Math.max(...pings) - Math.min(...pings);
    setText("st-ping-val", `${avgPing.toFixed(1)} ms`);
    setText("st-jitter-val", `${jitter.toFixed(1)} ms`);

    setText("st-status-text", "2/3 正在测试下载速度...");
    const dlStart = performance.now();
    const dlRes = await fetch("/api/speedtest/download?size=64&t=" + Date.now(), {
      signal: speedtestAbortCtrl.signal,
    });
    if (!dlRes.ok) {
      const errData = await dlRes.json().catch(() => null);
      throw new Error(errData?.message || "下载测速失败");
    }
    const reader = dlRes.body.getReader();
    let rxBytes = 0;
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      rxBytes += value.byteLength;
      const elapsedSec = (performance.now() - dlStart) / 1000;
      if (elapsedSec > 0.15) {
        const mbps = (rxBytes * 8) / (elapsedSec * 1_000_000);
        setText("st-dl-val", `${mbps.toFixed(1)} Mbps`);
      }
    }

    setText("st-status-text", "3/3 正在测试上传速度...");
    const ulChunk = new Uint8Array(16 * 1024 * 1024);
    const ulStart = performance.now();
    const ulRes = await fetch("/api/speedtest/upload?t=" + Date.now(), {
      method: "POST",
      body: ulChunk,
      signal: speedtestAbortCtrl.signal,
    });
    if (!ulRes.ok) {
      const errData = await ulRes.json().catch(() => null);
      throw new Error(errData?.message || "上传测速失败");
    }
    const ulSec = (performance.now() - ulStart) / 1000;
    const ulMbps = (ulChunk.byteLength * 8) / (Math.max(0.05, ulSec) * 1_000_000);
    setText("st-ul-val", `${ulMbps.toFixed(1)} Mbps`);

    setText("st-status-text", "测速完成");
  } catch (err) {
    if (err.name !== "AbortError") {
      setText("st-status-text", err.message || "测速未完成，请确认后端服务正在运行");
    }
  } finally {
    state.isSpeedtesting = false;
    if (btn) btn.textContent = "重新测速";
  }
}
