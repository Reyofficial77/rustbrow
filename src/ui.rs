// Self-contained UI templates implementing DESIGN.md tokens verbatim.
// Zero external fonts, zero em dashes, zero letter-initial favicon fallbacks.

const BASE_CSS: &str = r#"
:root {
  --bg-canvas: #181A1F;
  --bg-surface: #21242B;
  --bg-elevated: #282C35;
  --bg-hover: #2B303A;
  --bg-pressed: #343A46;
  --border-default: #323742;
  --border-strong: #464D5C;
  --text-primary: #EDEBE6;
  --text-secondary: #A8AEBA;
  --text-muted: #868D9B;
  --accent-rust: #E07A47;
  --accent-rust-hover: #EA8E5F;
  --accent-rust-press: #D06B38;
  --status-danger: #E06C65;
  --status-success: #6FAF83;
  --font-ui: "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
  --font-mono: "Cascadia Mono", Consolas, ui-monospace, monospace;
  --radius-sm: 4px;
  --radius-md: 6px;
  --radius-lg: 8px;
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

html, body {
  background: var(--bg-canvas);
  color: var(--text-primary);
  font-family: var(--font-ui);
  font-size: 13px;
  line-height: 1.45;
  overflow-x: hidden;
  -webkit-font-smoothing: antialiased;
}

button, input {
  font-family: inherit;
  color: inherit;
}

button {
  background: transparent;
  border: none;
  cursor: pointer;
}

button:focus-visible,
input:focus-visible,
a:focus-visible {
  outline: 2px solid var(--accent-rust);
  outline-offset: -2px;
}

.icon-img {
  display: block;
  object-fit: contain;
  flex-shrink: 0;
  border-radius: var(--radius-sm);
}

.globe-svg {
  display: block;
  flex-shrink: 0;
  color: var(--text-muted);
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    transition-duration: 0.01ms !important;
    animation-duration: 0.01ms !important;
  }
}
"#;

const GLOBE_SVG: &str = r##"<svg class="globe-svg" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="8" r="6"/><path d="M2.2 8h11.6"/><path d="M8 2a8.5 8.5 0 0 1 0 12"/><path d="M8 2a8.5 8.5 0 0 0 0 12"/></svg>"##;

pub fn chrome_html() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>RustBrow Chrome</title>
<style>
{BASE_CSS}
html, body {{
  height: 80px;
  overflow: hidden;
  user-select: none;
}}

.chrome {{
  display: flex;
  flex-direction: column;
  height: 80px;
  width: 100%;
  background: var(--bg-canvas);
}}

.tab-strip {{
  display: flex;
  align-items: flex-end;
  height: 36px;
  padding: 4px 8px 0 8px;
  gap: 2px;
  background: var(--bg-canvas);
  overflow: hidden;
}}

.tabs-list {{
  display: flex;
  align-items: flex-end;
  gap: 2px;
  min-width: 0;
  flex: 1 1 auto;
  overflow: hidden;
}}

.tab {{
  position: relative;
  display: flex;
  align-items: center;
  gap: 8px;
  height: 32px;
  min-width: 68px;
  max-width: 220px;
  flex: 1 1 180px;
  padding: 0 6px 0 10px;
  border-radius: var(--radius-md) var(--radius-md) 0 0;
  background: var(--bg-canvas);
  color: var(--text-secondary);
  font-size: 12px;
  font-weight: 500;
  border-right: 1px solid var(--border-default);
  transition: background-color 120ms ease, color 120ms ease;
}}

.tab:hover {{
  background: var(--bg-hover);
  color: var(--text-primary);
}}

.tab.active {{
  background: var(--bg-surface);
  color: var(--text-primary);
  font-size: 13px;
  border-top: 2px solid var(--accent-rust);
  border-right-color: var(--border-default);
  border-left: 1px solid var(--border-default);
}}

.tab:focus-visible {{
  outline: 2px solid var(--accent-rust);
  outline-offset: -2px;
}}

.tab-icon-slot {{
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}}

.tab-title {{
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}}

.tab-close {{
  display: flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  border-radius: var(--radius-sm);
  color: var(--text-muted);
  transition: background-color 100ms ease, color 100ms ease;
}}

.tab-close:hover {{
  background: var(--bg-pressed);
  color: var(--text-primary);
}}

.icon-btn {{
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  flex-shrink: 0;
  border-radius: var(--radius-md);
  color: var(--text-secondary);
  transition: background-color 120ms ease, color 120ms ease;
}}

.icon-btn:hover:not(:disabled) {{
  background: var(--bg-hover);
  color: var(--text-primary);
}}

.icon-btn:active:not(:disabled) {{
  background: var(--bg-pressed);
}}

.icon-btn:disabled {{
  opacity: 0.4;
  cursor: default;
}}

.new-tab-btn {{
  margin-left: 4px;
}}

.toolbar {{
  position: relative;
  display: flex;
  align-items: center;
  height: 44px;
  padding: 0 8px;
  gap: 4px;
  background: var(--bg-surface);
  border-bottom: 1px solid var(--border-default);
}}

.addr-wrap {{
  display: flex;
  align-items: center;
  flex: 1 1 auto;
  min-width: 120px;
  height: 30px;
  margin: 0 4px;
  padding: 0 4px 0 8px;
  gap: 8px;
  background: var(--bg-canvas);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-lg);
  transition: border-color 120ms ease;
}}

.addr-wrap:hover {{
  border-color: var(--border-strong);
}}

.addr-wrap:focus-within {{
  border-color: var(--accent-rust);
  box-shadow: inset 0 0 0 1px var(--accent-rust);
}}

.addr-input {{
  flex: 1 1 auto;
  min-width: 0;
  height: 100%;
  background: transparent;
  border: none;
  outline: none;
  color: var(--text-primary);
  font-size: 13px;
}}

.addr-input::placeholder {{
  color: var(--text-muted);
}}

.bookmark-btn {{
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
}}

.bookmark-btn:hover:not(:disabled) {{
  color: var(--text-primary);
  background: var(--bg-hover);
}}

.bookmark-btn.saved {{
  color: var(--accent-rust);
}}

.bookmark-btn:disabled {{
  opacity: 0.35;
  cursor: default;
}}

.progress-bar {{
  position: absolute;
  left: 0;
  bottom: -1px;
  height: 2px;
  width: 0;
  background: var(--accent-rust);
  opacity: 0;
  transition: width 150ms ease, opacity 120ms ease;
  pointer-events: none;
}}

.progress-bar.active {{
  width: 68%;
  opacity: 1;
}}

.error-dot {{
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--status-danger);
  display: none;
  flex-shrink: 0;
}}
</style>
</head>
<body>
<header class="chrome" role="banner">
  <div class="tab-strip" role="tablist" aria-label="Tab browser">
    <div id="tabs" class="tabs-list"></div>
    <button id="btn-new-tab" class="icon-btn new-tab-btn" type="button" aria-label="Tab baru" title="Tab baru (Ctrl+T)">
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M8 3.2v9.6M3.2 8h9.6"/></svg>
    </button>
  </div>
  <nav class="toolbar" aria-label="Navigasi browser">
    <button id="btn-back" class="icon-btn" type="button" aria-label="Kembali" title="Kembali (Alt+Left)" disabled>
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10 3.5 5.5 8 10 12.5"/></svg>
    </button>
    <button id="btn-fwd" class="icon-btn" type="button" aria-label="Maju" title="Maju (Alt+Right)" disabled>
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M6 3.5 10.5 8 6 12.5"/></svg>
    </button>
    <button id="btn-reload" class="icon-btn" type="button" aria-label="Muat ulang" title="Muat ulang (F5 / Ctrl+R)">
      <svg id="icon-reload" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M13 8a5 5 0 1 1-1.3-3.4"/><path d="M13 3v3h-3"/></svg>
      <svg id="icon-stop" style="display:none" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/></svg>
    </button>

    <form id="addr-form" class="addr-wrap" autocomplete="off">
      <span id="addr-icon" class="tab-icon-slot" aria-hidden="true">{GLOBE_SVG}</span>
      <input id="addr-input" class="addr-input" type="text" spellcheck="false" placeholder="Cari atau masukkan alamat situs" aria-label="Address dan pencarian">
      <button id="btn-bookmark" class="bookmark-btn" type="button" aria-label="Simpan bookmark" title="Simpan bookmark" disabled>
        <svg id="icon-star-off" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M8 2.2l1.8 3.6 4 .6-2.9 2.8.7 4-3.6-1.9-3.6 1.9.7-4-2.9-2.8 4-.6L8 2.2z"/></svg>
        <svg id="icon-star-on" style="display:none" width="16" height="16" viewBox="0 0 16 16" fill="currentColor" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"><path d="M8 2.2l1.8 3.6 4 .6-2.9 2.8.7 4-3.6-1.9-3.6 1.9.7-4-2.9-2.8 4-.6L8 2.2z"/></svg>
      </button>
    </form>

    <button id="btn-bookmarks" class="icon-btn" type="button" aria-label="Buka Bookmarks" title="Bookmarks">
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M4 2.5h8v11l-4-2.6-4 2.6v-11z"/></svg>
    </button>
    <button id="btn-history" class="icon-btn" type="button" aria-label="Buka History" title="History">
      <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><circle cx="8" cy="8" r="5.5"/><path d="M8 4.8V8l2.2 1.6"/></svg>
    </button>
    <div id="progress" class="progress-bar" aria-hidden="true"></div>
  </nav>
</header>
<script>
const GLOBE_HTML = `{GLOBE_SVG}`;
const send = (payload) => window.ipc.postMessage(JSON.stringify(payload));

const tabsEl = document.getElementById('tabs');
const addrForm = document.getElementById('addr-form');
const addrInput = document.getElementById('addr-input');
const addrIcon = document.getElementById('addr-icon');
const btnBack = document.getElementById('btn-back');
const btnFwd = document.getElementById('btn-fwd');
const btnReload = document.getElementById('btn-reload');
const iconReload = document.getElementById('icon-reload');
const iconStop = document.getElementById('icon-stop');
const btnBookmark = document.getElementById('btn-bookmark');
const starOff = document.getElementById('icon-star-off');
const starOn = document.getElementById('icon-star-on');
const progressEl = document.getElementById('progress');

document.getElementById('btn-new-tab').addEventListener('click', () => send({{ cmd: 'new_tab' }}));
btnBack.addEventListener('click', () => send({{ cmd: 'go_back' }}));
btnFwd.addEventListener('click', () => send({{ cmd: 'go_forward' }}));
btnReload.addEventListener('click', () => send({{ cmd: 'reload_or_stop' }}));
btnBookmark.addEventListener('click', () => send({{ cmd: 'toggle_bookmark' }}));
document.getElementById('btn-bookmarks').addEventListener('click', () => send({{ cmd: 'open_bookmarks' }}));
document.getElementById('btn-history').addEventListener('click', () => send({{ cmd: 'open_history' }}));

addrForm.addEventListener('submit', (e) => {{
  e.preventDefault();
  const value = addrInput.value.trim();
  if (!value) return;
  addrInput.blur();
  send({{ cmd: 'navigate', url: value }});
}});

addrInput.addEventListener('focus', () => addrInput.select());

function makeIconNode(faviconUri, size) {{
  if (faviconUri && faviconUri.startsWith('data:image/')) {{
    const img = document.createElement('img');
    img.className = 'icon-img';
    img.src = faviconUri;
    img.width = size;
    img.height = size;
    img.alt = '';
    img.onerror = () => {{
      const wrap = document.createElement('span');
      wrap.innerHTML = GLOBE_HTML;
      img.replaceWith(wrap.firstChild);
    }};
    return img;
  }}
  const wrap = document.createElement('span');
  wrap.innerHTML = GLOBE_HTML;
  return wrap.firstChild;
}}

let lastActiveId = null;

window.__rustbrow = {{
  focusAddress() {{
    addrInput.focus();
    addrInput.select();
  }},
  updateState(state) {{
    tabsEl.textContent = '';
    for (const tab of state.tabs) {{
      const el = document.createElement('div');
      el.className = tab.id === state.active_id ? 'tab active' : 'tab';
      el.setAttribute('role', 'tab');
      el.setAttribute('aria-selected', tab.id === state.active_id ? 'true' : 'false');
      el.tabIndex = 0;
      el.title = tab.title || tab.url;

      const iconSlot = document.createElement('span');
      iconSlot.className = 'tab-icon-slot';
      iconSlot.appendChild(makeIconNode(tab.favicon, 16));

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = tab.title || 'Tab Baru';

      const closeBtn = document.createElement('button');
      closeBtn.type = 'button';
      closeBtn.className = 'tab-close';
      closeBtn.setAttribute('aria-label', 'Tutup tab ' + (tab.title || ''));
      closeBtn.title = 'Tutup tab (Ctrl+W)';
      closeBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M3 3l6 6M9 3l-6 6"/></svg>';
      closeBtn.addEventListener('click', (e) => {{
        e.stopPropagation();
        send({{ cmd: 'close_tab', id: tab.id }});
      }});

      el.addEventListener('click', () => send({{ cmd: 'switch_tab', id: tab.id }}));
      el.addEventListener('keydown', (e) => {{
        if (e.key === 'Enter' || e.key === ' ') {{
          e.preventDefault();
          send({{ cmd: 'switch_tab', id: tab.id }});
        }}
      }});

      el.append(iconSlot, title, closeBtn);
      tabsEl.appendChild(el);
    }}

    const active = state.tabs.find((t) => t.id === state.active_id);
    if (!active) return;

    const switched = lastActiveId !== active.id;
    lastActiveId = active.id;
    const isInternal = active.url.startsWith('rustbrow://');

    if (switched || document.activeElement !== addrInput) {{
      addrInput.value = active.url === 'rustbrow://newtab' ? '' : active.url;
    }}

    addrIcon.textContent = '';
    addrIcon.appendChild(makeIconNode(isInternal ? null : active.favicon, 16));

    btnBack.disabled = !active.can_go_back;
    btnFwd.disabled = !active.can_go_forward;

    iconReload.style.display = active.loading ? 'none' : 'block';
    iconStop.style.display = active.loading ? 'block' : 'none';
    btnReload.setAttribute('aria-label', active.loading ? 'Hentikan' : 'Muat ulang');
    btnReload.title = active.loading ? 'Hentikan pemuatan' : 'Muat ulang (F5 / Ctrl+R)';
    progressEl.classList.toggle('active', !!active.loading);

    const canBookmark = !isInternal && (active.url.startsWith('http://') || active.url.startsWith('https://'));
    btnBookmark.disabled = !canBookmark;
    btnBookmark.classList.toggle('saved', canBookmark && !!state.is_bookmarked);
    starOff.style.display = canBookmark && state.is_bookmarked ? 'none' : 'block';
    starOn.style.display = canBookmark && state.is_bookmarked ? 'block' : 'none';
    const bmLabel = state.is_bookmarked ? 'Hapus bookmark' : 'Simpan bookmark';
    btnBookmark.setAttribute('aria-label', bmLabel);
    btnBookmark.title = bmLabel;
  }}
}};

send({{ cmd: 'ready' }});
</script>
</body>
</html>
"##
    )
}

pub fn newtab_html(shortcuts_json: &str) -> String {
    // Cegah judul berisi "</script>" keluar dari blok script.
    let shortcuts_json = shortcuts_json.replace('<', "\\u003c");
    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Tab Baru</title>
<style>
{BASE_CSS}
main {{
  max-width: 680px;
  margin: 0 auto;
  padding: 96px 24px 48px 24px;
}}

.brand {{
  font-size: 24px;
  font-weight: 600;
  line-height: 1.25;
  color: var(--text-primary);
  margin-bottom: 24px;
}}

.search-form {{
  display: flex;
  align-items: center;
  height: 44px;
  background: var(--bg-surface);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-lg);
  padding: 4px 4px 4px 12px;
  gap: 8px;
  transition: border-color 120ms ease;
}}

.search-form:hover {{
  border-color: var(--border-strong);
}}

.search-form:focus-within {{
  border-color: var(--accent-rust);
  box-shadow: inset 0 0 0 1px var(--accent-rust);
}}

.search-input {{
  flex: 1 1 auto;
  min-width: 0;
  height: 100%;
  background: transparent;
  border: none;
  outline: none;
  font-size: 13px;
  color: var(--text-primary);
}}

.search-input::placeholder {{
  color: var(--text-muted);
}}

.btn-primary {{
  height: 36px;
  padding: 0 16px;
  border-radius: var(--radius-md);
  background: var(--accent-rust);
  color: #181A1F;
  font-size: 12px;
  font-weight: 600;
  flex-shrink: 0;
  transition: background-color 120ms ease;
}}

.btn-primary:hover {{
  background: var(--accent-rust-hover);
}}

.btn-primary:active {{
  background: var(--accent-rust-press);
}}

.btn-primary:focus-visible {{
  outline: 2px solid var(--text-primary);
  outline-offset: 2px;
}}

.error-msg {{
  margin-top: 8px;
  font-size: 12px;
  color: var(--status-danger);
  min-height: 18px;
}}

.shortcuts-section {{
  margin-top: 32px;
}}

.section-label {{
  font-size: 12px;
  font-weight: 500;
  color: var(--text-secondary);
  margin-bottom: 12px;
}}

.grid {{
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
}}

@media (max-width: 639px) {{
  .grid {{
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }}
  main {{
    padding-top: 56px;
  }}
}}

.tile {{
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  min-height: 88px;
  padding: 12px 10px;
  background: var(--bg-surface);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  text-align: center;
  transition: background-color 120ms ease, border-color 120ms ease;
}}

.tile:hover {{
  background: var(--bg-hover);
  border-color: var(--border-strong);
}}

.tile:active {{
  background: var(--bg-pressed);
}}

.tile-title {{
  width: 100%;
  font-size: 12px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}

.empty-note {{
  font-size: 13px;
  color: var(--text-muted);
  padding: 16px 0;
  border-top: 1px solid var(--border-default);
}}
</style>
</head>
<body>
<main>
  <h1 class="brand">RustBrow</h1>
  <form id="newtab-form" class="search-form" autocomplete="off">
    <svg class="globe-svg" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5 13.5 13.5"/></svg>
    <input id="q" class="search-input" type="text" placeholder="Cari atau masukkan alamat situs" aria-label="Cari atau masukkan URL" autofocus>
    <button class="btn-primary" type="submit">Buka</button>
  </form>
  <p id="err" class="error-msg" role="alert"></p>

  <section class="shortcuts-section" aria-label="Shortcut bookmark">
    <div id="shortcuts-header" class="section-label" style="display:none">Bookmark terbaru</div>
    <div id="grid" class="grid"></div>
    <p id="empty" class="empty-note" style="display:none">Belum ada bookmark. Klik ikon bintang di address bar untuk menambah shortcut.</p>
  </section>
</main>
<script>
const GLOBE_24 = `<svg class="globe-svg" width="24" height="24" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="8" r="6"/><path d="M2.2 8h11.6"/><path d="M8 2a8.5 8.5 0 0 1 0 12"/><path d="M8 2a8.5 8.5 0 0 0 0 12"/></svg>`;
const shortcuts = {shortcuts_json};
const send = (payload) => window.ipc.postMessage(JSON.stringify(payload));

const form = document.getElementById('newtab-form');
const input = document.getElementById('q');
const err = document.getElementById('err');
form.addEventListener('submit', (e) => {{
  e.preventDefault();
  const val = input.value.trim();
  if (!val) {{
    err.textContent = 'Masukkan URL atau kata kunci pencarian.';
    input.focus();
    return;
  }}
  err.textContent = '';
  send({{ cmd: 'navigate', url: val }});
}});

const grid = document.getElementById('grid');
const header = document.getElementById('shortcuts-header');
const empty = document.getElementById('empty');

if (!shortcuts.length) {{
  empty.style.display = 'block';
}} else {{
  header.style.display = 'block';
  for (const item of shortcuts) {{
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'tile';
    btn.title = item.url;
    if (item.favicon && item.favicon.startsWith('data:image/')) {{
      const img = document.createElement('img');
      img.className = 'icon-img';
      img.width = 24;
      img.height = 24;
      img.src = item.favicon;
      img.alt = '';
      img.onerror = () => {{
        const w = document.createElement('span');
        w.innerHTML = GLOBE_24;
        img.replaceWith(w.firstChild);
      }};
      btn.appendChild(img);
    }} else {{
      const w = document.createElement('span');
      w.innerHTML = GLOBE_24;
      btn.appendChild(w.firstChild);
    }}
    const title = document.createElement('span');
    title.className = 'tile-title';
    title.textContent = item.title || item.url;
    btn.appendChild(title);
    btn.addEventListener('click', () => send({{ cmd: 'navigate', url: item.url }}));
    grid.appendChild(btn);
  }}
}}
</script>
</body>
</html>
"##
    )
}

pub fn list_page_html(kind: &str, items_json: &str) -> String {
    let is_history = kind == "history";
    let title = if is_history { "History" } else { "Bookmarks" };
    let empty_text = if is_history {
        "Riwayat kosong."
    } else {
        "Belum ada bookmark."
    };
    let clear_btn = if is_history {
        r#"<button id="btn-clear" class="btn-danger" type="button">Hapus semua</button>"#
    } else {
        ""
    };
    let delete_cmd = if is_history { "delete_history" } else { "delete_bookmark" };
    let max_width = if is_history { "760px" } else { "680px" };
    let items_json = items_json.replace('<', "\\u003c");

    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<style>
{BASE_CSS}
main {{
  max-width: {max_width};
  margin: 0 auto;
  padding: 32px 24px 48px 24px;
}}

.page-header {{
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}}

h1 {{
  font-size: 16px;
  font-weight: 600;
  line-height: 1.35;
  color: var(--text-primary);
}}

.controls {{
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}}

.search-input {{
  flex: 1 1 auto;
  min-width: 0;
  height: 40px;
  padding: 0 12px;
  background: var(--bg-surface);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  font-size: 13px;
  color: var(--text-primary);
}}

.search-input::placeholder {{
  color: var(--text-muted);
}}

.search-input:hover {{
  border-color: var(--border-strong);
}}

.search-input:focus-visible {{
  outline: none;
  border-color: var(--accent-rust);
  box-shadow: inset 0 0 0 1px var(--accent-rust);
}}

.btn-danger {{
  height: 36px;
  padding: 0 12px;
  border: 1px solid var(--border-default);
  border-radius: var(--radius-md);
  color: var(--status-danger);
  font-size: 12px;
  font-weight: 500;
  background: var(--bg-surface);
  transition: background-color 120ms ease, border-color 120ms ease;
}}

.btn-danger:hover {{
  background: var(--bg-hover);
  border-color: var(--status-danger);
}}

.btn-danger.confirming {{
  background: var(--status-danger);
  color: #181A1F;
  border-color: var(--status-danger);
  font-weight: 600;
}}

.list {{
  border-top: 1px solid var(--border-default);
}}

.row {{
  display: flex;
  align-items: center;
  min-height: 44px;
  padding: 8px 6px;
  gap: 12px;
  border-bottom: 1px solid var(--border-default);
  transition: background-color 100ms ease;
}}

.row:hover {{
  background: var(--bg-hover);
}}

.row-main {{
  display: flex;
  align-items: center;
  flex: 1 1 auto;
  min-width: 0;
  gap: 10px;
  text-align: left;
  padding: 2px 0;
}}

.row-text {{
  min-width: 0;
  flex: 1 1 auto;
}}

.row-title {{
  font-size: 13px;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}

.row-url {{
  font-size: 11px;
  color: var(--text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}

.row-time {{
  font-size: 11px;
  color: var(--text-muted);
  white-space: nowrap;
  flex-shrink: 0;
}}

.row-del {{
  display: flex;
  align-items: center;
  justify-content: center;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--radius-sm);
  font-size: 12px;
  color: var(--text-secondary);
  flex-shrink: 0;
}}

.row-del:hover {{
  color: var(--status-danger);
  background: var(--bg-pressed);
}}

.empty {{
  padding: 24px 0;
  color: var(--text-muted);
  font-size: 13px;
  border-top: 1px solid var(--border-default);
}}

@media (max-width: 639px) {{
  .row-url, .row-time {{
    display: none;
  }}
}}
</style>
</head>
<body>
<main>
  <header class="page-header">
    <h1>{title}</h1>
    {clear_btn}
  </header>
  <div class="controls">
    <input id="filter" class="search-input" type="search" placeholder="Cari judul atau URL" aria-label="Cari di {title}">
  </div>
  <div id="list" class="list" role="list"></div>
  <p id="empty" class="empty" style="display:none"></p>
</main>
<script>
const GLOBE_HTML = `{GLOBE_SVG}`;
const IS_HISTORY = {is_history};
const EMPTY_TEXT = {empty_text:?};
const DELETE_CMD = {delete_cmd:?};
let items = {items_json};
const send = (payload) => window.ipc.postMessage(JSON.stringify(payload));

const listEl = document.getElementById('list');
const emptyEl = document.getElementById('empty');
const filterEl = document.getElementById('filter');
const clearBtn = document.getElementById('btn-clear');

if (clearBtn) {{
  let armed = false;
  let timer = null;
  clearBtn.addEventListener('click', () => {{
    if (!items.length) return;
    if (!armed) {{
      armed = true;
      clearBtn.classList.add('confirming');
      clearBtn.textContent = 'Klik lagi untuk hapus semua';
      timer = setTimeout(() => {{
        armed = false;
        clearBtn.classList.remove('confirming');
        clearBtn.textContent = 'Hapus semua';
      }}, 4000);
      return;
    }}
    clearTimeout(timer);
    armed = false;
    clearBtn.classList.remove('confirming');
    clearBtn.textContent = 'Hapus semua';
    items = [];
    send({{ cmd: 'clear_history' }});
    render();
  }});
}}

function formatTime(unixSec) {{
  if (!unixSec) return '';
  const d = new Date(unixSec * 1000);
  return d.toLocaleString('id-ID', {{ day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit' }});
}}

function render() {{
  const q = filterEl.value.trim().toLowerCase();
  const filtered = q
    ? items.filter((it) => (it.title || '').toLowerCase().includes(q) || (it.url || '').toLowerCase().includes(q))
    : items;

  listEl.textContent = '';
  if (!filtered.length) {{
    listEl.style.display = 'none';
    emptyEl.style.display = 'block';
    emptyEl.textContent = q ? 'Tidak ada hasil untuk "' + filterEl.value.trim() + '".' : EMPTY_TEXT;
    return;
  }}

  listEl.style.display = 'block';
  emptyEl.style.display = 'none';

  for (const item of filtered) {{
    const row = document.createElement('div');
    row.className = 'row';
    row.setAttribute('role', 'listitem');

    const openBtn = document.createElement('button');
    openBtn.type = 'button';
    openBtn.className = 'row-main';
    openBtn.title = item.url;

    if (item.favicon && item.favicon.startsWith('data:image/')) {{
      const img = document.createElement('img');
      img.className = 'icon-img';
      img.width = 16;
      img.height = 16;
      img.src = item.favicon;
      img.alt = '';
      img.onerror = () => {{
        const w = document.createElement('span');
        w.innerHTML = GLOBE_HTML;
        img.replaceWith(w.firstChild);
      }};
      openBtn.appendChild(img);
    }} else {{
      const w = document.createElement('span');
      w.innerHTML = GLOBE_HTML;
      openBtn.appendChild(w.firstChild);
    }}

    const text = document.createElement('div');
    text.className = 'row-text';
    const t = document.createElement('div');
    t.className = 'row-title';
    t.textContent = item.title || item.url;
    const u = document.createElement('div');
    u.className = 'row-url';
    u.textContent = item.url;
    text.append(t, u);
    openBtn.appendChild(text);
    openBtn.addEventListener('click', () => send({{ cmd: 'navigate', url: item.url }}));

    row.appendChild(openBtn);

    if (IS_HISTORY) {{
      const time = document.createElement('span');
      time.className = 'row-time';
      time.textContent = formatTime(item.ts);
      row.appendChild(time);
    }}

    const del = document.createElement('button');
    del.type = 'button';
    del.className = 'row-del';
    del.textContent = 'Hapus';
    del.setAttribute('aria-label', 'Hapus ' + (item.title || item.url));
    del.addEventListener('click', () => {{
      items = items.filter((it) => it.id !== item.id);
      send({{ cmd: DELETE_CMD, id: item.id }});
      render();
    }});
    row.appendChild(del);

    listEl.appendChild(row);
  }}
}}

filterEl.addEventListener('input', render);
render();
</script>
</body>
</html>
"##
    )
}

pub fn error_html(attempted: &str, message: &str) -> String {
    let safe_url = escape_html(attempted);
    let safe_msg = escape_html(message);
    format!(
        r##"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<title>Tidak dapat membuka halaman</title>
<style>
{BASE_CSS}
main {{
  max-width: 560px;
  margin: 0 auto;
  padding: 96px 24px;
}}
h1 {{
  font-size: 20px;
  font-weight: 600;
  margin-bottom: 8px;
}}
p {{
  color: var(--text-secondary);
  margin-bottom: 8px;
}}
.url {{
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--status-danger);
  word-break: break-all;
  margin-bottom: 24px;
}}
.actions {{
  display: flex;
  gap: 8px;
}}
.btn-primary {{
  height: 36px;
  padding: 0 16px;
  border-radius: var(--radius-md);
  background: var(--accent-rust);
  color: #181A1F;
  font-size: 12px;
  font-weight: 600;
}}
.btn-secondary {{
  height: 36px;
  padding: 0 16px;
  border-radius: var(--radius-md);
  background: var(--bg-surface);
  border: 1px solid var(--border-default);
  color: var(--text-primary);
  font-size: 12px;
  font-weight: 500;
}}
</style>
</head>
<body>
<main>
  <h1>Halaman tidak dapat dibuka</h1>
  <p>{safe_msg}</p>
  <p class="url">{safe_url}</p>
  <div class="actions">
    <button class="btn-primary" type="button" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'reload_or_stop'}}))">Muat ulang</button>
    <button class="btn-secondary" type="button" onclick="window.ipc.postMessage(JSON.stringify({{cmd:'navigate',url:'rustbrow://newtab'}}))">Kembali ke tab baru</button>
  </div>
</main>
</body>
</html>
"##
    )
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
