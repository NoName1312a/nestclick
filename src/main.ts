import { mount, tick } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./app.css";
import App from "./App.svelte";
import { app } from "./lib/app.svelte";
import { update } from "./lib/update.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("#app fehlt in index.html");

// The browser menu (reload, print) makes no sense here; text fields keep theirs.
document.addEventListener("contextmenu", (event) => {
  if (!(event.target as HTMLElement).closest("input, textarea")) event.preventDefault();
});

// The window starts hidden and appears once it is painted, so it never flashes white.
await app.attempt(() => Promise.all([app.init(), update.init()]));
mount(App, { target });
await tick();
requestAnimationFrame(() => void getCurrentWindow().show());
