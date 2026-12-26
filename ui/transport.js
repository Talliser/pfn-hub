/* Thin IPC transport adapter decoupling UI logic from Tauri v2 runtime. */
(function () {
  const hasTauri = Boolean(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);

  async function request(command, args) {
    if (!hasTauri) {
      throw new Error("Tauri IPC runtime is not available in plain browser mode");
    }
    return window.__TAURI__.core.invoke(command, args || {});
  }

  async function subscribe(eventName, handler) {
    if (!hasTauri || !window.__TAURI__.event || !window.__TAURI__.event.listen) {
      return () => {};
    }
    return window.__TAURI__.event.listen(eventName, (evt) => handler(evt.payload));
  }

  async function pickDirectory(defaultPath) {
    if (!hasTauri || !window.__TAURI__.dialog || !window.__TAURI__.dialog.open) {
      return null;
    }
    const picked = await window.__TAURI__.dialog.open({
      directory: true,
      multiple: false,
      defaultPath: defaultPath || undefined,
    });
    return typeof picked === "string" ? picked : null;
  }

  async function pickExecutable(defaultPath) {
    if (!hasTauri || !window.__TAURI__.dialog || !window.__TAURI__.dialog.open) {
      return null;
    }
    const picked = await window.__TAURI__.dialog.open({
      directory: false,
      multiple: false,
      defaultPath: defaultPath || undefined,
    });
    return typeof picked === "string" ? picked : null;
  }

  window.PFN_TRANSPORT = {
    isDesktop: hasTauri,
    request,
    subscribe,
    pickDirectory,
    pickExecutable,
  };
})();
