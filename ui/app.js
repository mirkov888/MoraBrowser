const statusText = document.querySelector("#status-text");
const address = document.querySelector("#address");
const heroAddress = document.querySelector("#hero-address");
const invoke = window.__TAURI__?.core?.invoke;
const listen = window.__TAURI__?.event?.listen;

function showStatus(message) {
  statusText.textContent = message;
}

function setAddress(value) {
  address.value = value;
  heroAddress.value = value;
}

async function runCommand(command, args) {
  if (!invoke) {
    showStatus("Open Mora Browser as a desktop app to use web navigation.");
    return null;
  }
  try {
    return await invoke(command, args);
  } catch (error) {
    showStatus(String(error));
    return null;
  }
}

async function submitAddress(value) {
  if (!value.trim()) {
    showStatus("Enter a website or search phrase to continue.");
    return;
  }
  const target = await runCommand("navigate", { input: value });
  if (target) {
    setAddress(target);
    showStatus("Connecting to website…");
  }
}

document.querySelector("#address-form").addEventListener("submit", (event) => {
  event.preventDefault();
  submitAddress(address.value);
});

document.querySelector("#hero-search").addEventListener("submit", (event) => {
  event.preventDefault();
  submitAddress(heroAddress.value);
});

document.querySelectorAll("[data-action]").forEach((button) => {
  button.addEventListener("click", async () => {
    const action = button.dataset.action;
    if (action === "home") {
      await runCommand("show_home");
      showStatus("Start page");
      return;
    }
    const commands = { back: "go_back", forward: "go_forward", reload: "reload_page" };
    if (commands[action]) {
      await runCommand(commands[action]);
      showStatus(action === "reload" ? "Reloading page…" : "Navigation requested");
    }
  });
});

document.querySelector(".new-tab").addEventListener("click", async () => {
  await runCommand("show_home");
  setAddress("");
  showStatus("Start page · multi-tab support is planned");
});

document.querySelector(".menu-button").addEventListener("click", () => {
  showStatus("Browser settings are not implemented yet.");
});

if (listen) {
  listen("browser-page-load", ({ payload }) => {
    setAddress(payload.url);
    showStatus(payload.phase === "finished" ? "Page loaded" : "Loading page…");
  });
  listen("browser-title", ({ payload }) => {
    document.title = payload ? `${payload} — Mora Browser` : "Mora Browser";
  });
}

async function loadAppInfo() {
  if (!invoke) {
    document.querySelector("#app-version").textContent = "MORA BROWSER · UI PREVIEW";
    return;
  }
  try {
    const info = await invoke("app_info");
    document.querySelector("#app-version").textContent =
      `MORA BROWSER · v${info.version} · ${info.platform.toUpperCase()}`;
    showStatus("Rust core · WebKitGTK renderer ready");
  } catch {
    document.querySelector("#app-version").textContent = "MORA BROWSER · CORE UNAVAILABLE";
    showStatus("Could not connect to the Rust application core.");
  }
}

loadAppInfo();
