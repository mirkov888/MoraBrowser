const statusText = document.querySelector("#status-text");
const address = document.querySelector("#address");
const heroAddress = document.querySelector("#hero-address");

function showStatus(message) {
  statusText.textContent = message;
}

function submitAddress(value) {
  if (!value.trim()) {
    showStatus("Enter a website or search phrase to continue.");
    return;
  }
  showStatus("Web rendering is not connected yet. Your input was not sent anywhere.");
}

document.querySelector("#address-form").addEventListener("submit", (event) => {
  event.preventDefault();
  submitAddress(address.value);
});

document.querySelector("#hero-search").addEventListener("submit", (event) => {
  event.preventDefault();
  address.value = heroAddress.value;
  submitAddress(heroAddress.value);
});

document.querySelectorAll("[data-action]").forEach((button) => {
  button.addEventListener("click", () => showStatus("Navigation activates after web renderer integration."));
});

document.querySelector(".new-tab").addEventListener("click", () => {
  showStatus("Multi-tab support is planned for the next browser phase.");
});

document.querySelector(".menu-button").addEventListener("click", () => {
  showStatus("Browser settings and menus are not implemented yet.");
});

async function loadAppInfo() {
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke) {
    document.querySelector("#app-version").textContent = "MORA BROWSER · UI PREVIEW";
    return;
  }
  try {
    const info = await invoke("app_info");
    document.querySelector("#app-version").textContent =
      `MORA BROWSER · v${info.version} · ${info.platform.toUpperCase()}`;
    showStatus("Rust application core connected");
  } catch {
    document.querySelector("#app-version").textContent = "MORA BROWSER · CORE UNAVAILABLE";
    showStatus("Could not connect to the Rust application core.");
  }
}

loadAppInfo();
