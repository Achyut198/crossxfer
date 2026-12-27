pub fn render_ui(is_local: bool) -> String {
    let local_flag = if is_local { "true" } else { "false" };
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>CrossXfer — Fast USB & Hotspot Transfer</title>
<style>
:root{{--bg:#090d16;--card:#101725;--card2:#162033;--hover:#1e2b45;--sel:rgba(59,130,246,.22);--line:#243148;--text:#edf2ff;--muted:#93a4c3;--acc:#3b82f6;--acc2:#22d3ee;--ok:#10b981;--warn:#f59e0b;--err:#ef4444;--r:12px}}
*{{box-sizing:border-box;margin:0;padding:0}}
body{{font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text",Segoe UI,Roboto,sans-serif;background:radial-gradient(circle at top right,#16244b 0%,var(--bg) 42%);color:var(--text);min-height:100vh;padding:14px;line-height:1.35;user-select:none}}
.wrap{{max-width:1380px;margin:0 auto;display:grid;gap:12px}}
header{{display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:10px;padding:11px 16px;background:rgba(16,23,37,.9);border:1px solid var(--line);border-radius:var(--r);backdrop-filter:blur(12px)}}
.brand{{display:flex;align-items:center;gap:10px}}
.logo{{width:34px;height:34px;border-radius:9px;background:linear-gradient(135deg,var(--acc),var(--acc2));display:grid;place-items:center;font-weight:800;font-size:16px;color:#061224}}
.brand h1{{font-size:16px;letter-spacing:-.02em}}
.brand p{{font-size:11.5px;color:var(--muted)}}
.badges{{display:flex;gap:7px;flex-wrap:wrap;align-items:center}}
.pill{{font-size:11px;font-weight:600;padding:4px 9px;border-radius:999px;border:1px solid var(--line);background:var(--card2);color:var(--muted)}}
.pill.ok{{border-color:rgba(16,185,129,.45);color:#6ee7b7;background:rgba(16,185,129,.12)}}
.pill.warn{{border-color:rgba(245,158,11,.45);color:#fcd34d;background:rgba(245,158,11,.12)}}
.tabs{{display:flex;gap:6px;flex-wrap:wrap}}
.tab{{padding:8px 13px;border-radius:9px;border:1px solid var(--line);background:var(--card);color:var(--muted);cursor:pointer;font-weight:600;font-size:12.5px;transition:.12s}}
.tab.active,.tab:hover{{color:var(--text);border-color:var(--acc);background:rgba(59,130,246,.16)}}
.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(310px,1fr));gap:12px}}
.card{{background:rgba(16,23,37,.94);border:1px solid var(--line);border-radius:var(--r);padding:14px;display:grid;gap:10px}}
.card h2{{font-size:14.5px;display:flex;align-items:center;justify-content:space-between;gap:8px}}
.muted{{color:var(--muted);font-size:12px}}
.drop{{border:2px dashed #334155;border-radius:11px;padding:24px 14px;text-align:center;cursor:pointer;background:rgba(11,17,32,.6);transition:.15s}}
.drop.over,.drop:hover{{border-color:var(--acc2);background:rgba(34,211,238,.08)}}
.drop strong{{display:block;font-size:14px;margin-bottom:3px}}
button,.btn{{background:var(--acc);color:#fff;border:0;border-radius:8px;padding:7px 11px;font-size:12px;font-weight:600;cursor:pointer;text-decoration:none;display:inline-flex;align-items:center;gap:5px;transition:.12s;white-space:nowrap}}
button:hover,.btn:hover{{filter:brightness(1.12)}}
button:disabled{{opacity:.45;cursor:not-allowed;filter:none}}
button.sec,.btn.sec{{background:var(--card2);color:var(--text);border:1px solid var(--line)}}
button.sec:hover{{background:var(--hover)}}
button.danger{{background:rgba(239,68,68,.15);color:#fca5a5;border:1px solid rgba(239,68,68,.35)}}
button.sm,.btn.sm{{padding:4px 8px;font-size:11.5px;border-radius:7px}}
.row{{display:flex;align-items:center;justify-content:space-between;gap:9px;padding:8px 10px;border:1px solid var(--line);background:var(--card2);border-radius:9px}}
.row-main{{min-width:0;flex:1}}
.row-title{{font-size:12.5px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;user-select:text}}
.row-sub{{font-size:11px;color:var(--muted)}}
.list{{display:grid;gap:6px;max-height:360px;overflow:auto}}
.qr-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:10px}}
.qr-card{{background:var(--card2);border:1px solid var(--line);border-radius:11px;padding:10px;text-align:center;display:grid;gap:7px}}
.qr-box{{background:#fff;border-radius:9px;padding:7px;display:inline-grid;place-items:center;margin:0 auto}}
.qr-box svg{{width:160px;height:160px;display:block}}
.mono{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:11.5px;word-break:break-all;user-select:text}}
.pin{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:19px;font-weight:700;letter-spacing:.18em;color:var(--acc2);user-select:text}}
.bar{{height:6px;background:#1e293b;border-radius:999px;overflow:hidden}}
.bar>i{{display:block;height:100%;background:linear-gradient(90deg,var(--acc),var(--acc2));transition:width .15s}}
.bar.warn>i{{background:linear-gradient(90deg,#f59e0b,#ef4444)}}

/* Dual-Pane Finder-Style File Manager */
.dev-strip{{display:flex;align-items:center;gap:8px;flex-wrap:wrap;padding:10px 12px;background:rgba(16,23,37,.94);border:1px solid var(--line);border-radius:var(--r)}}
.dev-chip{{display:flex;align-items:center;gap:9px;padding:7px 11px;border-radius:9px;border:1px solid var(--line);background:var(--card2);cursor:pointer;transition:.12s;min-width:190px}}
.dev-chip:hover{{background:var(--hover)}}
.dev-chip.active{{border-color:var(--acc2);background:rgba(34,211,238,.12);box-shadow:0 0 0 1px rgba(34,211,238,.25)}}
.dev-ico{{font-size:20px}}
.dual{{display:grid;grid-template-columns:1fr 1fr;gap:12px;align-items:stretch}}
@media(max-width:900px){{.dual{{grid-template-columns:1fr}}}}
.pane{{background:rgba(16,23,37,.95);border:1px solid var(--line);border-radius:var(--r);display:flex;flex-direction:column;height:calc(100vh - 235px);min-height:460px;overflow:hidden;position:relative}}
.pane.drop-active{{border-color:var(--acc2);box-shadow:0 0 0 2px rgba(34,211,238,.35)}}
.pane-head{{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:9px 12px;background:rgba(22,32,51,.9);border-bottom:1px solid var(--line)}}
.pane-title{{display:flex;align-items:center;gap:7px;font-size:13px;font-weight:700;min-width:0}}
.pane-title span{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.pane-tools{{display:flex;gap:5px;align-items:center;flex-wrap:wrap}}
.places{{display:flex;gap:5px;flex-wrap:wrap;padding:6px 10px;border-bottom:1px solid var(--line);background:rgba(12,18,30,.7)}}
.chip{{font-size:11px;font-weight:600;padding:3px 8px;border-radius:6px;border:1px solid transparent;background:transparent;color:var(--muted);cursor:pointer}}
.chip:hover,.chip.active{{background:var(--card2);color:var(--text);border-color:var(--line)}}
.nav-row{{display:flex;align-items:center;gap:6px;padding:6px 10px;border-bottom:1px solid var(--line);background:rgba(11,17,32,.85)}}
.crumbs{{flex:1;display:flex;align-items:center;gap:2px;overflow-x:auto;white-space:nowrap;font-size:11.5px;scrollbar-width:none}}
.crumb{{padding:2px 6px;border-radius:5px;color:var(--muted);cursor:pointer;border:0;background:transparent;font-size:11.5px}}
.crumb:hover{{background:var(--card2);color:var(--text)}}
.crumb.cur{{color:var(--text);font-weight:600}}
.search{{background:#0b1120;border:1px solid var(--line);color:var(--text);padding:4px 8px;border-radius:7px;font-size:11.5px;width:125px;user-select:text}}
.sel-ctl{{background:#0b1120;border:1px solid var(--line);color:var(--text);padding:4px 6px;border-radius:7px;font-size:11px}}
.fm-body{{flex:1;overflow:auto;position:relative}}
.fm-table{{width:100%;border-collapse:collapse;font-size:12px}}
.fm-table thead th{{position:sticky;top:0;background:#131c2e;color:var(--muted);font-weight:600;font-size:11px;text-align:left;padding:6px 8px;border-bottom:1px solid var(--line);z-index:2;cursor:pointer}}
.fm-table thead th:hover{{color:var(--text)}}
.fm-table tbody tr{{border-bottom:1px solid rgba(36,49,72,.45);cursor:default;transition:background .08s}}
.fm-table tbody tr:hover{{background:var(--hover)}}
.fm-table tbody tr.selected{{background:var(--sel)}}
.fm-table td{{padding:5px 8px;vertical-align:middle}}
.fm-name{{display:flex;align-items:center;gap:7px;max-width:300px}}
.fm-name span{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.fm-size,.fm-date{{color:var(--muted);font-size:11px;white-space:nowrap;text-align:right}}
.fm-grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(108px,1fr));gap:8px;padding:10px}}
.g-item{{background:var(--card2);border:1px solid transparent;border-radius:9px;padding:9px 6px;text-align:center;display:grid;gap:5px;cursor:default;position:relative}}
.g-item:hover{{background:var(--hover)}}
.g-item.selected{{background:var(--sel);border-color:var(--acc)}}
.g-ico{{font-size:28px;line-height:1}}
.g-name{{font-size:11px;word-break:break-word;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}}
.g-sub{{font-size:10px;color:var(--muted)}}
.pane-foot{{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:6px 11px;border-top:1px solid var(--line);background:rgba(12,18,30,.92);font-size:11px;color:var(--muted)}}
.storage-bar{{display:flex;align-items:center;gap:8px;padding:5px 10px;border-bottom:1px solid var(--line);font-size:11px;color:var(--muted);background:rgba(14,21,36,.7)}}
.empty-pane{{display:grid;place-items:center;height:100%;padding:28px;text-align:center;color:var(--muted);gap:8px}}
.empty-pane .big{{font-size:34px;opacity:.7}}
.drop-hint{{position:absolute;inset:0;background:rgba(9,13,22,.82);border:2px dashed var(--acc2);display:none;place-items:center;z-index:20;pointer-events:none;font-size:15px;font-weight:700;color:var(--acc2)}}
.pane.drop-active .drop-hint{{display:grid}}
.dock{{position:fixed;left:50%;transform:translateX(-50%);bottom:14px;width:min(680px,calc(100% - 28px));background:rgba(15,23,42,.96);border:1px solid var(--acc);border-radius:12px;padding:10px 14px;display:none;gap:6px;z-index:55;box-shadow:0 12px 32px rgba(0,0,0,.55);backdrop-filter:blur(12px)}}
.dock.show{{display:grid}}
.auth-overlay{{position:fixed;inset:0;background:rgba(6,9,17,.92);display:none;place-items:center;z-index:60;padding:18px}}
.auth-card{{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:24px;max-width:340px;width:100%;display:grid;gap:12px;text-align:center}}
input[type=text],input[type=password]{{background:#0b1120;border:1px solid var(--line);color:var(--text);padding:10px 12px;border-radius:9px;font-size:15px;text-align:center;width:100%;user-select:text}}
input[type=checkbox]{{accent-color:var(--acc);cursor:pointer}}
.hide{{display:none!important}}
#toast{{position:fixed;bottom:16px;right:16px;background:#0f172a;border:1px solid var(--acc);color:var(--text);padding:9px 13px;border-radius:10px;font-size:12px;display:none;z-index:70;max-width:360px}}
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="brand">
      <div class="logo">⇄</div>
      <div>
        <h1 id="devName">CrossXfer</h1>
        <p id="subInfo">Apple Silicon Rust Engine · USB + Offline Wi-Fi Hotspot</p>
      </div>
    </div>
    <div class="badges">
      <span id="hsBadge" class="pill">Checking network…</span>
      <span id="usbBadge" class="pill">USB: 0</span>
      <span class="pill ok">SHA-256 Verified</span>
    </div>
  </header>

  <nav class="tabs">
    <button class="tab active" data-tab="hotspot">Hotspot &amp; Share</button>
    <button class="tab" data-tab="usb" id="usbTabBtn">USB File Manager</button>
    <button class="tab" data-tab="transfers">Live Transfers</button>
  </nav>

  <!-- TAB 1: HOTSPOT & SHARE -->
  <section id="tab-hotspot" class="wrap" style="padding:0">
    <div class="grid">
      <div class="card">
        <h2>Send Files <span class="muted">All OSes · Any Size</span></h2>
        <label class="drop" id="dropZone">
          <strong>Drop files here or tap to pick</strong>
          <span class="muted">Direct streaming with atomic writes &amp; SHA-256 verification</span>
          <input id="fileInput" type="file" multiple class="hide">
        </label>
        <div id="uploadProgress" class="hide" style="display:grid;gap:6px">
          <div style="display:flex;justify-content:space-between;font-size:12px">
            <span id="upLabel">Uploading…</span>
            <span id="upSpeed">0 MB/s</span>
          </div>
          <div class="bar"><i id="upBar" style="width:0%"></i></div>
        </div>
        <div style="display:flex;gap:8px;flex-wrap:wrap" id="localActions">
          <button class="sec" id="hotspotBtn">Open Mac Hotspot Settings</button>
          <button class="sec" id="benchBtn">Run Speed &amp; Integrity Test</button>
        </div>
        <p class="muted" id="benchResult"></p>
      </div>

      <div class="card">
        <h2>
          <span>Shared Files</span>
          <button class="sec sm" id="refreshFiles">Refresh</button>
        </h2>
        <div class="muted mono" id="sharedDirLabel"></div>
        <div class="list" id="fileList"><p class="muted">No files yet.</p></div>
      </div>
    </div>

    <div class="card" id="qrSection">
      <h2>
        <span>Wireless Share — Hotspot or Any Wi-Fi Network</span>
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
          <span class="muted">PIN:</span>
          <span class="pin" id="pinCode">------</span>
          <button class="sec sm" id="rotatePinBtn">New PIN</button>
          <button class="sec sm" id="refreshNetBtn">↻ Refresh</button>
        </div>
      </h2>
      <div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center" id="netModeBar">
        <button class="tab active" data-mode="all" style="padding:6px 11px;font-size:12px">All Networks (Auto)</button>
        <button class="tab" data-mode="wifi" style="padding:6px 11px;font-size:12px">📶 Same Wi-Fi / LAN</button>
        <button class="tab" data-mode="hotspot" style="padding:6px 11px;font-size:12px">📡 Hotspot (No Router)</button>
      </div>
      <p class="muted" id="netModeHint">Works automatically whether devices share any Wi-Fi router OR connect via an Android/iPhone/Mac hotspot — scan a QR code from any browser with zero extra app install.</p>
      <div class="qr-grid" id="qrGrid"></div>
      <div id="peersWrap" class="hide" style="margin-top:6px;display:grid;gap:8px">
        <strong style="font-size:12.5px">Nearby CrossXfer Desktop Peers (UDP Auto-Discovery)</strong>
        <div id="peersList" class="list"></div>
      </div>
    </div>
  </section>

  <!-- TAB 2: DUAL-PANE USB FILE MANAGER -->
  <section id="tab-usb" class="wrap hide" style="padding:0">
    <div class="dev-strip">
      <strong style="font-size:12.5px;margin-right:4px">USB Devices</strong>
      <div id="usbDevChips" style="display:flex;gap:8px;flex-wrap:wrap;flex:1">
        <span class="muted">Scanning USB ports…</span>
      </div>
      <button class="sec sm" id="refreshUsb">↻ Scan USB</button>
    </div>

    <div class="dual">
      <!-- LEFT PANE: MACBOOK -->
      <div class="pane" id="macPane">
        <div class="drop-hint">Drop files to copy to Mac folder</div>
        <div class="pane-head">
          <div class="pane-title">💻 <span id="macTitle">MacBook</span></div>
          <div class="pane-tools">
            <button class="sm" id="macPushBtn" disabled>Send → Phone</button>
            <button class="sec sm" id="macNewFolder">+ Folder</button>
            <button class="danger sm" id="macDelBtn" disabled>Delete</button>
          </div>
        </div>
        <div class="places" id="macPlaces"></div>
        <div class="nav-row">
          <button class="sec sm" id="macUpBtn" title="Up folder">↑</button>
          <div class="crumbs" id="macCrumbs"></div>
          <input class="search" id="macSearch" placeholder="Filter…">
          <select class="sel-ctl" id="macSort">
            <option value="name">Name</option>
            <option value="size">Size</option>
            <option value="date">Date</option>
          </select>
          <button class="sec sm" id="macViewBtn" title="Toggle List/Grid">⊞</button>
          <button class="sec sm" id="macRefreshBtn" title="Refresh">↻</button>
        </div>
        <div class="fm-body" id="macBody"></div>
        <div class="pane-foot">
          <span id="macStatus">0 items</span>
          <span id="macSelInfo"></span>
        </div>
      </div>

      <!-- RIGHT PANE: ANDROID / IPHONE -->
      <div class="pane" id="usbPane">
        <div class="drop-hint">Drop files from Finder to upload straight to phone</div>
        <div class="pane-head">
          <div class="pane-title">📱 <span id="usbTitle">No Device Selected</span></div>
          <div class="pane-tools">
            <button class="sm" id="usbPullBtn" disabled>← Copy to Mac</button>
            <button class="sec sm" id="usbNewFolder" disabled>+ Folder</button>
            <button class="danger sm" id="usbDelBtn" disabled>Delete</button>
          </div>
        </div>
        <div class="storage-bar hide" id="usbStorageBar">
          <select class="sel-ctl" id="usbStorageSel"></select>
          <div class="bar" style="flex:1;max-width:180px"><i id="usbStorageFill" style="width:0%"></i></div>
          <span id="usbStorageText"></span>
        </div>
        <div class="places" id="usbQuickDirs"></div>
        <div class="nav-row">
          <button class="sec sm" id="usbUpBtn" title="Up folder" disabled>↑</button>
          <div class="crumbs" id="usbCrumbs"></div>
          <input class="search" id="usbSearch" placeholder="Filter…">
          <select class="sel-ctl" id="usbSort">
            <option value="name">Name</option>
            <option value="size">Size</option>
            <option value="date">Date</option>
          </select>
          <button class="sec sm" id="usbViewBtn" title="Toggle List/Grid">⊞</button>
          <button class="sec sm" id="usbRefreshDir" title="Refresh" disabled>↻</button>
        </div>
        <div class="fm-body" id="usbBody">
          <div class="empty-pane">
            <div class="big">🔌</div>
            <strong>Connect an Android phone or iPhone via USB</strong>
            <span class="muted">Android: unlock phone &amp; choose <b>File Transfer</b> (or USB Debugging for ADB Turbo).<br>iPhone: unlock &amp; tap <b>Trust This Computer</b>.</span>
            <button class="sec sm" onclick="loadUsb()">Scan USB Now</button>
          </div>
        </div>
        <div class="pane-foot">
          <span id="usbStatus">Disconnected</span>
          <span id="usbSelInfo"></span>
        </div>
      </div>
    </div>
  </section>

  <!-- TAB 3: LIVE TRANSFERS -->
  <section id="tab-transfers" class="wrap hide" style="padding:0">
    <div class="card">
      <h2>
        <span>Live Transfer Activity</span>
        <button class="sec sm" id="refreshTransfers">Refresh</button>
      </h2>
      <div class="list" id="transferList"><p class="muted">No transfers yet.</p></div>
    </div>
  </section>
</div>

<!-- STICKY TRANSFER DOCK -->
<div class="dock" id="txDock">
  <div style="display:flex;justify-content:space-between;align-items:center;font-size:12px">
    <strong id="txTitle">Transferring…</strong>
    <span id="txMeta" class="muted">0%</span>
  </div>
  <div class="bar"><i id="txBar" style="width:0%"></i></div>
</div>

<div class="auth-overlay" id="authOverlay">
  <div class="auth-card">
    <div class="logo" style="margin:0 auto">⇄</div>
    <h2>Enter 6-Digit PIN</h2>
    <p class="muted">Scan the QR code on the MacBook or enter the PIN shown there to pair.</p>
    <input id="pinInput" type="text" inputmode="numeric" maxlength="6" placeholder="000000">
    <button id="pinSubmit">Connect</button>
    <p id="pinErr" class="muted" style="color:var(--err)"></p>
  </div>
</div>
<div id="toast"></div>

<script>
const IS_LOCAL = {local_flag};
const params = new URLSearchParams(location.search);
let AUTH = params.get("token") || localStorage.getItem("cx_auth") || "";
if (params.get("token")) localStorage.setItem("cx_auth", AUTH);

const $ = id => document.getElementById(id);
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({{"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}}[c]));
const fmt = b => {{
  b = Number(b || 0);
  if (b <= 0) return "—";
  const u = ["B","KB","MB","GB","TB"];
  let i = 0; while (b >= 1024 && i < u.length - 1) {{ b /= 1024; i++; }}
  return i === 0 ? `${{b}} B` : `${{b.toFixed(1)}} ${{u[i]}}`;
}};
const fmtDate = ep => {{
  if (!ep) return "—";
  const d = new Date(Number(ep) * 1000);
  return isNaN(d) ? "—" : d.toLocaleDateString(undefined, {{ month:"short", day:"numeric", year:"numeric" }});
}};
const fileIco = (name, isDir) => {{
  if (isDir) return "📁";
  const ext = (name.split(".").pop() || "").toLowerCase();
  if (["jpg","jpeg","png","gif","webp","heic","heif","raw","dng","svg"].includes(ext)) return "🖼️";
  if (["mp4","mov","mkv","avi","webm","m4v","3gp"].includes(ext)) return "🎬";
  if (["mp3","wav","m4a","aac","flac","ogg"].includes(ext)) return "🎵";
  if (["pdf"].includes(ext)) return "📕";
  if (["zip","tar","gz","7z","rar"].includes(ext)) return "🗜️";
  if (["apk","ipa","dmg","exe","pkg"].includes(ext)) return "📦";
  if (["txt","md","json","csv","log","xml","doc","docx"].includes(ext)) return "📝";
  return "📄";
}};
const toast = (m, err) => {{
  const t = $("toast"); t.textContent = m;
  t.style.borderColor = err ? "var(--err)" : "var(--ok)";
  t.style.display = "block"; clearTimeout(t._t);
  t._t = setTimeout(() => t.style.display = "none", 3600);
}};
const showDock = (title, meta, pct) => {{
  $("txDock").classList.add("show");
  $("txTitle").textContent = title;
  $("txMeta").textContent = meta;
  $("txBar").style.width = `${{Math.max(0, Math.min(100, pct))}}%`;
}};
const hideDock = () => setTimeout(() => $("txDock").classList.remove("show"), 900);
const authHeaders = () => AUTH ? {{ "X-CrossXfer-Token": AUTH }} : {{}};
const authQuery = () => AUTH ? `&token=${{encodeURIComponent(AUTH)}}` : "";

async function api(url, opts = {{}}) {{
  const headers = Object.assign({{}}, authHeaders(), opts.headers || {{}});
  const r = await fetch(url, Object.assign({{}}, opts, {{ headers }}));
  if (r.status === 401 && !IS_LOCAL) {{ $("authOverlay").style.display = "grid"; throw new Error("Unauthorized"); }}
  const data = await r.json().catch(() => ({{}}));
  if (!r.ok) throw new Error(data.error || `HTTP ${{r.status}}`);
  return data;
}}

/* ---------- TABS ---------- */
document.querySelectorAll(".tab").forEach(btn => {{
  btn.onclick = () => {{
    document.querySelectorAll(".tab").forEach(b => b.classList.remove("active"));
    btn.classList.add("active");
    ["hotspot","usb","transfers"].forEach(k => $(`tab-${{k}}`).classList.toggle("hide", k !== btn.dataset.tab));
    if (btn.dataset.tab === "usb") {{
      loadUsb();
      if (!macState.path) loadMac("");
    }}
    if (btn.dataset.tab === "transfers") loadTransfers();
  }};
}});

if (!IS_LOCAL) {{
  $("usbTabBtn").classList.add("hide");
  $("localActions").classList.add("hide");
  $("qrSection").classList.add("hide");
}}

/* ---------- HOTSPOT & WI-FI STATUS ---------- */
let netMode = localStorage.getItem("cx_net_mode") || "all";
let lastEndpoints = [];

const isHotspotKind = k => k === "hotspot" || k === "phone_hotspot";
const isWifiKind = k => k === "wifi" || k === "usb_or_lan";

const MODE_HINTS = {{
  all: "Works automatically whether devices share any Wi-Fi router OR connect via an Android/iPhone/Mac hotspot — scan any QR code from Android, iPhone, Windows, or Mac.",
  wifi: "Same Wi-Fi / LAN mode: connect your Mac, Windows PC, Android, or iPhone to the same Wi-Fi network (home, office, or café) and scan the QR code or open the .local address.",
  hotspot: "Hotspot mode (no router needed): turn on Personal Hotspot on Android/iPhone (or enable Mac Internet Sharing), connect the other device, and scan the QR code below."
}};

function renderEndpoints() {{
  document.querySelectorAll("#netModeBar [data-mode]").forEach(b => b.classList.toggle("active", b.dataset.mode === netMode));
  $("netModeHint").textContent = MODE_HINTS[netMode] || MODE_HINTS.all;
  let eps = lastEndpoints.slice();
  if (netMode === "wifi") eps = eps.filter(e => isWifiKind(e.kind));
  else if (netMode === "hotspot") eps = eps.filter(e => isHotspotKind(e.kind));

  const qr = $("qrGrid");
  if (!eps.length) {{
    if (netMode === "hotspot") {{
      qr.innerHTML = `<p class="muted">No hotspot detected yet. Turn on Personal Hotspot on your phone (or click <b>Open Mac Hotspot Settings</b>), or switch to <b>Same Wi-Fi / LAN</b> / <b>All Networks</b> to share over your current Wi-Fi.</p>`;
    }} else if (netMode === "wifi") {{
      qr.innerHTML = `<p class="muted">No Wi-Fi/LAN network detected. Connect to a Wi-Fi network or switch to <b>Hotspot (No Router)</b>.</p>`;
    }} else {{
      qr.innerHTML = `<p class="muted">Connect to any Wi-Fi network or enable a Hotspot / Mac Internet Sharing.</p>`;
    }}
    return;
  }}
  qr.innerHTML = eps.map(ep => `
    <div class="qr-card">
      <div style="display:flex;justify-content:space-between;align-items:center;font-size:12px;gap:6px">
        <strong style="text-align:left">${{esc(ep.label)}}</strong>
        <span class="pill ${{isHotspotKind(ep.kind) ? "ok" : ""}}">${{esc(ep.interface)}}</span>
      </div>
      <div class="qr-box">${{ep.qr_svg}}</div>
      <div class="mono">${{esc(ep.url)}}</div>
      <div style="display:flex;gap:6px;justify-content:center;flex-wrap:wrap">
        <button class="sec sm" onclick="navigator.clipboard?.writeText('${{esc(ep.pair_url)}}');toast('Copied pairing link')">Copy Link</button>
        <button class="sec sm" onclick="navigator.clipboard?.writeText('${{esc(ep.url)}}');toast('Copied URL')">Copy URL</button>
      </div>
    </div>`).join("");
}}

document.querySelectorAll("#netModeBar [data-mode]").forEach(btn => {{
  btn.onclick = () => {{
    netMode = btn.dataset.mode;
    localStorage.setItem("cx_net_mode", netMode);
    renderEndpoints();
  }};
}});
$("refreshNetBtn").onclick = () => {{ loadStatus(); toast("Refreshed networks"); }};

async function loadStatus() {{
  try {{
    const s = await api(`/api/status?${{authQuery().slice(1)}}`);
    $("devName").textContent = s.device_name;
    $("subInfo").textContent = `${{s.app}} v${{s.version}} · ${{s.os}}/${{s.arch}} · Port ${{s.port}}`;
    if (s.os !== "macos") {{
      $("hotspotBtn").classList.add("hide");
      $("usbTabBtn").classList.add("hide");
    }}
    $("sharedDirLabel").textContent = s.shared_dir;
    if (s.pin) $("pinCode").textContent = s.pin;
    const hs = $("hsBadge");
    if (s.hotspot_active && s.wifi_active) {{ hs.textContent = "Hotspot + Wi-Fi Ready"; hs.className = "pill ok"; }}
    else if (s.hotspot_active) {{ hs.textContent = "Hotspot Ready"; hs.className = "pill ok"; }}
    else if (s.wifi_active) {{ hs.textContent = "Wi-Fi Share Ready"; hs.className = "pill ok"; }}
    else {{ hs.textContent = "No Network"; hs.className = "pill"; }}
    if (IS_LOCAL) {{
      lastEndpoints = s.endpoints || [];
      renderEndpoints();
      const pw = $("peersWrap");
      if (s.peers && s.peers.length) {{
        pw.classList.remove("hide");
        $("peersList").innerHTML = s.peers.map(p => `
          <div class="row"><div class="row-main"><div class="row-title">${{esc(p.name)}} (${{esc(p.os)}})</div><div class="row-sub mono">${{esc(p.url)}}</div></div><a class="btn sm sec" href="${{esc(p.url)}}" target="_blank">Open</a></div>`).join("");
      }} else {{ pw.classList.add("hide"); }}
    }}
    $("authOverlay").style.display = "none";
  }} catch (e) {{}}
}}

async function loadFiles() {{
  try {{
    const d = await api(`/api/files?${{authQuery().slice(1)}}`);
    const el = $("fileList");
    if (!d.files.length) {{ el.innerHTML = `<p class="muted">Drop files to share them here.</p>`; return; }}
    el.innerHTML = d.files.map(f => `
      <div class="row">
        <div class="row-main">
          <div class="row-title">${{fileIco(f.name, f.is_dir)}} ${{esc(f.name)}}</div>
          <div class="row-sub">${{f.is_dir ? "Folder" : fmt(f.size)}}</div>
        </div>
        ${{f.is_dir ? "" : `<a class="btn sm" href="/api/download?path=${{encodeURIComponent(f.path)}}${{authQuery()}}">Download</a>`}}
        <button class="danger sm" onclick="delFile('${{esc(f.path)}}')">×</button>
      </div>`).join("");
  }} catch (e) {{}}
}}
async function delFile(path) {{
  try {{ await api("/api/files/delete", {{ method:"POST", headers:{{"Content-Type":"application/json"}}, body:JSON.stringify({{path}}) }}); toast("Deleted"); loadFiles(); }}
  catch (e) {{ toast(e.message, true); }}
}}

async function uploadFiles(files) {{
  if (!files || !files.length) return;
  $("uploadProgress").classList.remove("hide");
  for (const file of files) {{
    await new Promise(resolve => {{
      const xhr = new XMLHttpRequest();
      const started = performance.now();
      xhr.open("PUT", `/api/upload/raw?name=${{encodeURIComponent(file.name)}}&offset=0&final_chunk=true${{authQuery()}}`);
      if (AUTH) xhr.setRequestHeader("X-CrossXfer-Token", AUTH);
      xhr.upload.onprogress = e => {{
        if (!e.lengthComputable) return;
        const pct = Math.min(100, (e.loaded / e.total) * 100);
        const mbps = (e.loaded / 1048576) / Math.max(0.05, (performance.now() - started) / 1000);
        $("upLabel").textContent = `${{file.name}} (${{pct.toFixed(0)}}%)`;
        $("upSpeed").textContent = `${{mbps.toFixed(1)}} MB/s`;
        $("upBar").style.width = `${{pct}}%`;
      }};
      xhr.onload = () => {{
        if (xhr.status >= 200 && xhr.status < 300) {{
          const r = JSON.parse(xhr.responseText || "{{}}");
          toast(`Uploaded ${{file.name}} (${{(r.speed_mbps||0).toFixed(1)}} MB/s · verified)`);
        }} else toast(`Upload failed: ${{xhr.responseText}}`, true);
        resolve();
      }};
      xhr.onerror = () => {{ toast("Network error", true); resolve(); }};
      xhr.send(file);
    }});
  }}
  $("uploadProgress").classList.add("hide");
  $("upBar").style.width = "0%";
  loadFiles();
}}

const dz = $("dropZone");
dz.ondragover = e => {{ e.preventDefault(); dz.classList.add("over"); }};
dz.ondragleave = () => dz.classList.remove("over");
dz.ondrop = e => {{ e.preventDefault(); dz.classList.remove("over"); uploadFiles(e.dataTransfer.files); }};
$("fileInput").onchange = e => {{ uploadFiles(e.target.files); e.target.value = ""; }};
$("refreshFiles").onclick = loadFiles;
$("rotatePinBtn").onclick = async () => {{ const r = await api("/api/pin/rotate", {{method:"POST"}}); $("pinCode").textContent = r.pin; toast("PIN rotated"); }};
$("hotspotBtn").onclick = async () => {{ try {{ const r = await api("/api/hotspot/open", {{method:"POST"}}); toast(r.message); }} catch (e) {{ toast(e.message, true); }} }};
$("benchBtn").onclick = async () => {{
  $("benchResult").textContent = "Running 16 MB atomic stream + SHA-256 benchmark…";
  try {{
    const r = await api("/api/bench", {{method:"POST"}});
    $("benchResult").textContent = `${{r.ok?"PASS":"FAIL"}} · Write+SHA256: ${{r.write_verify_mbps.toFixed(0)}} MB/s · Read+SHA256: ${{r.read_hash_mbps.toFixed(0)}} MB/s`;
  }} catch (e) {{ $("benchResult").textContent = e.message; }}
}};

/* ---------- DUAL-PANE FILE MANAGER ---------- */
const macState = {{ path:"", parent:null, home:"", places:[], entries:[], sel:new Set(), sort:"name", view:"list", filter:"" }};
const usbState = {{ devices:[], device:null, deviceId:null, storageId:null, storages:[], path:"", trail:[], entries:[], sel:new Set(), sort:"name", view:"list", filter:"" }};

const sortFilter = (entries, filter, sort) => {{
  const q = (filter || "").toLowerCase().trim();
  let arr = q ? entries.filter(e => e.name.toLowerCase().includes(q)) : entries.slice();
  arr.sort((a, b) => {{
    if (a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1;
    if (sort === "size") return (b.size || 0) - (a.size || 0);
    if (sort === "date") return (b.modified_epoch || 0) - (a.modified_epoch || 0);
    return a.name.toLowerCase().localeCompare(b.name.toLowerCase());
  }});
  return arr;
}};

const updateToolbarButtons = () => {{
  const hasUsb = !!usbState.deviceId;
  $("macPushBtn").disabled = !(hasUsb && macState.sel.size > 0);
  $("macDelBtn").disabled = macState.sel.size === 0;
  $("usbPullBtn").disabled = !(hasUsb && usbState.sel.size > 0);
  $("usbDelBtn").disabled = !(hasUsb && usbState.sel.size > 0);
  $("usbNewFolder").disabled = !hasUsb;
  $("usbUpBtn").disabled = !hasUsb;
  $("usbRefreshDir").disabled = !hasUsb;
  $("macSelInfo").textContent = macState.sel.size ? `${{macState.sel.size}} selected` : "";
  $("usbSelInfo").textContent = usbState.sel.size ? `${{usbState.sel.size}} selected` : "";
}};

function renderPaneBody(container, entries, state, opts) {{
  const shown = sortFilter(entries, state.filter, state.sort);
  if (!shown.length) {{
    container.innerHTML = `<div class="empty-pane"><div class="big">📂</div><span>${{state.filter ? "No matching items" : "Folder is empty"}}</span></div>`;
    return shown.length;
  }}
  if (state.view === "grid") {{
    container.innerHTML = `<div class="fm-grid">${{shown.map(e => `
      <div class="g-item ${{state.sel.has(e[opts.key])?"selected":""}}" data-key="${{esc(e[opts.key])}}" data-dir="${{e.is_dir}}" data-name="${{esc(e.name)}}">
        <div class="g-ico">${{fileIco(e.name, e.is_dir)}}</div>
        <div class="g-name" title="${{esc(e.name)}}">${{esc(e.name)}}</div>
        <div class="g-sub">${{e.is_dir ? "Folder" : fmt(e.size)}}</div>
      </div>`).join("")}}</div>`;
  }} else {{
    const allChecked = shown.length > 0 && shown.every(e => state.sel.has(e[opts.key]));
    container.innerHTML = `<table class="fm-table">
      <thead><tr>
        <th style="width:28px"><input type="checkbox" class="chk-all" ${{allChecked?"checked":""}}></th>
        <th data-s="name">Name</th>
        <th data-s="size" style="text-align:right;width:88px">Size</th>
        <th data-s="date" style="text-align:right;width:96px">Modified</th>
      </tr></thead>
      <tbody>${{shown.map(e => `
        <tr class="${{state.sel.has(e[opts.key])?"selected":""}}" data-key="${{esc(e[opts.key])}}" data-dir="${{e.is_dir}}" data-name="${{esc(e.name)}}">
          <td><input type="checkbox" class="chk-row" ${{state.sel.has(e[opts.key])?"checked":""}}></td>
          <td><div class="fm-name"><span>${{fileIco(e.name, e.is_dir)}}</span><span title="${{esc(e.name)}}">${{esc(e.name)}}</span></div></td>
          <td class="fm-size">${{e.is_dir ? "—" : fmt(e.size)}}</td>
          <td class="fm-date">${{fmtDate(e.modified_epoch)}}</td>
        </tr>`).join("")}}</tbody>
    </table>`;
  }}

  const allCb = container.querySelector(".chk-all");
  if (allCb) allCb.onchange = ev => {{
    if (ev.target.checked) shown.forEach(e => state.sel.add(e[opts.key]));
    else state.sel.clear();
    renderPaneBody(container, entries, state, opts);
    updateToolbarButtons();
  }};

  container.querySelectorAll("thead th[data-s]").forEach(th => {{
    th.onclick = () => {{ state.sort = th.dataset.s; opts.sortSel.value = state.sort; renderPaneBody(container, entries, state, opts); }};
  }});

  container.querySelectorAll("[data-key]").forEach(el => {{
    const key = el.dataset.key;
    const isDir = el.dataset.dir === "true";
    const name = el.dataset.name;
    const cb = el.querySelector(".chk-row");
    if (cb) cb.onclick = ev => {{
      ev.stopPropagation();
      if (cb.checked) state.sel.add(key); else state.sel.delete(key);
      el.classList.toggle("selected", state.sel.has(key));
      updateToolbarButtons();
    }};
    el.onclick = ev => {{
      if (ev.target.tagName === "INPUT") return;
      if (ev.metaKey || ev.ctrlKey) {{
        if (state.sel.has(key)) state.sel.delete(key); else state.sel.add(key);
      }} else {{
        state.sel.clear(); state.sel.add(key);
      }}
      container.querySelectorAll("[data-key]").forEach(r => {{
        const on = state.sel.has(r.dataset.key);
        r.classList.toggle("selected", on);
        const rc = r.querySelector(".chk-row"); if (rc) rc.checked = on;
      }});
      updateToolbarButtons();
    }};
    el.ondblclick = () => opts.onOpen(key, name, isDir);
  }});

  return shown.length;
}}

/* ---- MAC PANE ---- */
async function loadMac(path) {{
  try {{
    const q = path ? `?path=${{encodeURIComponent(path)}}` : "";
    const d = await api(`/api/local/browse${{q}}`);
    macState.path = d.path;
    macState.parent = d.parent;
    macState.home = d.home;
    macState.places = d.places;
    macState.entries = d.entries;
    macState.sel.clear();

    $("macPlaces").innerHTML = d.places.map(p => `<button class="chip ${{p.path===d.path?"active":""}}" data-p="${{esc(p.path)}}">${{esc(p.label)}}</button>`).join("");
    $("macPlaces").querySelectorAll(".chip").forEach(c => c.onclick = () => loadMac(c.dataset.p));

    const parts = d.path.split("/").filter(Boolean);
    let acc = "";
    $("macCrumbs").innerHTML = parts.map((p, i) => {{
      acc += "/" + p;
      const cur = i === parts.length - 1;
      return `${{i>0?`<span class="muted">›</span>`:""}}<button class="crumb ${{cur?"cur":""}}" data-p="${{esc(acc)}}">${{esc(p)}}</button>`;
    }}).join("");
    $("macCrumbs").querySelectorAll(".crumb").forEach(b => b.onclick = () => loadMac(b.dataset.p));

    $("macUpBtn").disabled = !d.parent;
    renderMac();
  }} catch (e) {{ toast(e.message, true); }}
}}

function renderMac() {{
  const n = renderPaneBody($("macBody"), macState.entries, macState, {{
    key:"path",
    sortSel:$("macSort"),
    onOpen:(key, name, isDir) => {{
      if (isDir) loadMac(key);
      else if (usbState.deviceId) pushSelectedMac([key]);
    }}
  }});
  $("macStatus").textContent = `${{n}} items`;
  updateToolbarButtons();
}}

$("macUpBtn").onclick = () => macState.parent && loadMac(macState.parent);
$("macRefreshBtn").onclick = () => loadMac(macState.path);
$("macSearch").oninput = e => {{ macState.filter = e.target.value; renderMac(); }};
$("macSort").onchange = e => {{ macState.sort = e.target.value; renderMac(); }};
$("macViewBtn").onclick = () => {{ macState.view = macState.view === "list" ? "grid" : "list"; $("macViewBtn").textContent = macState.view === "list" ? "⊞" : "☰"; renderMac(); }};
$("macNewFolder").onclick = async () => {{
  const name = prompt("New folder name on Mac:");
  if (!name || !name.trim()) return;
  try {{
    await api("/api/local/mkdir", {{ method:"POST", headers:{{"Content-Type":"application/json"}}, body:JSON.stringify({{ parent_dir:macState.path, name:name.trim() }}) }});
    toast(`Created folder "${{name.trim()}}"`);
    loadMac(macState.path);
  }} catch (e) {{ toast(e.message, true); }}
}};
$("macDelBtn").onclick = async () => {{
  if (!macState.sel.size || !confirm(`Delete ${{macState.sel.size}} item(s) from Mac?`)) return;
  for (const p of Array.from(macState.sel)) {{
    try {{ await api("/api/local/delete", {{ method:"POST", headers:{{"Content-Type":"application/json"}}, body:JSON.stringify({{ path:p }}) }}); }}
    catch (e) {{ toast(e.message, true); }}
  }}
  toast("Deleted selected item(s)");
  loadMac(macState.path);
}};
$("macPushBtn").onclick = () => pushSelectedMac(Array.from(macState.sel));

async function pushSelectedMac(paths) {{
  if (!usbState.deviceId) return toast("Select a USB device first", true);
  const files = paths.filter(p => {{
    const ent = macState.entries.find(x => x.path === p);
    return ent && !ent.is_dir;
  }});
  if (!files.length) return toast("Select one or more files to send", true);
  let i = 0;
  for (const p of files) {{
    i++;
    const name = p.split("/").pop();
    showDock(`Sending to phone: ${{name}}`, `${{i}} of ${{files.length}}`, ((i-0.5)/files.length)*100);
    try {{
      await api("/api/usb/push", {{
        method:"POST", headers:{{"Content-Type":"application/json"}},
        body:JSON.stringify({{ device_id:usbState.deviceId, storage_id:usbState.storageId, local_path:p, remote_dir:usbState.path, is_abs:true }})
      }});
    }} catch (e) {{ toast(`Failed ${{name}}: ${{e.message}}`, true); }}
  }}
  showDock("Transfer complete", `Sent ${{files.length}} file(s) to phone`, 100);
  hideDock();
  toast(`Sent ${{files.length}} file(s) to phone`);
  browseUsb(usbState.deviceId, usbState.storageId, usbState.path, null, false);
}}

/* ---- USB PHONE PANE ---- */
async function loadUsb() {{
  if (!IS_LOCAL) return;
  try {{
    const d = await api("/api/usb/devices");
    usbState.devices = d.devices;
    $("usbBadge").textContent = `USB: ${{d.devices.length}}`;
    $("usbBadge").className = d.devices.length ? "pill ok" : "pill";
    const strip = $("usbDevChips");
    if (!d.devices.length) {{
      strip.innerHTML = `<span class="muted">No USB phones detected — plug in Android (File Transfer) or iPhone (Trust).</span>`;
      return;
    }}
    strip.innerHTML = d.devices.map(dev => {{
      const ico = dev.backend === "iphone_afc" ? "🍎" : "🤖";
      const tag = dev.backend === "android_adb" ? "ADB Turbo" : (dev.backend === "android_mtp" ? "MTP" : "AFC");
      const active = usbState.deviceId === dev.id ? "active" : "";
      return `<div class="dev-chip ${{active}}" data-id="${{esc(dev.id)}}">
        <span class="dev-ico">${{ico}}</span>
        <div style="min-width:0">
          <div style="font-size:12.5px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${{esc(dev.name)}}</div>
          <div class="muted" style="font-size:10.5px">${{tag}} · ${{esc(dev.link_speed || "")}} · <span style="color:${{dev.status==="ready"?"#6ee7b7":"#fcd34d"}}">${{esc(dev.status)}}</span></div>
        </div>
      </div>`;
    }}).join("");
    strip.querySelectorAll(".dev-chip").forEach(ch => ch.onclick = () => {{
      const dev = d.devices.find(x => x.id === ch.dataset.id);
      usbState.device = dev;
      usbState.trail = [];
      browseUsb(dev.id, null, "", "Root", false);
    }});
    // Auto-select first ready device if none open yet
    if (!usbState.deviceId && d.devices[0]) {{
      usbState.device = d.devices[0];
      usbState.trail = [];
      browseUsb(d.devices[0].id, null, "", "Root", false);
    }}
  }} catch (e) {{ toast(e.message, true); }}
}}

async function browseUsb(deviceId, storageId, path, label, pushTrail = true) {{
  try {{
    const q = new URLSearchParams({{ device_id:deviceId }});
    if (storageId) q.set("storage_id", storageId);
    if (path) q.set("path", path);
    const d = await api(`/api/usb/browse?${{q.toString()}}`);

    if (usbState.deviceId !== deviceId || usbState.storageId !== d.storage_id) {{
      usbState.trail = [{{ path:d.path, label: d.backend==="android_adb" ? "Internal" : "Root" }}];
    }} else if (pushTrail && label) {{
      usbState.trail.push({{ path:d.path, label }});
    }}

    usbState.deviceId = d.device_id;
    usbState.storageId = d.storage_id;
    usbState.storages = d.storages;
    usbState.path = d.path;
    usbState.entries = d.entries;
    usbState.sel.clear();

    const dev = usbState.devices.find(x => x.id === d.device_id);
    $("usbTitle").textContent = dev ? dev.name : d.device_id;

    // Storage bar with free-space indicator
    const sb = $("usbStorageBar");
    if (d.storages && d.storages.length) {{
      sb.classList.remove("hide");
      const sel = $("usbStorageSel");
      sel.innerHTML = d.storages.map(s => `<option value="${{esc(s.id)}}" ${{s.id===d.storage_id?"selected":""}}>${{esc(s.label)}}</option>`).join("");
      sel.onchange = () => browseUsb(d.device_id, sel.value, "", "Root", false);
      const curS = d.storages.find(s => s.id === d.storage_id) || d.storages[0];
      if (curS.total_bytes > 0) {{
        const used = Math.max(0, curS.total_bytes - curS.free_bytes);
        const pct = Math.min(100, (used / curS.total_bytes) * 100);
        $("usbStorageFill").style.width = `${{pct}}%`;
        $("usbStorageFill").parentElement.className = pct > 90 ? "bar warn" : "bar";
        $("usbStorageText").textContent = `${{fmt(curS.free_bytes)}} free of ${{fmt(curS.total_bytes)}}`;
      }} else {{
        $("usbStorageFill").style.width = "0%";
        $("usbStorageText").textContent = curS.label;
      }}
    }} else sb.classList.add("hide");

    // Quick-jump chips for common phone folders present in current listing or ADB root
    const qNames = ["DCIM","Download","Downloads","Pictures","Movies","Music","Documents","Camera","WhatsApp"];
    let quickHtml = `<button class="chip" data-root="1">🏠 Root</button>`;
    if (d.backend === "android_adb") {{
      ["/sdcard/DCIM","/sdcard/Download","/sdcard/Pictures","/sdcard/Movies","/sdcard/Documents"].forEach(qp => {{
        const nm = qp.split("/").pop();
        quickHtml += `<button class="chip" data-path="${{esc(qp)}}" data-lbl="${{esc(nm)}}">${{nm}}</button>`;
      }});
    }} else {{
      d.entries.filter(e => e.is_dir && qNames.includes(e.name)).slice(0, 7).forEach(e => {{
        quickHtml += `<button class="chip" data-path="${{esc(e.path)}}" data-lbl="${{esc(e.name)}}">${{esc(e.name)}}</button>`;
      }});
    }}
    $("usbQuickDirs").innerHTML = quickHtml;
    $("usbQuickDirs").querySelectorAll(".chip").forEach(ch => ch.onclick = () => {{
      if (ch.dataset.root) {{
        usbState.trail = [];
        browseUsb(d.device_id, d.storage_id, d.backend==="android_adb"?"/sdcard":"", "Root", false);
      }} else {{
        browseUsb(d.device_id, d.storage_id, ch.dataset.path, ch.dataset.lbl, true);
      }}
    }});

    // Breadcrumb trail
    $("usbCrumbs").innerHTML = usbState.trail.map((t, i) => `
      ${{i>0?`<span class="muted">›</span>`:""}}
      <button class="crumb ${{i===usbState.trail.length-1?"cur":""}}" data-idx="${{i}}">${{esc(t.label)}}</button>`).join("");
    $("usbCrumbs").querySelectorAll(".crumb").forEach(b => b.onclick = () => {{
      const idx = Number(b.dataset.idx);
      const t = usbState.trail[idx];
      usbState.trail = usbState.trail.slice(0, idx + 1);
      browseUsb(d.device_id, d.storage_id, t.path, null, false);
    }});

    // Update active device chip styling
    document.querySelectorAll(".dev-chip").forEach(c => c.classList.toggle("active", c.dataset.id === d.device_id));
    renderUsb();
  }} catch (e) {{ toast(e.message, true); }}
}}

function renderUsb() {{
  const n = renderPaneBody($("usbBody"), usbState.entries, usbState, {{
    key:"id",
    sortSel:$("usbSort"),
    onOpen:(key, name, isDir) => {{
      if (isDir) browseUsb(usbState.deviceId, usbState.storageId, key, name, true);
      else pullSelectedUsb([key]);
    }}
  }});
  $("usbStatus").textContent = `${{n}} items`;
  updateToolbarButtons();
}}

$("usbUpBtn").onclick = () => {{
  if (!usbState.deviceId) return;
  if (usbState.trail.length > 1) {{
    usbState.trail.pop();
    const prev = usbState.trail[usbState.trail.length - 1];
    browseUsb(usbState.deviceId, usbState.storageId, prev.path, null, false);
  }}
}};
$("usbRefreshDir").onclick = () => usbState.deviceId && browseUsb(usbState.deviceId, usbState.storageId, usbState.path, null, false);
$("usbSearch").oninput = e => {{ usbState.filter = e.target.value; renderUsb(); }};
$("usbSort").onchange = e => {{ usbState.sort = e.target.value; renderUsb(); }};
$("usbViewBtn").onclick = () => {{ usbState.view = usbState.view === "list" ? "grid" : "list"; $("usbViewBtn").textContent = usbState.view === "list" ? "⊞" : "☰"; renderUsb(); }};
$("usbPullBtn").onclick = () => pullSelectedUsb(Array.from(usbState.sel));
$("usbNewFolder").onclick = async () => {{
  if (!usbState.deviceId) return;
  const name = prompt("New folder name on phone:");
  if (!name || !name.trim()) return;
  try {{
    await api("/api/usb/mkdir", {{ method:"POST", headers:{{"Content-Type":"application/json"}}, body:JSON.stringify({{ device_id:usbState.deviceId, storage_id:usbState.storageId, parent_ref:usbState.path, name:name.trim() }}) }});
    toast(`Created folder "${{name.trim()}}"`);
    browseUsb(usbState.deviceId, usbState.storageId, usbState.path, null, false);
  }} catch (e) {{ toast(e.message, true); }}
}};
$("usbDelBtn").onclick = async () => {{
  if (!usbState.deviceId || !usbState.sel.size || !confirm(`Delete ${{usbState.sel.size}} item(s) from connected phone?`)) return;
  for (const id of Array.from(usbState.sel)) {{
    try {{ await api("/api/usb/delete", {{ method:"POST", headers:{{"Content-Type":"application/json"}}, body:JSON.stringify({{ device_id:usbState.deviceId, storage_id:usbState.storageId, remote_ref:id }}) }}); }}
    catch (e) {{ toast(e.message, true); }}
  }}
  toast("Deleted selected item(s)");
  browseUsb(usbState.deviceId, usbState.storageId, usbState.path, null, false);
}};

async function pullSelectedUsb(ids) {{
  const files = ids.map(id => usbState.entries.find(e => e.id === id)).filter(e => e && !e.is_dir);
  if (!files.length) return toast("Select one or more files to copy to Mac", true);
  let i = 0;
  for (const f of files) {{
    i++;
    showDock(`Copying to Mac: ${{f.name}}`, `${{i}} of ${{files.length}}`, ((i-0.5)/files.length)*100);
    try {{
      await api("/api/usb/pull", {{
        method:"POST", headers:{{"Content-Type":"application/json"}},
        body:JSON.stringify({{ device_id:usbState.deviceId, storage_id:usbState.storageId, remote_ref:f.id, filename:f.name, local_dir:macState.path || null }})
      }});
    }} catch (e) {{ toast(`Failed ${{f.name}}: ${{e.message}}`, true); }}
  }}
  showDock("Copy complete", `Saved ${{files.length}} file(s) to Mac`, 100);
  hideDock();
  toast(`Copied ${{files.length}} file(s) to Mac`);
  loadMac(macState.path);
  loadFiles();
}}

// Drag & Drop from macOS Finder directly onto the phone pane!
const usbPaneEl = $("usbPane");
usbPaneEl.ondragover = e => {{ if (usbState.deviceId) {{ e.preventDefault(); usbPaneEl.classList.add("drop-active"); }} }};
usbPaneEl.ondragleave = e => {{ if (!usbPaneEl.contains(e.relatedTarget)) usbPaneEl.classList.remove("drop-active"); }};
usbPaneEl.ondrop = async e => {{
  e.preventDefault(); usbPaneEl.classList.remove("drop-active");
  if (!usbState.deviceId || !e.dataTransfer.files.length) return;
  const files = Array.from(e.dataTransfer.files);
  for (let i = 0; i < files.length; i++) {{
    const file = files[i];
    await new Promise(resolve => {{
      const xhr = new XMLHttpRequest();
      const q = new URLSearchParams({{ device_id:usbState.deviceId, storage_id:usbState.storageId || "", remote_dir:usbState.path, name:file.name }});
      const started = performance.now();
      xhr.open("PUT", `/api/usb/upload?${{q.toString()}}`);
      xhr.upload.onprogress = ev => {{
        if (!ev.lengthComputable) return;
        const pct = Math.min(100, (ev.loaded / ev.total) * 100);
        const mbps = (ev.loaded / 1048576) / Math.max(0.05, (performance.now() - started) / 1000);
        showDock(`Uploading to phone: ${{file.name}}`, `${{i+1}}/${{files.length}} · ${{mbps.toFixed(1)}} MB/s`, pct);
      }};
      xhr.onload = () => {{
        if (xhr.status < 200 || xhr.status >= 300) toast(`Upload failed: ${{xhr.responseText}}`, true);
        resolve();
      }};
      xhr.onerror = () => {{ toast("USB upload error", true); resolve(); }};
      xhr.send(file);
    }});
  }}
  hideDock();
  toast(`Uploaded ${{files.length}} file(s) to phone`);
  browseUsb(usbState.deviceId, usbState.storageId, usbState.path, null, false);
}};

$("refreshUsb").onclick = loadUsb;

/* ---------- TRANSFERS ---------- */
async function loadTransfers() {{
  try {{
    const d = await api(`/api/transfers?${{authQuery().slice(1)}}`);
    const el = $("transferList");
    if (!d.transfers.length) {{ el.innerHTML = `<p class="muted">No transfers yet.</p>`; return; }}
    el.innerHTML = d.transfers.map(t => {{
      const pct = t.total_bytes ? Math.min(100, (t.transferred_bytes / t.total_bytes) * 100) : (t.status==="completed"?100:50);
      return `<div class="row" style="display:grid;gap:6px">
        <div style="display:flex;justify-content:space-between;gap:8px">
          <div class="row-title">${{esc(t.name)}} <span class="muted">(${{esc(t.direction)}})</span></div>
          <span class="pill ${{t.status==="completed"?"ok":t.status==="failed"?"warn":""}}">${{esc(t.status)}} · ${{t.speed_mbps.toFixed(1)}} MB/s</span>
        </div>
        <div class="bar"><i style="width:${{pct}}%"></i></div>
        <div class="row-sub">${{fmt(t.transferred_bytes)}} ${{t.sha256 ? "· SHA-256: " + t.sha256.slice(0,12) + "…" : ""}} ${{t.error ? "· " + esc(t.error) : ""}}</div>
      </div>`;
    }}).join("");
  }} catch (e) {{}}
}}
$("refreshTransfers").onclick = loadTransfers;

/* ---------- AUTH ---------- */
$("pinSubmit").onclick = async () => {{
  AUTH = $("pinInput").value.trim();
  localStorage.setItem("cx_auth", AUTH);
  $("pinErr").textContent = "";
  try {{
    await api(`/api/files?${{authQuery().slice(1)}}`);
    $("authOverlay").style.display = "none";
    loadStatus(); loadFiles();
  }} catch (e) {{ $("pinErr").textContent = "Invalid PIN"; }}
}};

if (IS_LOCAL) {{
  loadStatus(); loadFiles(); loadUsb();
  setInterval(loadStatus, 5000);
  setInterval(() => {{ if (!$("tab-usb").classList.contains("hide") && !usbState.deviceId) loadUsb(); }}, 4000);
}} else {{
  loadStatus(); loadFiles();
}}
</script>
</body>
</html>"##
    )
}
