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
:root{{--bg:#090d16;--card:#121826;--card2:#182032;--line:#26324a;--text:#edf2ff;--muted:#93a4c3;--acc:#3b82f6;--acc2:#22d3ee;--ok:#10b981;--warn:#f59e0b;--err:#ef4444;--r:14px}}
*{{box-sizing:border-box;margin:0;padding:0}}
body{{font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text",Segoe UI,Roboto,sans-serif;background:radial-gradient(circle at top right,#172554 0%,var(--bg) 42%);color:var(--text);min-height:100vh;padding:18px;line-height:1.4}}
.wrap{{max-width:1120px;margin:0 auto;display:grid;gap:16px}}
header{{display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:12px;padding:14px 18px;background:rgba(18,24,38,.88);border:1px solid var(--line);border-radius:var(--r);backdrop-filter:blur(12px)}}
.brand{{display:flex;align-items:center;gap:12px}}
.logo{{width:36px;height:36px;border-radius:10px;background:linear-gradient(135deg,var(--acc),var(--acc2));display:grid;place-items:center;font-weight:800;font-size:17px;color:#061224}}
.brand h1{{font-size:18px;letter-spacing:-.02em}}
.brand p{{font-size:12px;color:var(--muted)}}
.badges{{display:flex;gap:8px;flex-wrap:wrap;align-items:center}}
.pill{{font-size:11px;font-weight:600;padding:5px 10px;border-radius:999px;border:1px solid var(--line);background:var(--card2);color:var(--muted)}}
.pill.ok{{border-color:rgba(16,185,129,.45);color:#6ee7b7;background:rgba(16,185,129,.12)}}
.pill.warn{{border-color:rgba(245,158,11,.45);color:#fcd34d;background:rgba(245,158,11,.12)}}
.tabs{{display:flex;gap:8px;flex-wrap:wrap}}
.tab{{padding:9px 14px;border-radius:10px;border:1px solid var(--line);background:var(--card);color:var(--muted);cursor:pointer;font-weight:600;font-size:13px;transition:.15s}}
.tab.active,.tab:hover{{color:var(--text);border-color:var(--acc);background:rgba(59,130,246,.16)}}
.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(310px,1fr));gap:16px}}
.card{{background:rgba(18,24,38,.92);border:1px solid var(--line);border-radius:var(--r);padding:16px;display:grid;gap:12px}}
.card h2{{font-size:15px;display:flex;align-items:center;justify-content:space-between;gap:8px}}
.muted{{color:var(--muted);font-size:12.5px}}
.drop{{border:2px dashed #334155;border-radius:12px;padding:28px 16px;text-align:center;cursor:pointer;background:rgba(15,23,42,.55);transition:.15s}}
.drop.over,.drop:hover{{border-color:var(--acc2);background:rgba(34,211,238,.08)}}
.drop strong{{display:block;font-size:15px;margin-bottom:4px}}
button,.btn{{background:var(--acc);color:#fff;border:0;border-radius:9px;padding:8px 13px;font-size:12.5px;font-weight:600;cursor:pointer;text-decoration:none;display:inline-flex;align-items:center;gap:6px;transition:.15s}}
button:hover,.btn:hover{{filter:brightness(1.1)}}
button.sec,.btn.sec{{background:var(--card2);color:var(--text);border:1px solid var(--line)}}
button.danger{{background:rgba(239,68,68,.18);color:#fca5a5;border:1px solid rgba(239,68,68,.35)}}
button.sm,.btn.sm{{padding:5px 9px;font-size:11.5px;border-radius:7px}}
.row{{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:9px 11px;border:1px solid var(--line);background:var(--card2);border-radius:10px}}
.row-main{{min-width:0;flex:1}}
.row-title{{font-size:13px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.row-sub{{font-size:11.5px;color:var(--muted)}}
.list{{display:grid;gap:8px;max-height:360px;overflow:auto}}
.qr-grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px}}
.qr-card{{background:var(--card2);border:1px solid var(--line);border-radius:12px;padding:12px;text-align:center;display:grid;gap:8px}}
.qr-box{{background:#fff;border-radius:10px;padding:8px;display:inline-grid;place-items:center;margin:0 auto}}
.qr-box svg{{width:168px;height:168px;display:block}}
.mono{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:12px;word-break:break-all}}
.pin{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:20px;font-weight:700;letter-spacing:.18em;color:var(--acc2)}}
.bar{{height:6px;background:#1e293b;border-radius:999px;overflow:hidden}}
.bar>i{{display:block;height:100%;background:linear-gradient(90deg,var(--acc),var(--acc2));transition:width .15s}}
.auth-overlay{{position:fixed;inset:0;background:rgba(6,9,17,.92);display:none;place-items:center;z-index:50;padding:18px}}
.auth-card{{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:24px;max-width:340px;width:100%;display:grid;gap:12px;text-align:center}}
input[type=text],input[type=password]{{background:#0b1120;border:1px solid var(--line);color:var(--text);padding:10px 12px;border-radius:9px;font-size:15px;text-align:center;width:100%}}
.hide{{display:none!important}}
#toast{{position:fixed;bottom:16px;right:16px;background:#0f172a;border:1px solid var(--acc);color:var(--text);padding:10px 14px;border-radius:10px;font-size:12.5px;display:none;z-index:60}}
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
      <span id="authBadge" class="pill">SHA-256 Verified</span>
    </div>
  </header>

  <nav class="tabs">
    <button class="tab active" data-tab="hotspot">Hotspot & Files</button>
    <button class="tab" data-tab="usb" id="usbTabBtn">USB Devices (Android / iPhone)</button>
    <button class="tab" data-tab="transfers">Live Transfers</button>
  </nav>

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
        <span>Hotspot &amp; Direct Connect (No Router Needed)</span>
        <div style="display:flex;align-items:center;gap:10px">
          <span class="muted">PIN:</span>
          <span class="pin" id="pinCode">------</span>
          <button class="sec sm" id="rotatePinBtn">New PIN</button>
        </div>
      </h2>
      <p class="muted">Turn on your iPhone/Android Hotspot (or Mac Internet Sharing) and scan a QR code from any Android, iPhone, Windows, or Mac browser — no extra Wi-Fi router or app install required.</p>
      <div class="qr-grid" id="qrGrid"></div>
      <div id="peersWrap" class="hide" style="margin-top:6px;display:grid;gap:8px">
        <strong style="font-size:12.5px">Nearby CrossXfer Desktop Peers (UDP Auto-Discovery)</strong>
        <div id="peersList" class="list"></div>
      </div>
    </div>
  </section>

  <section id="tab-usb" class="wrap hide" style="padding:0">
    <div class="grid">
      <div class="card">
        <h2>
          <span>Connected USB Devices</span>
          <button class="sec sm" id="refreshUsb">Scan USB</button>
        </h2>
        <p class="muted">Supports Android (Pure-Rust MTP + ADB Turbo) and iPhone/iPad (Pure-Rust AFC via macOS usbmuxd). Unlock your phone and tap File Transfer / Trust This Computer.</p>
        <div class="list" id="usbDevices"><p class="muted">No USB phones detected.</p></div>
      </div>
      <div class="card">
        <h2>
          <span id="usbBrowserTitle">Device Storage</span>
          <div style="display:flex;gap:6px">
            <button class="sec sm" id="usbUpBtn">Up</button>
            <button class="sec sm" id="usbRefreshDir">Refresh</button>
          </div>
        </h2>
        <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
          <select id="usbStorageSel" class="hide" style="background:#0b1120;color:var(--text);border:1px solid var(--line);border-radius:8px;padding:6px 8px;font-size:12px"></select>
          <span class="muted mono" id="usbPathLabel">—</span>
        </div>
        <div class="list" id="usbEntries"><p class="muted">Select a connected device to browse files.</p></div>
      </div>
    </div>
  </section>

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

let usbState = {{ deviceId: null, storageId: null, path: "", stack: [] }};

const $ = id => document.getElementById(id);
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({{"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}}[c]));
const fmt = b => {{
  b = Number(b || 0);
  const u = ["B","KB","MB","GB","TB"];
  let i = 0; while (b >= 1024 && i < u.length - 1) {{ b /= 1024; i++; }}
  return i === 0 ? `${{b}} B` : `${{b.toFixed(2)}} ${{u[i]}}`;
}};
const toast = (m, err) => {{
  const t = $("toast"); t.textContent = m;
  t.style.borderColor = err ? "var(--err)" : "var(--ok)";
  t.style.display = "block"; clearTimeout(t._t);
  t._t = setTimeout(() => t.style.display = "none", 3400);
}};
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

document.querySelectorAll(".tab").forEach(btn => {{
  btn.onclick = () => {{
    document.querySelectorAll(".tab").forEach(b => b.classList.remove("active"));
    btn.classList.add("active");
    ["hotspot","usb","transfers"].forEach(k => $(`tab-${{k}}`).classList.toggle("hide", k !== btn.dataset.tab));
    if (btn.dataset.tab === "usb") loadUsb();
    if (btn.dataset.tab === "transfers") loadTransfers();
  }};
}});

if (!IS_LOCAL) {{
  $("usbTabBtn").classList.add("hide");
  $("localActions").classList.add("hide");
  $("qrSection").classList.add("hide");
}}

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
    if (s.hotspot_active) {{
      hs.textContent = "Hotspot Ready"; hs.className = "pill ok";
    }} else if (s.endpoints.length) {{
      hs.textContent = "Local Wi-Fi Ready"; hs.className = "pill warn";
    }} else {{
      hs.textContent = "No Network"; hs.className = "pill";
    }}
    if (IS_LOCAL) {{
      const qr = $("qrGrid");
      qr.innerHTML = s.endpoints.length ? s.endpoints.map(ep => `
        <div class="qr-card">
          <div style="display:flex;justify-content:space-between;align-items:center;font-size:12px">
            <strong>${{esc(ep.label)}}</strong>
            <span class="pill ${{ep.kind.includes("hotspot") ? "ok" : ""}}">${{esc(ep.interface)}}</span>
          </div>
          <div class="qr-box">${{ep.qr_svg}}</div>
          <div class="mono">${{esc(ep.url)}}</div>
          <button class="sec sm" onclick="navigator.clipboard?.writeText('${{esc(ep.pair_url)}}');toast('Copied pairing link')">Copy Pairing Link</button>
        </div>`).join("") : `<p class="muted">Connect to a Wi-Fi hotspot or enable Mac Internet Sharing.</p>`;
      const pw = $("peersWrap");
      if (s.peers && s.peers.length) {{
        pw.classList.remove("hide");
        $("peersList").innerHTML = s.peers.map(p => `
          <div class="row"><div class="row-main"><div class="row-title">${{esc(p.name)}} (${{esc(p.os)}})</div><div class="row-sub mono">${{esc(p.url)}}</div></div><a class="btn sm sec" href="${{esc(p.url)}}" target="_blank">Open</a></div>`).join("");
      }} else {{
        pw.classList.add("hide");
      }}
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
          <div class="row-title">${{f.is_dir ? "📁" : "📄"}} ${{esc(f.name)}}</div>
          <div class="row-sub">${{f.is_dir ? "Folder" : fmt(f.size)}}</div>
        </div>
        ${{f.is_dir ? "" : `<a class="btn sm" href="/api/download?path=${{encodeURIComponent(f.path)}}${{authQuery()}}">Download</a>`}}
        ${{IS_LOCAL && usbState.deviceId && !f.is_dir ? `<button class="sec sm" onclick="pushToUsb('${{esc(f.path)}}')">→ USB</button>` : ""}}
        <button class="danger sm" onclick="delFile('${{esc(f.path)}}')">×</button>
      </div>`).join("");
  }} catch (e) {{}}
}}

async function delFile(path) {{
  try {{ await api("/api/files/delete", {{ method: "POST", headers: {{ "Content-Type": "application/json" }}, body: JSON.stringify({{ path }}) }}); toast("Deleted"); loadFiles(); }}
  catch (e) {{ toast(e.message, true); }}
}}

async function uploadFiles(files) {{
  if (!files || !files.length) return;
  $("uploadProgress").classList.remove("hide");
  for (const file of files) {{
    await new Promise((resolve, reject) => {{
      const xhr = new XMLHttpRequest();
      const started = performance.now();
      xhr.open("PUT", `/api/upload/raw?name=${{encodeURIComponent(file.name)}}&offset=0&final_chunk=true${{authQuery()}}`);
      if (AUTH) xhr.setRequestHeader("X-CrossXfer-Token", AUTH);
      xhr.upload.onprogress = e => {{
        if (!e.lengthComputable) return;
        const pct = Math.min(100, (e.loaded / e.total) * 100);
        const sec = Math.max(0.05, (performance.now() - started) / 1000);
        const mbps = (e.loaded / 1048576) / sec;
        $("upLabel").textContent = `${{file.name}} (${{pct.toFixed(0)}}%)`;
        $("upSpeed").textContent = `${{mbps.toFixed(1)}} MB/s`;
        $("upBar").style.width = `${{pct}}%`;
      }};
      xhr.onload = () => {{
        if (xhr.status >= 200 && xhr.status < 300) {{
          const r = JSON.parse(xhr.responseText || "{{}}");
          toast(`Uploaded ${{file.name}} (${{(r.speed_mbps || 0).toFixed(1)}} MB/s · verified)`);
          resolve();
        }} else {{
          toast(`Upload failed: ${{xhr.responseText}}`, true); resolve();
        }}
      }};
      xhr.onerror = () => {{ toast("Network error during upload", true); resolve(); }};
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
$("rotatePinBtn").onclick = async () => {{
  const r = await api("/api/pin/rotate", {{ method: "POST" }});
  $("pinCode").textContent = r.pin; toast("PIN rotated");
}};
$("hotspotBtn").onclick = async () => {{
  try {{ const r = await api("/api/hotspot/open", {{ method: "POST" }}); toast(r.message); }}
  catch (e) {{ toast(e.message, true); }}
}};
$("benchBtn").onclick = async () => {{
  $("benchResult").textContent = "Running 16 MB atomic stream + SHA-256 benchmark…";
  try {{
    const r = await api("/api/bench", {{ method: "POST" }});
    $("benchResult").textContent = `${{r.ok ? "PASS" : "FAIL"}} · Write+SHA256: ${{r.write_verify_mbps.toFixed(0)}} MB/s · Read+SHA256: ${{r.read_hash_mbps.toFixed(0)}} MB/s`;
  }} catch (e) {{ $("benchResult").textContent = e.message; }}
}};

async function loadUsb() {{
  if (!IS_LOCAL) return;
  try {{
    const d = await api("/api/usb/devices");
    $("usbBadge").textContent = `USB: ${{d.devices.length}}`;
    $("usbBadge").className = d.devices.length ? "pill ok" : "pill";
    const el = $("usbDevices");
    if (!d.devices.length) {{
      el.innerHTML = `<p class="muted">No Android or iPhone USB device detected. Plug in a cable, unlock your phone, and enable File Transfer / Trust.</p>`;
      return;
    }}
    el.innerHTML = d.devices.map(dev => `
      <div class="row">
        <div class="row-main">
          <div class="row-title">${{esc(dev.name)}}</div>
          <div class="row-sub">${{esc(dev.manufacturer)}} · ${{esc(dev.link_speed || "")}} · <span style="color:${{dev.status==="ready"?"#6ee7b7":"#fcd34d"}}">${{esc(dev.status)}}</span></div>
          ${{dev.note ? `<div class="row-sub">${{esc(dev.note)}}</div>` : ""}}
        </div>
        <button class="sm" onclick="browseUsb('${{esc(dev.id)}}', null, '')">Browse</button>
      </div>`).join("");
  }} catch (e) {{ toast(e.message, true); }}
}}

async function browseUsb(deviceId, storageId, path, pushStack = false) {{
  try {{
    const q = new URLSearchParams({{ device_id: deviceId }});
    if (storageId) q.set("storage_id", storageId);
    if (path) q.set("path", path);
    const d = await api(`/api/usb/browse?${{q.toString()}}`);
    if (pushStack && usbState.deviceId === deviceId) usbState.stack.push(usbState.path);
    if (usbState.deviceId !== deviceId) usbState.stack = [];
    usbState.deviceId = d.device_id;
    usbState.storageId = d.storage_id;
    usbState.path = d.path;
    $("usbPathLabel").textContent = `${{d.backend}} :: ${{d.path}}`;
    const sel = $("usbStorageSel");
    if (d.storages.length > 1) {{
      sel.classList.remove("hide");
      sel.innerHTML = d.storages.map(s => `<option value="${{esc(s.id)}}" ${{s.id===d.storage_id?"selected":""}}>${{esc(s.label)}} (${{fmt(s.free_bytes)}} free)</option>`).join("");
      sel.onchange = () => browseUsb(d.device_id, sel.value, "", false);
    }} else {{
      sel.classList.add("hide");
    }}
    const el = $("usbEntries");
    el.innerHTML = d.entries.length ? d.entries.map(e => `
      <div class="row">
        <div class="row-main">
          <div class="row-title">${{e.is_dir ? "📁" : "📄"}} ${{esc(e.name)}}</div>
          <div class="row-sub">${{e.is_dir ? "Folder" : fmt(e.size)}}</div>
        </div>
        ${{e.is_dir
          ? `<button class="sec sm" onclick="browseUsb('${{esc(d.device_id)}}','${{esc(d.storage_id)}}','${{esc(e.path)}}',true)">Open</button>`
          : `<button class="sm" onclick="pullUsb('${{esc(e.id)}}','${{esc(e.name)}}')">Pull to Mac</button>`}}
      </div>`).join("") : `<p class="muted">Empty folder.</p>`;
  }} catch (e) {{ toast(e.message, true); }}
}}

async function pullUsb(remoteRef, filename) {{
  toast(`Pulling ${{filename}}…`);
  try {{
    const r = await api("/api/usb/pull", {{
      method: "POST", headers: {{ "Content-Type": "application/json" }},
      body: JSON.stringify({{ device_id: usbState.deviceId, storage_id: usbState.storageId, remote_ref: remoteRef, filename }})
    }});
    toast(`Pulled ${{r.name}} (${{fmt(r.bytes)}})`);
    loadFiles();
  }} catch (e) {{ toast(e.message, true); }}
}}

async function pushToUsb(localPath) {{
  toast(`Sending ${{localPath}} to USB device…`);
  try {{
    const r = await api("/api/usb/push", {{
      method: "POST", headers: {{ "Content-Type": "application/json" }},
      body: JSON.stringify({{ device_id: usbState.deviceId, storage_id: usbState.storageId, local_path: localPath, remote_dir: usbState.path }})
    }});
    toast(`Sent ${{r.name}} to USB (${{fmt(r.bytes)}})`);
  }} catch (e) {{ toast(e.message, true); }}
}}

$("refreshUsb").onclick = loadUsb;
$("usbRefreshDir").onclick = () => usbState.deviceId && browseUsb(usbState.deviceId, usbState.storageId, usbState.path, false);
$("usbUpBtn").onclick = () => {{
  if (!usbState.deviceId) return;
  const prev = usbState.stack.pop() || (usbState.deviceId.startsWith("adb:") ? "/sdcard" : "/");
  browseUsb(usbState.deviceId, usbState.storageId, prev, false);
}};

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
  setInterval(loadUsb, 6000);
}} else {{
  loadStatus(); loadFiles();
}}
</script>
</body>
</html>"##
    )
}
