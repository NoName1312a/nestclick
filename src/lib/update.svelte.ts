import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { app } from "./app.svelte";

/** Lives outside the settings page, so a download goes on while another page is open. */
class Update {
  own = $state("");
  step = $state<"idle" | "searching" | "newest" | "found" | "loading">("idle");
  found = $state("");
  percent = $state(0);

  async init() {
    [this.own] = await Promise.all([
      getVersion(),
      listen<number>("update", (e) => (this.percent = e.payload)),
    ]);
  }

  async search() {
    this.step = "searching";
    const found = await app.attempt(api.findUpdate);
    this.found = found ?? "";
    this.step = found ? "found" : found === null ? "newest" : "idle";
  }

  /** Only comes back if it fails: afterwards the new version starts. */
  async install() {
    this.percent = 0;
    this.step = "loading";
    await app.flush();
    await app.attempt(() => api.installUpdate(this.found));
    this.step = "found";
  }

  stay = () => {
    this.step = "idle";
  };
}

export const update = new Update();
