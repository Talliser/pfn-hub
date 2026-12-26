/* PFN Hub — Variant 1 Desktop UI (Tauri v2 + Rust) */
(function () {
  const { request, subscribe, pickDirectory, pickExecutable, isDesktop } = window.PFN_TRANSPORT;
  const I18N = window.PFN_I18N;

  const IC = {
    hub: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="2" y="2" width="5" height="5" rx="1"/><rect x="9" y="2" width="5" height="5" rx="1"/><rect x="2" y="9" width="5" height="5" rx="1"/><rect x="9" y="9" width="5" height="5" rx="1"/></svg>',
    settings: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="8" cy="8" r="2.5"/><path d="M8 1.5v1.6M8 12.9v1.6M1.5 8h1.6M12.9 8h1.6M3.4 3.4l1.1 1.1M11.5 11.5l1.1 1.1M12.6 3.4l-1.1 1.1M4.5 11.5l-1.1 1.1"/></svg>',
    search: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="7" cy="7" r="4.5"/><path d="M10.5 10.5L14 14"/></svg>',
    plus: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M8 3v10M3 8h10"/></svg>',
    sidebar: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="2" y="2.5" width="12" height="11" rx="2"/><path d="M6 2.5v11"/></svg>',
    play: '<svg class="ic-xs" viewBox="0 0 16 16" fill="currentColor"><path d="M4.5 3.2L12.8 8l-8.3 4.8V3.2z"/></svg>',
    stop: '<svg class="ic-xs" viewBox="0 0 16 16" fill="currentColor"><rect x="3.5" y="3.5" width="9" height="9" rx="1.5"/></svg>',
    restart: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M13 8a5 5 0 1 1-1.3-3.4"/><path d="M13 2.5v2.7h-2.7"/></svg>',
    external: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M9.5 2.5h4v4M13.5 2.5L7 9M6.5 4H3.5a1 1 0 0 0-1 1v7.5a1 1 0 0 0 1 1H11a1 1 0 0 0 1-1v-3"/></svg>',
    fullscreen: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M2.5 6V2.5H6M10 2.5h3.5V6M13.5 10v3.5H10M6 13.5H2.5V10"/></svg>',
    exitFullscreen: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M6 2.5V6H2.5M10 6V2.5h3.5M10 13.5V10h3.5M6 10v3.5H2.5"/></svg>',
    desktop: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><rect x="2" y="2.5" width="12" height="8.5" rx="1.2"/><path d="M5.5 13.5h5M8 11v2.5"/></svg>',
    tablet: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><rect x="3.5" y="2" width="9" height="12" rx="1.3"/><path d="M7.5 12h1"/></svg>',
    mobile: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4"><rect x="4.8" y="2" width="6.4" height="12" rx="1.2"/><path d="M7.6 12h.8"/></svg>',
    terminal: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M3 4.5L6.5 8 3 11.5M8 11.5h5"/></svg>',
    star: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M8 2.2l1.8 3.6 4 .6-2.9 2.8.7 4-3.6-1.9-3.6 1.9.7-4-2.9-2.8 4-.6L8 2.2z"/></svg>',
    starFilled: '<svg class="ic-xs" viewBox="0 0 16 16" fill="currentColor"><path d="M8 2.2l1.8 3.6 4 .6-2.9 2.8.7 4-3.6-1.9-3.6 1.9.7-4-2.9-2.8 4-.6L8 2.2z"/></svg>',
    camera: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M2.5 5.5h2l1-1.8h5l1 1.8h2v7h-11z"/><circle cx="8" cy="8.8" r="2"/></svg>',
    folder: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M2 4.5a1 1 0 0 1 1-1h3.2l1.2 1.5H13a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1v-7.5z"/></svg>',
    code: '<svg class="ic-xs" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M5.5 4.5L2 8l3.5 3.5M10.5 4.5L14 8l-3.5 3.5M9 3.2L7 12.8"/></svg>',
  };

  const state = {
    projects: [],
    runtime: {}, // id -> { status, pid, detected_url, started_at_ms, last_error, logs, thumbnail_data_url, thumbnail_updated_at }
    settings: {
      language: "ru",
      theme: "system",
      browser_mode: "system",
      custom_browser_path: "",
      auto_open_browser: false,
      sidebar_collapsed: false,
      last_project_id: null,
    },
    configDir: "",
    platform: "windows",
    view: "hub", // hub | project | settings
    filter: "all", // all | favorites | running
    selectedId: null,
    projectTab: "preview", // preview | console | tools | config
    viewport: "desktop", // desktop | tablet | mobile
    splitConsole: false,
    splitHeight: 190,
    previewFullscreen: false,
    previewUrlOverride: {}, // projectId -> active url string
    logFilter: "",
    gitCache: {}, // projectId -> GitStatusInfo
    portCache: {}, // projectId -> PortListener[]
    qrCache: {}, // projectId -> QrPayload
  };

  let previewResizeObserver = null;
  let previewSyncTimer = null;
  let toastTimer = null;
  let previewGen = 0;
  let lastPreviewKey = "";
  let previewCreated = false;

  function t(key) {
    const lang = I18N.locales[state.settings.language] ? state.settings.language : "ru";
    return I18N.locales[lang][key] || I18N.locales.en[key] || key;
  }

  function esc(str) {
    return String(str == null ? "" : str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function showToast(msg) {
    const el = document.getElementById("toast");
    if (!el) return;
    el.textContent = msg;
    el.classList.add("visible");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove("visible"), 2200);
  }

  function getRuntime(id) {
    if (!state.runtime[id]) {
      state.runtime[id] = {
        id,
        status: "stopped",
        pid: null,
        detected_url: null,
        started_at_ms: null,
        last_error: null,
        logs: [],
        thumbnail_data_url: null,
        thumbnail_updated_at: null,
      };
    }
    return state.runtime[id];
  }

  function getProject(id) {
    return state.projects.find((p) => p.id === id) || null;
  }

  function effectiveUrl(project) {
    if (!project) return "";
    if (state.previewUrlOverride[project.id]) return state.previewUrlOverride[project.id];
    const rt = getRuntime(project.id);
    if (rt.detected_url) return rt.detected_url;
    if (project.url) return project.url;
    if (project.port) return `http://127.0.0.1:${project.port}/`;
    return "";
  }

  function projectInitials(name) {
    const parts = String(name || "P").trim().split(/\s+/);
    if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase();
    return String(name || "PF").slice(0, 2).toUpperCase();
  }

  function applyThemeAndLang() {
    const root = document.documentElement;
    root.lang = state.settings.language || "ru";
    if (state.settings.theme === "light" || state.settings.theme === "dark") {
      root.setAttribute("data-theme", state.settings.theme);
    } else {
      root.removeAttribute("data-theme");
    }
    updateDialogLabels();
  }

  function updateDialogLabels() {
    const newTitle = document.getElementById("dlg-new-title");
    if (newTitle) newTitle.textContent = t("modalNewTitle");
    const cmdTitle = document.getElementById("dlg-cmd-title");
    if (cmdTitle) cmdTitle.textContent = t("cmdTitle");
    const cmdInput = document.getElementById("cmd-input");
    if (cmdInput) cmdInput.placeholder = t("searchPlaceholder");
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
  }

  function anyDialogOpen() {
    return Boolean(document.querySelector("dialog[open]"));
  }

  async function hideNativePreview() {
    clearTimeout(previewSyncTimer);
    previewGen += 1;
    lastPreviewKey = "";
    if (!isDesktop || !previewCreated) return;
    try {
      await request("preview_hide", { genId: previewGen });
    } catch (_) {}
  }

  async function destroyNativePreview() {
    clearTimeout(previewSyncTimer);
    previewGen += 1;
    lastPreviewKey = "";
    if (!isDesktop || !previewCreated) return;
    previewCreated = false;
    try {
      await request("preview_destroy", { genId: previewGen });
    } catch (_) {}
  }

  function schedulePreviewSync(force) {
    if (!isDesktop) return;
    if (force) lastPreviewKey = "";
    clearTimeout(previewSyncTimer);
    previewSyncTimer = setTimeout(() => syncNativePreviewNow(Boolean(force)), 24);
  }

  async function syncNativePreviewNow(force) {
    if (!isDesktop) return;
    const project = state.view === "project" ? getProject(state.selectedId) : null;
    const rt = project ? getRuntime(project.id) : null;
    const onPreviewTab = Boolean(project) && state.projectTab === "preview" && rt.status === "running";

    if (!onPreviewTab) {
      await destroyNativePreview();
      return;
    }

    if (anyDialogOpen()) {
      await hideNativePreview();
      return;
    }

    const slot = document.getElementById("preview-slot");
    const targetUrl = effectiveUrl(project);
    if (!slot || !targetUrl) {
      await hideNativePreview();
      return;
    }

    const rect = slot.getBoundingClientRect();
    const x = Math.round(rect.left);
    const y = Math.round(rect.top);
    const width = Math.round(rect.width);
    const height = Math.round(rect.height);
    if (width < 32 || height < 32) {
      await hideNativePreview();
      return;
    }

    const key = `${targetUrl}|${x}|${y}|${width}|${height}|1`;
    if (!force && key === lastPreviewKey) return;
    lastPreviewKey = key;
    previewGen += 1;
    const genId = previewGen;

    try {
      await request("preview_sync", {
        url: targetUrl,
        bounds: { x, y, width, height },
        visible: true,
        genId,
      });
      previewCreated = true;
    } catch (err) {
      lastPreviewKey = "";
      console.error("preview_sync error:", err);
    }
  }

  function attachPreviewObserver() {
    if (previewResizeObserver) {
      previewResizeObserver.disconnect();
      previewResizeObserver = null;
    }
    const slot = document.getElementById("preview-slot");
    if (!slot || typeof ResizeObserver === "undefined") return;
    previewResizeObserver = new ResizeObserver(() => schedulePreviewSync(false));
    previewResizeObserver.observe(slot);
  }

  async function setPreviewFullscreen(enabled) {
    const next = Boolean(enabled);
    if (state.previewFullscreen === next) return;
    state.previewFullscreen = next;
    render();
    if (isDesktop) {
      try {
        await request("set_window_fullscreen", { fullscreen: next });
      } catch (err) {
        console.error("set_window_fullscreen error:", err);
      }
      requestAnimationFrame(() => schedulePreviewSync(true));
      setTimeout(() => schedulePreviewSync(true), 140);
    }
  }

  async function persistSettings(patch) {
    state.settings = { ...state.settings, ...patch };
    applyThemeAndLang();
    if (isDesktop) {
      try {
        await request("save_settings", { settings: state.settings });
      } catch (err) {
        showToast(String(err));
      }
    }
  }

  async function openProjectView(id, tab) {
    state.selectedId = id;
    state.view = "project";
    if (tab) state.projectTab = tab;
    if (state.previewFullscreen && state.projectTab !== "preview") {
      await setPreviewFullscreen(false);
    }
    await persistSettings({ last_project_id: id });
    render();
    if (state.projectTab === "tools") {
      loadToolsData(id);
    }
  }

  async function loadToolsData(id) {
    const project = getProject(id);
    if (!project || !isDesktop) return;
    const url = effectiveUrl(project);
    const port = project.port || parsePortFromUrl(url);

    const tasks = [
      request("get_git_status", { dir: project.directory })
        .then((git) => { state.gitCache[id] = git; })
        .catch(() => {}),
      request("get_lan_qr", { url: url || "http://127.0.0.1:3000/", port: port || null })
        .then((qr) => { state.qrCache[id] = qr; })
        .catch(() => {}),
    ];
    if (port) {
      tasks.push(
        request("inspect_port", { port })
          .then((list) => { state.portCache[id] = list; })
          .catch(() => { state.portCache[id] = []; })
      );
    }
    await Promise.all(tasks);
    if (state.view === "project" && state.selectedId === id && state.projectTab === "tools") {
      render();
    }
  }

  function parsePortFromUrl(raw) {
    try {
      const u = new URL(raw);
      return u.port ? Number(u.port) : (u.protocol === "https:" ? 443 : 80);
    } catch (_) {
      return null;
    }
  }

  /* ==================== RENDERING ==================== */

  function renderSidebar() {
    const railProjects = state.projects
      .map((p) => {
        const rt = getRuntime(p.id);
        const active = state.view === "project" && state.selectedId === p.id;
        const dotClass =
          rt.status === "running"
            ? "status-dot"
            : rt.status === "starting"
              ? "status-dot starting"
              : rt.status === "error"
                ? "status-dot err"
                : "";
        return `
          <button class="rail-proj-btn ${active ? "active" : ""}" data-open-project="${esc(p.id)}" title="${esc(p.name)}">
            <span class="rail-proj-left">
              <span class="rail-mono">${esc(projectInitials(p.name))}</span>
              <span class="rail-proj-title hide-collapsed">${esc(p.name)}</span>
            </span>
            ${dotClass ? `<span class="${dotClass}"></span>` : ""}
          </button>
        `;
      })
      .join("");

    return `
      <aside class="v1-rail">
        <div class="v1-brand-row">
          <button class="brand-mark" data-nav="hub" title="${esc(t("appTitle"))}">
            <span class="brand-glyph">PF</span>
            <span class="hide-collapsed">${esc(t("appTitle"))}</span>
          </button>
          <button class="btn btn-icon-sm btn-ghost" id="btn-toggle-sidebar" title="${esc(state.settings.sidebar_collapsed ? t("expandSidebar") : t("collapseSidebar"))}">
            ${IC.sidebar}
          </button>
        </div>

        <div class="nav-stack">
          <button class="nav-btn" id="btn-open-cmd" title="${esc(t("searchShort"))} (Ctrl+K)">
            ${IC.search}
            <span class="hide-collapsed">${esc(t("searchShort"))}</span>
            <span class="nav-kbd hide-collapsed">Ctrl K</span>
          </button>
          <button class="nav-btn ${state.view === "hub" ? "active" : ""}" data-nav="hub" title="${esc(t("hub"))}">
            ${IC.hub}
            <span class="hide-collapsed">${esc(t("hub"))}</span>
          </button>
        </div>

        <div class="rail-group">
          <div class="rail-group-head hide-collapsed">
            <span>${esc(t("projects"))}</span>
            <button class="btn btn-icon-sm btn-ghost" data-open-new-project title="${esc(t("addProject"))}">${IC.plus}</button>
          </div>
          <div class="rail-projects">${railProjects}</div>
        </div>

        <div class="rail-footer">
          <button class="nav-btn ${state.view === "settings" ? "active" : ""}" data-nav="settings" title="${esc(t("settings"))}">
            ${IC.settings}
            <span class="hide-collapsed">${esc(t("settings"))}</span>
          </button>
        </div>
      </aside>
    `;
  }

  function renderHub() {
    const filtered = state.projects.filter((p) => {
      if (state.filter === "favorites") return Boolean(p.favorite);
      if (state.filter === "running") {
        const st = getRuntime(p.id).status;
        return st === "running" || st === "starting";
      }
      return true;
    });

    const runningCount = state.projects.filter((p) => {
      const st = getRuntime(p.id).status;
      return st === "running" || st === "starting";
    }).length;
    const favCount = state.projects.filter((p) => p.favorite).length;

    const cardsHtml = filtered.length
      ? `<div class="card-grid">${filtered.map(renderHubCard).join("")}</div>`
      : `
        <div class="empty-state">
          <h2>${esc(t("emptyHubTitle"))}</h2>
          <p>${esc(t("emptyHubDesc"))}</p>
          <button class="btn btn-primary" data-open-new-project>${IC.plus} ${esc(t("addProject"))}</button>
        </div>
      `;

    return `
      <main class="stage dot-canvas">
        <div class="scroll-pane">
          <div class="container">
            <div class="page-head">
              <div style="display:flex;align-items:center;gap:14px;flex-wrap:wrap;">
                <h1 class="page-title">${esc(t("hub"))}</h1>
                <div class="tabs">
                  <button class="tab-btn ${state.filter === "all" ? "active" : ""}" data-filter="all">${esc(t("filterAll"))}</button>
                  <button class="tab-btn ${state.filter === "favorites" ? "active" : ""}" data-filter="favorites">${esc(t("filterFavorites"))}</button>
                  <button class="tab-btn ${state.filter === "running" ? "active" : ""}" data-filter="running">${esc(t("filterRunning"))}</button>
                </div>
              </div>
              <div class="head-actions">
                ${favCount > 0 ? `<button class="btn btn-secondary btn-sm" id="btn-start-favorites">${IC.play} ${esc(t("startFavorites"))}</button>` : ""}
                ${runningCount > 0 ? `<button class="btn btn-stop btn-sm" id="btn-stop-all">${IC.stop} ${esc(t("stopAll"))}</button>` : ""}
                <button class="btn btn-primary btn-sm" data-open-new-project>${IC.plus} ${esc(t("addProject"))}</button>
              </div>
            </div>
            ${cardsHtml}
          </div>
        </div>
      </main>
    `;
  }

  function renderHubCard(project) {
    const rt = getRuntime(project.id);
    const isRunning = rt.status === "running";
    const isStarting = rt.status === "starting";
    const isStopping = rt.status === "stopping";
    const isErr = rt.status === "error";
    const url = effectiveUrl(project);
    const port = project.port || parsePortFromUrl(url);

    let statusText = t("stopped");
    let dotClass = "status-dot idle";
    if (isRunning) {
      statusText = port ? `${t("running")} :${port}` : t("running");
      dotClass = "status-dot";
    } else if (isStarting) {
      statusText = t("starting");
      dotClass = "status-dot starting";
    } else if (isStopping) {
      statusText = t("stopping");
      dotClass = "status-dot starting";
    } else if (isErr) {
      statusText = t("error");
      dotClass = "status-dot err";
    }

    const previewBody = rt.thumbnail_data_url
      ? `<img class="hub-card-img" src="${rt.thumbnail_data_url}" alt="${esc(project.name)}" />`
      : `
        <div class="hub-card-placeholder dot-canvas">
          <div class="hub-card-placeholder-url">${esc(url || project.command)}</div>
          <div class="hub-card-placeholder-hint">${esc(t("noSnapshotYet"))}</div>
        </div>
      `;

    const primaryAction = isRunning || isStarting
      ? `<button class="btn btn-stop btn-grow" data-stop-project="${esc(project.id)}" ${isStopping ? "disabled" : ""}>${IC.stop} ${esc(t("stop"))}</button>`
      : `<button class="btn btn-primary btn-grow" data-start-project="${esc(project.id)}">${IC.play} ${esc(t("start"))}</button>`;

    return `
      <article class="hub-card">
        <div class="hub-card-preview" data-open-project="${esc(project.id)}">
          ${previewBody}
          <button
            class="hub-card-fav ${project.favorite ? "active" : ""}"
            data-toggle-fav="${esc(project.id)}"
            title="${esc(project.favorite ? t("favoriteRemove") : t("favoriteAdd"))}"
          >
            ${project.favorite ? IC.starFilled : IC.star}
          </button>
          <span class="hub-card-pill">
            <span class="${dotClass}"></span>
            <span>${esc(statusText)}</span>
          </span>
          ${rt.thumbnail_data_url ? `<span class="hub-card-snap-tag">${esc(t("lastSnapshot"))}</span>` : ""}
        </div>
        <div class="hub-card-body">
          <div class="hub-card-meta" data-open-project="${esc(project.id)}">
            <div class="hub-card-name">${esc(project.name)}</div>
            <div class="hub-card-dir" title="${esc(project.directory)}">${esc(project.directory)}</div>
          </div>
          <div class="hub-card-actions">
            ${primaryAction}
            <button class="btn btn-secondary" data-open-project="${esc(project.id)}">${esc(t("openProject"))}</button>
          </div>
        </div>
      </article>
    `;
  }

  function renderProjectWorkspace() {
    const project = getProject(state.selectedId);
    if (!project) {
      state.view = "hub";
      return renderHub();
    }
    const rt = getRuntime(project.id);
    const isRunning = rt.status === "running";
    const isStarting = rt.status === "starting";
    const isBusy = isRunning || isStarting;
    const url = effectiveUrl(project);
    const port = project.port || parsePortFromUrl(url);

    let tabBody = "";
    if (state.projectTab === "preview") tabBody = renderPreviewTab(project, rt, url);
    else if (state.projectTab === "console") tabBody = renderConsoleTab(project, rt, false);
    else if (state.projectTab === "tools") tabBody = renderToolsTab(project, url);
    else tabBody = renderConfigTab(project);

    const headerHtml = state.previewFullscreen
      ? ""
      : `
        <header class="project-head">
          <div class="project-head-left">
            <h1 class="project-title">${esc(project.name)}</h1>
            ${
              isRunning
                ? `<span class="status-live"><span class="status-dot"></span>${esc(port ? `:${port}` : t("running"))}</span>`
                : isStarting
                  ? `<span class="status-live" style="color:var(--amber)"><span class="status-dot starting"></span>${esc(t("starting"))}</span>`
                  : rt.status === "error"
                    ? `<span class="status-err">${esc(rt.last_error || t("error"))}</span>`
                    : ""
            }
          </div>

          <div class="tabs">
            <button class="tab-btn ${state.projectTab === "preview" ? "active" : ""}" data-proj-tab="preview">
              ${esc(t("tabPreview"))} <span class="beta-pill">${esc(t("betaTag"))}</span>
            </button>
            <button class="tab-btn ${state.projectTab === "console" ? "active" : ""}" data-proj-tab="console">${esc(t("tabConsole"))}</button>
            <button class="tab-btn ${state.projectTab === "tools" ? "active" : ""}" data-proj-tab="tools">${esc(t("tabTools"))}</button>
            <button class="tab-btn ${state.projectTab === "config" ? "active" : ""}" data-proj-tab="config">${esc(t("tabConfig"))}</button>
          </div>

          <div class="project-head-right">
            ${
              isBusy
                ? `
                  <button class="btn btn-stop btn-sm" data-stop-project="${esc(project.id)}">${IC.stop} ${esc(t("stop"))}</button>
                  <button class="btn btn-ghost btn-icon-sm" data-restart-project="${esc(project.id)}" title="${esc(t("restart"))}">${IC.restart}</button>
                `
                : `<button class="btn btn-primary btn-sm" data-start-project="${esc(project.id)}">${IC.play} ${esc(t("start"))}</button>`
            }
            ${url ? `<button class="btn btn-secondary btn-sm" data-open-url="${esc(url)}">${IC.external} ${esc(t("openBrowser"))}</button>` : ""}
          </div>
        </header>
      `;

    return `
      <main class="stage">
        ${headerHtml}
        <div class="project-body">${tabBody}</div>
      </main>
    `;
  }

  function renderPreviewTab(project, rt, url) {
    const isRunning = rt.status === "running";
    const isStarting = rt.status === "starting";
    const routes = project.quick_routes || [];

    const routeBar =
      !state.previewFullscreen && routes.length > 0
        ? `
          <div class="route-bar">
            ${routes
              .map((r) => {
                const full = buildRouteUrl(project.url || url, r.path);
                const active = url === full;
                return `<button class="route-chip ${active ? "active" : ""}" data-route-url="${esc(full)}">${esc(r.label)}</button>`;
              })
              .join("")}
          </div>
        `
        : "";

    const vpClass =
      state.viewport === "tablet"
        ? "vp-tablet"
        : state.viewport === "mobile"
          ? "vp-mobile"
          : "";

    let slotInner = "";
    if (!isRunning && !isStarting) {
      slotInner = `
        <div class="preview-placeholder">
          <h3>${esc(t("previewStoppedTitle"))}</h3>
          <p>${esc(t("previewStoppedDesc"))}</p>
          <button class="btn btn-primary" data-start-project="${esc(project.id)}">${IC.play} ${esc(t("startServer"))}</button>
        </div>
      `;
    } else if (isStarting) {
      slotInner = `
        <div class="preview-placeholder">
          <h3>${esc(t("previewStartingTitle"))}</h3>
          <p>${esc(t("previewStartingDesc"))}</p>
        </div>
      `;
    } else if (!isDesktop) {
      slotInner = `
        <div class="preview-placeholder">
          <h3>${esc(url)}</h3>
          <p>${esc(t("previewBetaNote"))}</p>
        </div>
      `;
    }

    const splitConsoleHtml =
      state.splitConsole && !state.previewFullscreen
        ? `
          <div class="split-handle" id="split-handle"></div>
          <div class="split-console-pane" style="height:${state.splitHeight}px">
            ${renderConsoleTab(project, rt, true)}
          </div>
        `
        : "";

    return `
      <div class="preview-wrap">
        <div class="preview-toolbar">
          <button class="btn btn-icon-sm btn-ghost" id="btn-preview-reload" title="${esc(t("reload"))}" ${!isRunning ? "disabled" : ""}>${IC.restart}</button>
          <input id="preview-url-input" class="url-input" value="${esc(url)}" spellcheck="false" />
          ${
            !state.previewFullscreen
              ? `
                <div class="tabs">
                  <button class="tab-btn ${state.viewport === "desktop" ? "active" : ""}" data-vp="desktop" title="${esc(t("vpDesktop"))}">${IC.desktop}</button>
                  <button class="tab-btn ${state.viewport === "tablet" ? "active" : ""}" data-vp="tablet" title="${esc(t("vpTablet"))}">${IC.tablet}</button>
                  <button class="tab-btn ${state.viewport === "mobile" ? "active" : ""}" data-vp="mobile" title="${esc(t("vpMobile"))}">${IC.mobile}</button>
                </div>
                <button class="btn btn-ghost btn-sm ${state.splitConsole ? "active" : ""}" id="btn-toggle-split-console">
                  ${IC.terminal} ${esc(state.splitConsole ? t("hideConsole") : t("splitConsole"))}
                </button>
                ${
                  isRunning
                    ? `<button class="btn btn-ghost btn-icon-sm" id="btn-refresh-thumb" title="${esc(t("refreshSnapshot"))}">${IC.camera}</button>`
                    : ""
                }
              `
              : ""
          }
          <button
            class="btn ${state.previewFullscreen ? "btn-secondary" : "btn-ghost"} btn-sm"
            id="btn-toggle-fullscreen"
            title="${esc(state.previewFullscreen ? t("exitFullscreen") : t("fullscreen"))}"
          >
            ${state.previewFullscreen ? IC.exitFullscreen : IC.fullscreen}
            <span>${esc(state.previewFullscreen ? t("exitFullscreen") : t("fullscreen"))}</span>
          </button>
          ${
            state.previewFullscreen && url
              ? `<button class="btn btn-ghost btn-sm" data-open-url="${esc(url)}">${IC.external} ${esc(t("openBrowser"))}</button>`
              : ""
          }
        </div>
        ${routeBar}
        <div class="preview-split">
          <div class="preview-stage dot-canvas">
            <div id="preview-slot" class="preview-slot ${state.previewFullscreen ? "" : vpClass}">
              ${slotInner}
            </div>
          </div>
          ${splitConsoleHtml}
        </div>
        ${
          !state.previewFullscreen
            ? `<div class="preview-beta-bar"><span>${esc(t("previewBetaNote"))}</span></div>`
            : ""
        }
      </div>
    `;
  }

  function buildRouteUrl(baseUrl, path) {
    try {
      const u = new URL(baseUrl);
      u.pathname = path.startsWith("/") ? path : `/${path}`;
      u.search = "";
      return u.toString();
    } catch (_) {
      return baseUrl;
    }
  }

  function renderConsoleTab(project, rt, isCompact) {
    const q = state.logFilter.trim().toLowerCase();
    const lines = (rt.logs || []).filter((l) => !q || l.text.toLowerCase().includes(q));
    const rows = lines.length
      ? lines
          .map((l) => {
            const cls =
              l.stream === "stderr" ? "log-stderr" : l.stream === "system" ? "log-system" : "";
            return `<div class="log-row"><span class="log-ts">${esc(l.ts)}</span><span class="${cls}">${esc(l.text)}</span></div>`;
          })
          .join("")
      : `<div class="log-empty">${esc(t("noLogs"))}</div>`;

    return `
      <div class="console-pane">
        <div class="console-bar">
          <div class="console-bar-left">
            <input id="console-filter-input" class="console-search" value="${esc(state.logFilter)}" placeholder="${esc(t("consoleFilter"))}" />
          </div>
          <div class="console-bar-right">
            <button class="console-btn" id="btn-copy-logs">${esc(t("copyLogs"))}</button>
            <button class="console-btn" id="btn-clear-logs">${esc(t("clearLogs"))}</button>
            ${isCompact ? `<button class="console-btn" id="btn-close-split">✕</button>` : ""}
          </div>
        </div>
        <div id="console-output" class="console-output selectable">${rows}</div>
      </div>
    `;
  }

  function renderToolsTab(project, url) {
    const git = state.gitCache[project.id];
    const qr = state.qrCache[project.id];
    const port = project.port || parsePortFromUrl(url);
    const listeners = state.portCache[project.id] || [];
    const actions = project.quick_actions || [];

    const gitBody = !git
      ? `<div style="color:var(--text-muted)">...</div>`
      : !git.is_repo
        ? `<div style="color:var(--text-secondary)">${esc(t("gitNotRepo"))}</div>`
        : `
          <div class="kv-row">
            <span class="kv-label">${esc(t("gitBranch"))}</span>
            <span class="kv-value mono">${esc(git.branch)}</span>
          </div>
          <div class="kv-row">
            <span class="kv-label">${esc(t("gitLastCommit"))}</span>
            <span class="kv-value mono">${esc(git.last_commit || "-")}</span>
          </div>
          ${
            git.changed_files.length
              ? `<div class="file-list selectable">${git.changed_files.map((f) => `<div>${esc(f)}</div>`).join("")}</div>`
              : `<div style="color:var(--green);font-size:12.5px">${esc(t("gitClean"))}</div>`
          }
        `;

    const portBody = !port
      ? `<div style="color:var(--text-secondary)">-</div>`
      : listeners.length === 0
        ? `<div style="color:var(--green);font-size:13px">${esc(t("portFree"))} (:${port})</div>`
        : `
          <div class="kv-row">
            <span class="kv-label">${esc(t("portBusy"))} (:${port})</span>
            <span class="kv-value mono">${listeners.map((l) => `${esc(l.process_name)} (${l.pid})`).join(", ")}</span>
          </div>
          <div>
            <button class="btn btn-stop btn-sm" id="btn-free-port" data-port="${port}">${esc(t("freePortBtn"))}</button>
          </div>
        `;

    const actionsHtml = actions.length
      ? `<div class="action-list">${actions
          .map(
            (a) => `
              <div class="action-row">
                <div class="action-row-text">
                  <span class="action-row-name">${esc(a.label)}</span>
                  <span class="action-row-cmd">${esc(a.command)}</span>
                </div>
                <div style="display:flex;gap:6px">
                  <button class="btn btn-secondary btn-sm" data-run-action="${esc(a.id)}">${IC.play} ${esc(t("runAction"))}</button>
                  <button class="btn btn-danger-ghost btn-sm" data-del-action="${esc(a.id)}">✕</button>
                </div>
              </div>
            `
          )
          .join("")}</div>`
      : `<div style="color:var(--text-secondary);font-size:12.5px">${esc(t("noActions"))}</div>`;

    return `
      <div class="scroll-pane dot-canvas">
        <div class="container">
          <div class="section-grid">
            <section class="panel">
              <div class="panel-head">
                <h2 class="panel-title">${esc(t("networkSection"))}</h2>
              </div>
              <div class="qr-layout">
                <div class="qr-box">${qr ? qr.svg : ""}</div>
                <div class="qr-meta">
                  <div class="field-label">${esc(t("lanUrlLabel"))}</div>
                  <div class="mono selectable" style="font-size:12.5px;word-break:break-all">${esc(qr ? qr.url : url)}</div>
                  <div style="font-size:12px;color:var(--text-muted)">${esc(t("qrHint"))}</div>
                  <div>
                    <button class="btn btn-secondary btn-sm" data-copy-text="${esc(qr ? qr.url : url)}">${esc(t("copyUrl"))}</button>
                  </div>
                </div>
              </div>
            </section>

            <section class="panel">
              <div class="panel-head">
                <h2 class="panel-title">${esc(t("workspaceTools"))}</h2>
              </div>
              <div style="display:flex;flex-wrap:wrap;gap:8px">
                <button class="btn btn-secondary btn-sm" data-open-folder="${esc(project.directory)}">${IC.folder} ${esc(t("openFolder"))}</button>
                <button class="btn btn-secondary btn-sm" data-open-terminal="${esc(project.directory)}">${IC.terminal} ${esc(t("openTerminal"))}</button>
                <button class="btn btn-secondary btn-sm" data-open-editor="${esc(project.directory)}">${IC.code} ${esc(t("openEditor"))}</button>
              </div>
              <div class="panel-head" style="margin-top:6px;padding-top:12px;border-top:1px solid var(--line)">
                <h2 class="panel-title">${esc(t("portSection"))}</h2>
                ${port ? `<button class="btn btn-ghost btn-sm" id="btn-check-port">${esc(t("portCheck"))}</button>` : ""}
              </div>
              ${portBody}
            </section>

            <section class="panel">
              <div class="panel-head">
                <h2 class="panel-title">${esc(t("gitSection"))}</h2>
                <button class="btn btn-ghost btn-sm" id="btn-refresh-git">${esc(t("gitRefresh"))}</button>
              </div>
              ${gitBody}
            </section>

            <section class="panel">
              <div class="panel-head">
                <h2 class="panel-title">${esc(t("actionsSection"))}</h2>
              </div>
              ${actionsHtml}
              <form id="form-add-action" style="display:flex;gap:6px;margin-top:4px">
                <input class="input" name="label" placeholder="${esc(t("actionLabelPlaceholder"))}" required />
                <input class="input mono" name="command" placeholder="${esc(t("actionCmdPlaceholder"))}" required />
                <button class="btn btn-secondary" type="submit">${IC.plus}</button>
              </form>
            </section>
          </div>
        </div>
      </div>
    `;
  }

  function renderConfigTab(project) {
    const envLines = Object.entries(project.env || {})
      .map(([k, v]) => `${k}=${v}`)
      .join("\n");
    const routeLines = (project.quick_routes || [])
      .map((r) => `${r.label}=${r.path}`)
      .join("\n");

    return `
      <div class="scroll-pane dot-canvas">
        <div class="container container-narrow">
          <form id="form-edit-project" class="panel">
            <div class="panel-head">
              <h2 class="panel-title">${esc(t("configSection"))}</h2>
            </div>

            <div class="form-grid">
              <label class="field form-full">
                <span class="field-label">${esc(t("fieldName"))}</span>
                <input class="input" name="name" value="${esc(project.name)}" required />
              </label>

              <label class="field form-full">
                <span class="field-label">${esc(t("fieldDir"))}</span>
                <div class="input-row">
                  <input class="input mono" name="directory" value="${esc(project.directory)}" required />
                  <button type="button" class="btn btn-secondary" id="btn-pick-edit-dir">${esc(t("chooseFolder"))}</button>
                </div>
              </label>

              <label class="field form-full">
                <span class="field-label">${esc(t("fieldCmd"))}</span>
                <input class="input mono" name="command" value="${esc(project.command)}" required />
              </label>

              <label class="field">
                <span class="field-label">${esc(t("fieldUrl"))}</span>
                <input class="input mono" name="url" value="${esc(project.url)}" />
              </label>

              <label class="field">
                <span class="field-label">${esc(t("fieldPort"))}</span>
                <input class="input mono" name="port" type="number" min="1" max="65535" value="${project.port || ""}" />
              </label>

              <label class="field form-full">
                <span class="field-label">${esc(t("fieldRoutes"))}</span>
                <textarea class="input mono" name="routes" rows="3" placeholder="Home=/&#10;Admin=/admin">${esc(routeLines)}</textarea>
              </label>

              <label class="field form-full">
                <span class="field-label">${esc(t("fieldEnv"))}</span>
                <textarea class="input mono" name="env" rows="3" placeholder="NODE_ENV=development">${esc(envLines)}</textarea>
              </label>

              <div class="setting-row form-full">
                <span>${esc(t("fieldFavorite"))}</span>
                <label class="switch">
                  <input type="checkbox" name="favorite" ${project.favorite ? "checked" : ""} />
                  <span class="switch-track"></span>
                </label>
              </div>
            </div>

            <div class="form-footer">
              <button type="button" class="btn btn-danger-ghost" id="btn-delete-project">${esc(t("deleteProject"))}</button>
              <button type="submit" class="btn btn-primary">${esc(t("saveChanges"))}</button>
            </div>
          </form>
        </div>
      </div>
    `;
  }

  function renderSettings() {
    const s = state.settings;
    return `
      <main class="stage dot-canvas">
        <div class="scroll-pane">
          <div class="container container-narrow">
            <div class="page-head">
              <h1 class="page-title">${esc(t("settingsTitle"))}</h1>
            </div>

            <section class="panel">
              <div class="panel-head"><h2 class="panel-title">${esc(t("settingsGeneral"))}</h2></div>

              <div class="setting-row">
                <span>${esc(t("settingsLang"))}</span>
                <div class="tabs">
                  ${I18N.supported
                    .map(
                      (item) =>
                        `<button class="tab-btn ${s.language === item.code ? "active" : ""}" data-set-lang="${esc(item.code)}">${esc(item.label)}</button>`
                    )
                    .join("")}
                </div>
              </div>

              <div class="setting-row">
                <span>${esc(t("settingsTheme"))}</span>
                <div class="tabs">
                  <button class="tab-btn ${s.theme === "system" ? "active" : ""}" data-set-theme="system">${esc(t("themeSystem"))}</button>
                  <button class="tab-btn ${s.theme === "light" ? "active" : ""}" data-set-theme="light">${esc(t("themeLight"))}</button>
                  <button class="tab-btn ${s.theme === "dark" ? "active" : ""}" data-set-theme="dark">${esc(t("themeDark"))}</button>
                </div>
              </div>
            </section>

            <section class="panel">
              <div class="panel-head"><h2 class="panel-title">${esc(t("settingsBrowser"))}</h2></div>

              <div class="setting-row">
                <span>${esc(t("browserModeLabel"))}</span>
                <div class="tabs">
                  <button class="tab-btn ${s.browser_mode === "system" ? "active" : ""}" data-set-browser="system">${esc(t("browserSystem"))}</button>
                  <button class="tab-btn ${s.browser_mode === "chrome" ? "active" : ""}" data-set-browser="chrome">${esc(t("browserChrome"))}</button>
                  <button class="tab-btn ${s.browser_mode === "custom" ? "active" : ""}" data-set-browser="custom">${esc(t("browserCustom"))}</button>
                </div>
              </div>

              ${
                s.browser_mode === "custom"
                  ? `
                    <label class="field">
                      <span class="field-label">${esc(t("customBrowserPath"))}</span>
                      <div class="input-row">
                        <input id="input-custom-browser" class="input mono" value="${esc(s.custom_browser_path)}" placeholder="${esc(t("customBrowserPlaceholder"))}" />
                        <button type="button" class="btn btn-secondary" id="btn-pick-browser">${esc(t("chooseFolder"))}</button>
                      </div>
                    </label>
                  `
                  : ""
              }

              <div class="setting-row">
                <span>${esc(t("autoOpenBrowser"))}</span>
                <label class="switch">
                  <input type="checkbox" id="chk-auto-open" ${s.auto_open_browser ? "checked" : ""} />
                  <span class="switch-track"></span>
                </label>
              </div>
            </section>

            <section class="panel">
              <div class="panel-head"><h2 class="panel-title">${esc(t("settingsStorage"))}</h2></div>
              <div class="setting-row">
                <div style="min-width:0">
                  <div class="field-label">${esc(t("configPathLabel"))}</div>
                  <div class="mono selectable" style="font-size:12px;color:var(--text-secondary);word-break:break-all">${esc(state.configDir)}</div>
                </div>
                ${state.configDir ? `<button class="btn btn-secondary btn-sm" data-open-folder="${esc(state.configDir)}">${esc(t("openConfigDir"))}</button>` : ""}
              </div>
            </section>
          </div>
        </div>
      </main>
    `;
  }

  function render() {
    const app = document.getElementById("app");
    if (!app) return;
    app.classList.toggle("collapsed", Boolean(state.settings.sidebar_collapsed));
    app.classList.toggle("preview-fullscreen", Boolean(state.previewFullscreen));

    let mainHtml = "";
    if (state.view === "hub") mainHtml = renderHub();
    else if (state.view === "settings") mainHtml = renderSettings();
    else mainHtml = renderProjectWorkspace();

    app.innerHTML = renderSidebar() + mainHtml;
    bindViewEvents();
    attachPreviewObserver();
    schedulePreviewSync();

    const out = document.getElementById("console-output");
    if (out) out.scrollTop = out.scrollHeight;
  }

  /* ==================== EVENT BINDINGS ==================== */

  function bindViewEvents() {
    const app = document.getElementById("app");

    app.querySelectorAll("[data-nav]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        if (state.previewFullscreen) await setPreviewFullscreen(false);
        state.view = btn.dataset.nav;
        render();
      });
    });

    app.querySelectorAll("[data-open-project]").forEach((el) => {
      el.addEventListener("click", (e) => {
        if (e.target.closest("[data-toggle-fav],[data-start-project],[data-stop-project]")) return;
        openProjectView(el.dataset.openProject);
      });
    });

    app.querySelectorAll("[data-open-new-project]").forEach((btn) => {
      btn.addEventListener("click", () => openDialog("dlg-new-project"));
    });

    const btnSidebar = document.getElementById("btn-toggle-sidebar");
    if (btnSidebar) {
      btnSidebar.addEventListener("click", async () => {
        await persistSettings({ sidebar_collapsed: !state.settings.sidebar_collapsed });
        render();
      });
    }

    const btnCmd = document.getElementById("btn-open-cmd");
    if (btnCmd) btnCmd.addEventListener("click", openCommandPalette);

    app.querySelectorAll("[data-filter]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.filter = btn.dataset.filter;
        render();
      });
    });

    app.querySelectorAll("[data-toggle-fav]").forEach((btn) => {
      btn.addEventListener("click", async (e) => {
        e.stopPropagation();
        const p = getProject(btn.dataset.toggleFav);
        if (!p) return;
        const updated = { ...p, favorite: !p.favorite };
        await saveProjectToBackend(updated);
      });
    });

    app.querySelectorAll("[data-start-project]").forEach((btn) => {
      btn.addEventListener("click", async (e) => {
        e.stopPropagation();
        try {
          await request("start_project", { id: btn.dataset.startProject });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-stop-project]").forEach((btn) => {
      btn.addEventListener("click", async (e) => {
        e.stopPropagation();
        try {
          await request("stop_project", { id: btn.dataset.stopProject });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-restart-project]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        try {
          await request("restart_project", { id: btn.dataset.restartProject });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    const btnFavStart = document.getElementById("btn-start-favorites");
    if (btnFavStart) {
      btnFavStart.addEventListener("click", async () => {
        for (const p of state.projects.filter((x) => x.favorite)) {
          try {
            await request("start_project", { id: p.id });
          } catch (err) {
            showToast(String(err));
          }
        }
      });
    }

    const btnStopAll = document.getElementById("btn-stop-all");
    if (btnStopAll) {
      btnStopAll.addEventListener("click", async () => {
        await request("stop_all_projects");
      });
    }

    app.querySelectorAll("[data-proj-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.projectTab = btn.dataset.projTab;
        render();
        if (state.projectTab === "tools" && state.selectedId) {
          loadToolsData(state.selectedId);
        }
      });
    });

    app.querySelectorAll("[data-open-url]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        try {
          await request("open_browser", { url: btn.dataset.openUrl });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-open-folder]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        try {
          await request("open_folder", { dir: btn.dataset.openFolder });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-open-terminal]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        try {
          await request("open_terminal", { dir: btn.dataset.openTerminal });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-open-editor]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        try {
          await request("open_editor", { dir: btn.dataset.openEditor });
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-copy-text]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText(btn.dataset.copyText);
          showToast(t("copied"));
        } catch (_) {}
      });
    });

    // Preview toolbar controls
    const btnReload = document.getElementById("btn-preview-reload");
    if (btnReload) {
      btnReload.addEventListener("click", async () => {
        try {
          await request("preview_reload");
        } catch (err) {
          showToast(String(err));
        }
      });
    }

    const urlInput = document.getElementById("preview-url-input");
    if (urlInput) {
      urlInput.addEventListener("keydown", (e) => {
        if (e.key === "Enter" && state.selectedId) {
          state.previewUrlOverride[state.selectedId] = urlInput.value.trim();
          schedulePreviewSync();
        }
      });
    }

    app.querySelectorAll("[data-route-url]").forEach((btn) => {
      btn.addEventListener("click", () => {
        if (!state.selectedId) return;
        state.previewUrlOverride[state.selectedId] = btn.dataset.routeUrl;
        render();
      });
    });

    app.querySelectorAll("[data-vp]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.viewport = btn.dataset.vp;
        render();
      });
    });

    const btnSplit = document.getElementById("btn-toggle-split-console");
    if (btnSplit) {
      btnSplit.addEventListener("click", () => {
        state.splitConsole = !state.splitConsole;
        render();
      });
    }

    const btnCloseSplit = document.getElementById("btn-close-split");
    if (btnCloseSplit) {
      btnCloseSplit.addEventListener("click", () => {
        state.splitConsole = false;
        render();
      });
    }

    const btnFs = document.getElementById("btn-toggle-fullscreen");
    if (btnFs) {
      btnFs.addEventListener("click", () => setPreviewFullscreen(!state.previewFullscreen));
    }

    const btnThumb = document.getElementById("btn-refresh-thumb");
    if (btnThumb) {
      btnThumb.addEventListener("click", async () => {
        const p = getProject(state.selectedId);
        if (!p) return;
        const u = effectiveUrl(p);
        try {
          await request("refresh_thumbnail", { id: p.id, url: u });
          showToast(t("saved"));
        } catch (_) {}
      });
    }

    // Split console resizer (1:1 pointer tracking)
    const splitHandle = document.getElementById("split-handle");
    if (splitHandle) {
      splitHandle.addEventListener("pointerdown", (ev) => {
        ev.preventDefault();
        const startY = ev.clientY;
        const startH = state.splitHeight;
        const pane = splitHandle.nextElementSibling;
        const onMove = (m) => {
          const next = Math.max(110, Math.min(window.innerHeight * 0.55, startH + (startY - m.clientY)));
          state.splitHeight = Math.round(next);
          if (pane) pane.style.height = `${state.splitHeight}px`;
          schedulePreviewSync();
        };
        const onUp = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          schedulePreviewSync();
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
      });
    }

    // Console controls
    const logSearch = document.getElementById("console-filter-input");
    if (logSearch) {
      logSearch.addEventListener("input", () => {
        state.logFilter = logSearch.value;
        const p = getProject(state.selectedId);
        if (!p) return;
        const out = document.getElementById("console-output");
        if (!out) return;
        const q = state.logFilter.trim().toLowerCase();
        const lines = (getRuntime(p.id).logs || []).filter((l) => !q || l.text.toLowerCase().includes(q));
        out.innerHTML = lines.length
          ? lines
              .map((l) => {
                const cls = l.stream === "stderr" ? "log-stderr" : l.stream === "system" ? "log-system" : "";
                return `<div class="log-row"><span class="log-ts">${esc(l.ts)}</span><span class="${cls}">${esc(l.text)}</span></div>`;
              })
              .join("")
          : `<div class="log-empty">${esc(t("noLogs"))}</div>`;
      });
    }

    const btnClear = document.getElementById("btn-clear-logs");
    if (btnClear) {
      btnClear.addEventListener("click", async () => {
        if (!state.selectedId) return;
        getRuntime(state.selectedId).logs = [];
        await request("clear_project_logs", { id: state.selectedId });
        render();
      });
    }

    const btnCopyLogs = document.getElementById("btn-copy-logs");
    if (btnCopyLogs) {
      btnCopyLogs.addEventListener("click", async () => {
        if (!state.selectedId) return;
        const text = (getRuntime(state.selectedId).logs || []).map((l) => `[${l.ts}] ${l.text}`).join("\n");
        try {
          await navigator.clipboard.writeText(text);
          showToast(t("copied"));
        } catch (_) {}
      });
    }

    // Tools tab controls
    const btnCheckPort = document.getElementById("btn-check-port");
    if (btnCheckPort) btnCheckPort.addEventListener("click", () => loadToolsData(state.selectedId));

    const btnRefreshGit = document.getElementById("btn-refresh-git");
    if (btnRefreshGit) btnRefreshGit.addEventListener("click", () => loadToolsData(state.selectedId));

    const btnFreePort = document.getElementById("btn-free-port");
    if (btnFreePort) {
      btnFreePort.addEventListener("click", async () => {
        const port = Number(btnFreePort.dataset.port);
        try {
          await request("free_port", { port });
          showToast(t("portFreedMsg"));
          await loadToolsData(state.selectedId);
        } catch (err) {
          showToast(String(err));
        }
      });
    }

    app.querySelectorAll("[data-run-action]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const p = getProject(state.selectedId);
        if (!p) return;
        const action = (p.quick_actions || []).find((a) => a.id === btn.dataset.runAction);
        if (!action) return;
        try {
          await request("run_quick_action", {
            projectId: p.id,
            label: action.label,
            command: action.command,
          });
          state.projectTab = "console";
          render();
        } catch (err) {
          showToast(String(err));
        }
      });
    });

    app.querySelectorAll("[data-del-action]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const p = getProject(state.selectedId);
        if (!p) return;
        const updated = {
          ...p,
          quick_actions: (p.quick_actions || []).filter((a) => a.id !== btn.dataset.delAction),
        };
        await saveProjectToBackend(updated);
      });
    });

    const formAddAction = document.getElementById("form-add-action");
    if (formAddAction) {
      formAddAction.addEventListener("submit", async (e) => {
        e.preventDefault();
        const p = getProject(state.selectedId);
        if (!p) return;
        const fd = new FormData(formAddAction);
        const label = String(fd.get("label") || "").trim();
        const command = String(fd.get("command") || "").trim();
        if (!label || !command) return;
        const updated = {
          ...p,
          quick_actions: [...(p.quick_actions || []), { id: String(Date.now()), label, command }],
        };
        await saveProjectToBackend(updated);
      });
    }

    // Config tab form
    const formEdit = document.getElementById("form-edit-project");
    if (formEdit) {
      const btnPick = document.getElementById("btn-pick-edit-dir");
      if (btnPick) {
        btnPick.addEventListener("click", async () => {
          const dirInput = formEdit.querySelector('[name="directory"]');
          const picked = await pickDirectory(dirInput ? dirInput.value : undefined);
          if (picked && dirInput) dirInput.value = picked;
        });
      }

      formEdit.addEventListener("submit", async (e) => {
        e.preventDefault();
        const p = getProject(state.selectedId);
        if (!p) return;
        const fd = new FormData(formEdit);
        const portRaw = String(fd.get("port") || "").trim();
        const updated = {
          ...p,
          name: String(fd.get("name") || "").trim(),
          directory: String(fd.get("directory") || "").trim(),
          command: String(fd.get("command") || "").trim(),
          url: String(fd.get("url") || "").trim(),
          port: portRaw ? Number(portRaw) : null,
          favorite: formEdit.querySelector('[name="favorite"]').checked,
          env: parseKeyValueLines(String(fd.get("env") || "")),
          quick_routes: parseRouteLines(String(fd.get("routes") || "")),
        };
        delete state.previewUrlOverride[p.id];
        await saveProjectToBackend(updated);
        showToast(t("saved"));
      });

      const btnDelete = document.getElementById("btn-delete-project");
      if (btnDelete) {
        btnDelete.addEventListener("click", async () => {
          const p = getProject(state.selectedId);
          if (!p) return;
          if (!window.confirm(t("confirmDelete"))) return;
          try {
            state.projects = await request("delete_project", { id: p.id });
            state.selectedId = null;
            state.view = "hub";
            render();
          } catch (err) {
            showToast(String(err));
          }
        });
      }
    }

    // Settings controls
    app.querySelectorAll("[data-set-lang]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        await persistSettings({ language: btn.dataset.setLang });
        render();
      });
    });

    app.querySelectorAll("[data-set-theme]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        await persistSettings({ theme: btn.dataset.setTheme });
        render();
      });
    });

    app.querySelectorAll("[data-set-browser]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        await persistSettings({ browser_mode: btn.dataset.setBrowser });
        render();
      });
    });

    const inputCustomBrowser = document.getElementById("input-custom-browser");
    if (inputCustomBrowser) {
      inputCustomBrowser.addEventListener("change", async () => {
        await persistSettings({ custom_browser_path: inputCustomBrowser.value.trim() });
        showToast(t("saved"));
      });
    }

    const btnPickBrowser = document.getElementById("btn-pick-browser");
    if (btnPickBrowser) {
      btnPickBrowser.addEventListener("click", async () => {
        const picked = await pickExecutable(state.settings.custom_browser_path || undefined);
        if (picked) {
          await persistSettings({ custom_browser_path: picked });
          render();
        }
      });
    }

    const chkAutoOpen = document.getElementById("chk-auto-open");
    if (chkAutoOpen) {
      chkAutoOpen.addEventListener("change", async () => {
        await persistSettings({ auto_open_browser: chkAutoOpen.checked });
      });
    }
  }

  function parseKeyValueLines(raw) {
    const out = {};
    for (const line of raw.split(/\r?\n/)) {
      const idx = line.indexOf("=");
      if (idx > 0) {
        const k = line.slice(0, idx).trim();
        const v = line.slice(idx + 1).trim();
        if (k) out[k] = v;
      }
    }
    return out;
  }

  function parseRouteLines(raw) {
    const out = [];
    for (const line of raw.split(/\r?\n/)) {
      const idx = line.indexOf("=");
      if (idx > 0) {
        const label = line.slice(0, idx).trim();
        const path = line.slice(idx + 1).trim();
        if (label && path) out.push({ label, path });
      }
    }
    return out;
  }

  async function saveProjectToBackend(project) {
    try {
      state.projects = await request("save_project", { project });
      render();
    } catch (err) {
      showToast(String(err));
    }
  }

  /* ==================== DIALOGS & COMMAND PALETTE ==================== */

  async function openDialog(id) {
    const dlg = document.getElementById(id);
    if (!dlg) return;
    await hideNativePreview();
    updateDialogLabels();
    if (!dlg.open) dlg.showModal();
  }

  function closeDialog(id) {
    const dlg = document.getElementById(id);
    if (dlg && dlg.open) dlg.close();
    schedulePreviewSync(true);
  }

  async function openCommandPalette() {
    await openDialog("dlg-cmd");
    const input = document.getElementById("cmd-input");
    if (input) {
      input.value = "";
      renderCommandResults("");
      input.focus();
    }
  }

  function renderCommandResults(query) {
    const list = document.getElementById("cmd-results");
    if (!list) return;
    const q = query.trim().toLowerCase();
    const items = [
      ...state.projects.map((p) => ({
        label: p.name,
        sub: p.command,
        run: () => openProjectView(p.id),
      })),
      { label: t("hub"), sub: "View", run: () => { state.view = "hub"; render(); } },
      { label: t("settings"), sub: "View", run: () => { state.view = "settings"; render(); } },
      { label: t("addProject"), sub: "Action", run: () => openDialog("dlg-new-project") },
    ].filter((x) => !q || x.label.toLowerCase().includes(q) || x.sub.toLowerCase().includes(q));

    if (!items.length) {
      list.innerHTML = `<div style="padding:12px;color:var(--text-muted);text-align:center">${esc(t("cmdEmpty"))}</div>`;
      return;
    }

    list.innerHTML = items
      .map(
        (it, idx) => `
          <button class="cmd-item" data-cmd-idx="${idx}">
            <span>${esc(it.label)}</span>
            <span class="cmd-item-sub">${esc(it.sub)}</span>
          </button>
        `
      )
      .join("");

    list.querySelectorAll("[data-cmd-idx]").forEach((btn) => {
      btn.addEventListener("click", () => {
        closeDialog("dlg-cmd");
        items[Number(btn.dataset.cmdIdx)].run();
      });
    });
  }

  function bindGlobalHandlers() {
    // Delegated handler ensures close buttons inside dialogs always work reliably.
    document.addEventListener("click", (e) => {
      const closeBtn = e.target.closest("[data-close-dialog]");
      if (closeBtn) {
        e.preventDefault();
        closeDialog(closeBtn.dataset.closeDialog);
      }
    });

    document.querySelectorAll("dialog.modal").forEach((dlg) => {
      dlg.addEventListener("close", () => schedulePreviewSync(true));
      dlg.addEventListener("cancel", () => {
        setTimeout(() => schedulePreviewSync(true), 0);
      });
      // Exact hit-test for clicks outside the dialog surface (backdrop clicks).
      dlg.addEventListener("mousedown", (e) => {
        if (!dlg.open) return;
        const r = dlg.getBoundingClientRect();
        const outside =
          e.clientX < r.left ||
          e.clientX > r.right ||
          e.clientY < r.top ||
          e.clientY > r.bottom;
        if (outside) {
          e.preventDefault();
          dlg.close();
        }
      });
    });

    const btnPickNewDir = document.getElementById("btn-pick-new-dir");
    if (btnPickNewDir) {
      btnPickNewDir.addEventListener("click", async () => {
        const input = document.querySelector('#form-new-project [name="directory"]');
        const picked = await pickDirectory(input ? input.value : undefined);
        if (picked && input) input.value = picked;
      });
    }

    const formNew = document.getElementById("form-new-project");
    if (formNew) {
      formNew.addEventListener("submit", async (e) => {
        e.preventDefault();
        const fd = new FormData(formNew);
        const portRaw = String(fd.get("port") || "").trim();
        const port = portRaw ? Number(portRaw) : null;
        let url = String(fd.get("url") || "").trim();
        if (!url && port) url = `http://127.0.0.1:${port}/`;
        const project = {
          id: "",
          name: String(fd.get("name") || "").trim(),
          directory: String(fd.get("directory") || "").trim(),
          command: String(fd.get("command") || "").trim(),
          url,
          port,
          favorite: false,
          env: {},
          quick_routes: [],
          quick_actions: [],
        };
        try {
          state.projects = await request("save_project", { project });
          formNew.reset();
          closeDialog("dlg-new-project");
          const created = state.projects[state.projects.length - 1];
          if (created) openProjectView(created.id, "preview");
          else render();
        } catch (err) {
          showToast(String(err));
        }
      });
    }

    const cmdInput = document.getElementById("cmd-input");
    if (cmdInput) {
      cmdInput.addEventListener("input", () => renderCommandResults(cmdInput.value));
    }

    window.addEventListener("keydown", async (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        openCommandPalette();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") {
        if (state.previewFullscreen || anyDialogOpen()) return;
        e.preventDefault();
        await persistSettings({ sidebar_collapsed: !state.settings.sidebar_collapsed });
        render();
      } else if (e.key === "F11" && state.view === "project" && state.projectTab === "preview") {
        e.preventDefault();
        await setPreviewFullscreen(!state.previewFullscreen);
      } else if (e.key === "Escape") {
        const openDlg = document.querySelector("dialog[open]");
        if (openDlg) {
          e.preventDefault();
          openDlg.close();
        } else if (state.previewFullscreen) {
          e.preventDefault();
          await setPreviewFullscreen(false);
        }
      }
    });

    window.addEventListener("resize", () => schedulePreviewSync(false));
  }

  /* ==================== TAURI EVENT SUBSCRIPTIONS & BOOTSTRAP ==================== */

  async function init() {
    bindGlobalHandlers();

    if (isDesktop) {
      const payload = await request("bootstrap");
      state.projects = payload.projects || [];
      state.settings = { ...state.settings, ...(payload.settings || {}) };
      state.configDir = payload.config_dir || "";
      state.platform = payload.platform || "windows";
      for (const snap of payload.runtime || []) {
        state.runtime[snap.id] = snap;
      }

      await subscribe("project-status", (ev) => {
        const rt = getRuntime(ev.id);
        const changed =
          rt.status !== ev.status ||
          rt.detected_url !== ev.detected_url ||
          rt.last_error !== ev.last_error;
        rt.status = ev.status;
        rt.pid = ev.pid;
        rt.detected_url = ev.detected_url;
        rt.started_at_ms = ev.started_at_ms;
        rt.last_error = ev.last_error;
        if (changed) render();
      });

      await subscribe("project-logs-batch", (ev) => {
        const rt = getRuntime(ev.id);
        const batch = ev.lines || [];
        if (!batch.length) return;
        for (const line of batch) {
          rt.logs.push(line);
        }
        if (rt.logs.length > 2000) {
          rt.logs.splice(0, rt.logs.length - 2000);
        }
        if (state.view === "project" && state.selectedId === ev.id) {
          const out = document.getElementById("console-output");
          if (out) {
            const q = state.logFilter.trim().toLowerCase();
            const frag = document.createDocumentFragment();
            let added = 0;
            for (const line of batch) {
              if (q && !line.text.toLowerCase().includes(q)) continue;
              const row = document.createElement("div");
              row.className = "log-row";
              const cls =
                line.stream === "stderr"
                  ? "log-stderr"
                  : line.stream === "system"
                    ? "log-system"
                    : "";
              row.innerHTML = `<span class="log-ts">${esc(line.ts)}</span><span class="${cls}">${esc(line.text)}</span>`;
              frag.appendChild(row);
              added += 1;
            }
            if (added > 0) {
              const empty = out.querySelector(".log-empty");
              if (empty) empty.remove();
              out.appendChild(frag);
              while (out.childElementCount > 2000) {
                out.removeChild(out.firstElementChild);
              }
              out.scrollTop = out.scrollHeight;
            }
          }
        }
      });

      await subscribe("project-thumbnail", (ev) => {
        const rt = getRuntime(ev.id);
        rt.thumbnail_data_url = ev.thumbnail_data_url;
        rt.thumbnail_updated_at = ev.thumbnail_updated_at;
        if (state.view === "hub") render();
      });
    }

    applyThemeAndLang();
    render();
  }

  init();
})();
