// Plugin Zandor untuk opencode v2 (Fase 1 migrasi): guard env (ADR-022) + penanda termuat.
// v2 memuat plugin dari folder berisi `server.js`; modul `@opencode/plugin` disediakan engine (external saat bundel).
// Fitur v1 lain (memori, jobs, kontrol, orchestrator, trace) di-porting bertahap pada fase berikutnya.
import { writeFileSync } from "node:fs";
import { Plugin } from "@opencode/plugin";
import { isSensitiveEnv } from "../env-guard";

export default Plugin.define({
  id: "zandor",
  setup: async (ctx: any) => {
    // Proses anak engine (tool shell) tidak boleh mewarisi secret Zandor atau token server engine.
    await ctx.shell.hook("create.before", (inv: { env: Record<string, string | undefined> }) => {
      for (const k of Object.keys(inv.env)) if (isSensitiveEnv(k)) delete inv.env[k];
    });
    const marker = ctx.options?.markerFile;
    if (typeof marker === "string" && marker) {
      writeFileSync(marker, JSON.stringify({ guard: "shell.create.before", pid: process.pid, at: Date.now() }));
    }
  },
});
