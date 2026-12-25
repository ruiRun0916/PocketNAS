export const CAT_META = {
  video: { name: "视频媒体", color: "#3b82f6" },
  image: { name: "图片相册", color: "#0ea5e9" },
  app: { name: "应用数据", color: "#f59e0b" },
  doc: { name: "文档书籍", color: "#10b981" },
  audio: { name: "音乐音频", color: "#f43f5e" },
  archive: { name: "压缩归档", color: "#14b8a6" },
  apk: { name: "安装包", color: "#6366f1" },
  other: { name: "系统 / 其他", color: "#71717a" },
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
  activeTab: "tab-overview",
  isFetching: false,
  isSpeedtesting: false,
  sseConnected: false,
  authRequired: false,
  latestServices: [],
  latestStatus: null,
  cpuHistory: [],
  netDownHistory: [],
  netUpHistory: [],
  lastRemoteSig: "",
  currentConfig: {
    app_name: "PocketNAS Pro",
    version: "v4.4.0",
    port: 8080,
    ftp_port: 2121,
    ftp_pasv_min: 20000,
    ftp_pasv_max: 20050,
    ftp_auth: { enabled: false, username: "pocketnas", password_set: false, read_only: false },
    charge_limit: { enabled: false, stop_percent: 80, resume_percent: 50, max_temp_c: 42, resume_temp_c: 36 },
    web_auth: { enabled: false, password_set: false },
    refresh_seconds: 2,
    alist_port: 5244,
    ui: {
      theme: "dark",
      services: {
        order: ["webdav", "alist", "ftp", "fsend", "smb"],
        visible: { webdav: true, alist: true, ftp: true, fsend: true, smb: false },
      },
      remote_access: {
        active_provider: "starvpn",
        starvpn: { ip: "", auto_detect: true, account: "", enabled: true },
        tailscale: { ip: "", magic_dns: "" },
        custom_links: [],
      },
    },
  },
};

export function isSmbVisible() {
  return state.currentConfig.ui?.services?.visible?.smb === true;
}

export function getEffectiveStarIP() {
  return (state.currentConfig.ui?.remote_access?.starvpn?.ip || "").trim() || state.detectedStarIP || "";
}

export function getEffectiveTailscaleIP() {
  return (state.currentConfig.ui?.remote_access?.tailscale?.ip || "").trim() || state.detectedTsIP || "";
}

export function getActiveRemoteIP() {
  const prov = state.currentConfig.ui?.remote_access?.active_provider || "starvpn";
  if (prov === "starvpn") {
    return getEffectiveStarIP() || getEffectiveTailscaleIP() || state.currentIP;
  }
  return getEffectiveTailscaleIP() || getEffectiveStarIP() || state.currentIP;
}
