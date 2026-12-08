export const SEG_CLASS_MAPPING = {
  video: "seg-vid",
  image: "seg-img",
  app: "seg-app",
  doc: "seg-doc",
  audio: "seg-aud",
  archive: "seg-arch",
  apk: "seg-apk",
  other: "seg-oth",
};

export const OV_ID_MAPPING = {
  video: "ov-cat-vid",
  image: "ov-cat-img",
  app: "ov-cat-app",
  other: "ov-cat-oth",
};

export const CAT_META = {
  video: { name: "视频媒体", short: "视频", icon: "🎬", color: "#8b5cf6" },
  image: { name: "图片相册", short: "图片", icon: "🖼️", color: "#ec4899" },
  app: { name: "应用数据", short: "应用", icon: "📦", color: "#f59e0b" },
  doc: { name: "文档书籍", short: "文档", icon: "📄", color: "#10b981" },
  audio: { name: "音乐音频", short: "音频", icon: "🎵", color: "#ef4444" },
  archive: { name: "压缩归档", short: "压缩包", icon: "🗜️", color: "#06b6d4" },
  apk: { name: "安装包", short: "安装包", icon: "🤖", color: "#3b82f6" },
  other: { name: "系统/其他", short: "其他", icon: "⚙️", color: "#64748b" },
};

const hostFallback =
  window.location.hostname &&
  window.location.hostname !== "localhost" &&
  window.location.hostname !== "127.0.0.1"
    ? window.location.hostname
    : "127.0.0.1";

export const state = {
  currentIP: hostFallback,
  detectedStarIP: "",
  detectedTsIP: "",
  alistUrl: `http://${hostFallback}:5244`,
  fsendUrl: `http://${hostFallback}:2333`,
  activeTab: "tab-overview",
  drawerOpen: false,
  isFetching: false,
  isSpeedtesting: false,
  inlineFrameState: { alist: false, fsend: false },
  latestServices: [],
  latestStatus: null,
  cpuHistory: [],
  netDownHistory: [],
  netUpHistory: [],
  lastRemoteRenderSig: "",
  currentConfig: {
    app_name: "PocketNAS Pro",
    version: "v4.0.0",
    port: 8080,
    ftp_port: 2121,
    refresh_seconds: 2,
    alist_port: 5244,
    ui: {
      theme: "dark",
      navigation: {
        order: ["overview", "alist", "fsend", "remote", "settings"],
        visible: { overview: true, alist: true, fsend: true, remote: true, settings: true },
      },
      services: {
        order: ["webdav", "alist", "ftp", "fsend", "smb"],
        visible: { webdav: true, alist: true, ftp: true, fsend: true, smb: false },
      },
      embedding: { alist: false, fsend: false },
      remote_access: {
        active_provider: "starvpn",
        starvpn: { ip: "", auto_detect: true, account: "", enabled: true },
        tailscale: { ip: "", magic_dns: "" },
        custom_links: [],
      },
      tailscale: { ip: "", magic_dns: "", custom_links: [] },
    },
  },
};

export function isSmbVisible() {
  return state.currentConfig.ui?.services?.visible?.smb === true;
}

export function getEffectiveStarIP() {
  const manual = (state.currentConfig.ui?.remote_access?.starvpn?.ip || "").trim();
  return manual || state.detectedStarIP || "";
}

export function getEffectiveTailscaleIP() {
  const manual = (
    state.currentConfig.ui?.remote_access?.tailscale?.ip ||
    state.currentConfig.ui?.tailscale?.ip ||
    ""
  ).trim();
  return manual || state.detectedTsIP || "";
}

export function getActiveRemoteIP() {
  const prov = state.currentConfig.ui?.remote_access?.active_provider || "starvpn";
  if (prov === "starvpn") {
    return getEffectiveStarIP() || getEffectiveTailscaleIP() || state.currentIP;
  }
  return getEffectiveTailscaleIP() || getEffectiveStarIP() || state.currentIP;
}
