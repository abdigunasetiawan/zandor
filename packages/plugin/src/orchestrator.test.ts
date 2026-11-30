import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, test } from "vitest";
import { createOrchestratorTools, ORCHESTRATOR_ACTIONS, orchestratorContextBlock } from "./orchestrator";

describe("orkestrator plugin (ADR-086)", () => {
  test("6 alat orkestrator mengirim aksi ke saluran kontrol dan memuat batas mode Orkestrator", async () => {
    expect([...ORCHESTRATOR_ACTIONS]).toEqual([
      "agent_roster",
      "agent_delegate",
      "agent_status",
      "agent_send",
      "agent_cancel",
      "agent_merge",
    ]);
    const dir = mkdtempSync(join(tmpdir(), "zorch-ctl-"));
    const seen: { action: string; args: Record<string, unknown>; sessionID: string }[] = [];
    const app = setInterval(() => {
      const reqDir = join(dir, "requests");
      if (!existsSync(reqDir)) return;
      for (const f of readdirSync(reqDir).filter((n) => n.endsWith(".json"))) {
        const req = JSON.parse(readFileSync(join(reqDir, f), "utf8"));
        rmSync(join(reqDir, f), { force: true });
        seen.push({ action: req.action, args: req.args, sessionID: req.sessionID });
        mkdirSync(join(dir, "responses"), { recursive: true });
        writeFileSync(join(dir, "responses", f), JSON.stringify({ ok: true, result: { action: req.action } }));
      }
    }, 20);
    try {
      const tools = createOrchestratorTools(dir);
      for (const name of ORCHESTRATOR_ACTIONS) {
        expect(tools[name].description).toMatch(/mode Orkestrator/i);
      }
      const ctx = { sessionID: "ses_main", directory: "C:\\Proj", worktree: "C:\\Proj", abort: new AbortController().signal } as never;
      await tools.agent_roster.execute({}, ctx);
      await tools.agent_delegate.execute(
        { title: "Buat parser", brief: "Implementasikan parser JSON.", role: "coder", isolation: "worktree" },
        ctx,
      );
      await tools.agent_status.execute({ taskId: "dt-1" }, ctx);
      await tools.agent_send.execute({ taskId: "dt-1", message: "Tambahkan tes." }, ctx);
      await tools.agent_cancel.execute({ taskId: "dt-1" }, ctx);
      await tools.agent_merge.execute({ taskId: "dt-1" }, ctx);
      expect(seen.map((s) => s.action)).toEqual([...ORCHESTRATOR_ACTIONS]);
      expect(seen[1]?.args).toMatchObject({ title: "Buat parser", role: "coder", isolation: "worktree" });
      expect(seen[0]?.sessionID).toBe("ses_main");
    } finally {
      clearInterval(app);
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("orchestratorContextBlock membedakan sesi utama, sesi anak, dan sesi biasa", () => {
    const dir = mkdtempSync(join(tmpdir(), "zorch-ctx-"));
    try {
      mkdirSync(join(dir, "projects"), { recursive: true });
      writeFileSync(
        join(dir, "projects", "p1.json"),
        JSON.stringify({
          mode: "orchestrator",
          maxParallel: 4,
          allowAnyModel: true,
          path: "C:\\Work\\Demo",
          roster: [
            {
              id: "coder",
              name: "Coder",
              description: "Menulis kode",
              providerId: "",
              modelId: "",
              isolation: "shared",
              enabled: true,
            },
          ],
        }),
      );
      writeFileSync(
        join(dir, "tasks.json"),
        JSON.stringify({
          version: 1,
          tasks: [
            {
              id: "dt-1",
              parentSessionId: "ses_main",
              childSessionId: "ses_child",
              roleId: "coder",
              roleName: "Coder",
              title: "Implementasi modul",
              status: "running",
            },
          ],
          plainSessions: ["ses_plain"],
        }),
      );

      const main = orchestratorContextBlock(dir, "c:/work/demo/", "ses_main");
      expect(main).toContain("<zandor-orchestrator>");
      expect(main).toContain("dt-1");
      expect(main).toContain("JANGAN memanggil `agent_status`");

      const child = orchestratorContextBlock(dir, "C:\\Work\\Demo", "ses_child");
      expect(child).toContain("<zandor-orchestrator-child>");
      expect(child).toContain("jangan mendelegasikan");

      expect(orchestratorContextBlock(dir, "C:\\Work\\Demo", "ses_plain")).toBeNull();
      expect(orchestratorContextBlock(dir, "C:\\Work\\Lain", "ses_main")).toBeNull();
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
