// Alat & blok konteks Mode Orkestrator (ADR-086) untuk plugin OpenCode Zandor.
// Semua aksi dijalankan melalui saluran kontrol `<app_data>/control` (sama dengan MCP ACP);
// konteks peran sesi dibaca langsung dari berkas JSON di `<app_data>/orchestrator/`.
import { existsSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { tool } from "@opencode-ai/plugin";
import { type ControlResponse, ORCHESTRATOR_ACTIONS, requestControl } from "./control";

export { ORCHESTRATOR_ACTIONS };

type AgentRole = {
  id: string;
  name: string;
  description?: string;
  providerId?: string;
  modelId?: string;
  isolation?: string;
  enabled?: boolean;
};

type OrchestratorConfig = {
  mode?: string;
  maxParallel?: number;
  allowAnyModel?: boolean;
  roster?: AgentRole[];
  path?: string;
};

type DelegatedTask = {
  id: string;
  parentSessionId: string;
  childSessionId: string;
  projectId?: string;
  roleId?: string;
  roleName?: string;
  title?: string;
  status?: string;
};

type TasksFile = {
  tasks?: DelegatedTask[];
  plainSessions?: string[];
};

const normPath = (p: string) => p.replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();

const isActiveStatus = (s?: string) => s === "pending" || s === "running" || s === "waiting";

const format = (r: ControlResponse) => {
  if (!r.ok) return `Gagal: ${r.error ?? "tidak diketahui"}`;
  if (r.result === undefined || r.result === null) return "Selesai.";
  return typeof r.result === "string" ? r.result : JSON.stringify(r.result, null, 2);
};

function readTasksFile(file: string): { tasks: DelegatedTask[]; plainSessions: Set<string> } {
  if (!existsSync(file)) return { tasks: [], plainSessions: new Set() };
  try {
    const raw = JSON.parse(readFileSync(file, "utf8")) as TasksFile | DelegatedTask[];
    if (Array.isArray(raw)) return { tasks: raw, plainSessions: new Set() };
    return {
      tasks: Array.isArray(raw.tasks) ? raw.tasks : [],
      plainSessions: new Set(Array.isArray(raw.plainSessions) ? raw.plainSessions : []),
    };
  } catch {
    return { tasks: [], plainSessions: new Set() };
  }
}

/**
 * Baca `<orchestratorDir>/tasks.json` dan `<orchestratorDir>/projects/*.json` untuk menyusun
 * blok konteks orkestrator (`<zandor-orchestrator>` untuk sesi utama atau
 * `<zandor-orchestrator-child>` untuk sesi anak). Mengembalikan `null` untuk project biasa / sesi biasa.
 */
export function orchestratorContextBlock(
  orchestratorDir: string,
  directory: string,
  sessionID?: string,
): string | null {
  if (!orchestratorDir) return null;
  const { tasks, plainSessions } = readTasksFile(join(orchestratorDir, "tasks.json"));
  const sid = sessionID ?? "";
  if (sid) {
    const child = tasks.find((t) => t.childSessionId === sid);
    if (child) {
      const role = child.roleName?.trim() || child.roleId?.trim() || "Agent";
      return [
        "<zandor-orchestrator-child>",
        `Anda adalah agent anak untuk tugas "${child.title ?? ""}" (peran: ${role}, id: ${child.id}).`,
        "Kerjakan hanya lingkup tugas yang diberikan di folder kerja Anda. JANGAN memanggil alat delegasi (`agent_delegate`, `agent_roster`, `agent_merge`, dll.) dan jangan mendelegasikan pekerjaan ke agent lain.",
        "</zandor-orchestrator-child>",
      ].join("\n");
    }
    if (plainSessions.has(sid)) return null;
  }

  const want = normPath(directory || "");
  if (!want) return null;
  const projDir = join(orchestratorDir, "projects");
  if (!existsSync(projDir)) return null;

  let matched: OrchestratorConfig | null = null;
  try {
    for (const name of readdirSync(projDir)) {
      if (!name.endsWith(".json")) continue;
      try {
        const cfg = JSON.parse(readFileSync(join(projDir, name), "utf8")) as OrchestratorConfig;
        if (cfg.mode !== "orchestrator" || !cfg.path) continue;
        if (normPath(cfg.path) === want) {
          matched = cfg;
          break;
        }
      } catch {
        // lewati berkas rusak
      }
    }
  } catch {
    return null;
  }
  if (!matched) return null;

  const lines: string[] = [
    "<zandor-orchestrator>",
    "Project ini berjalan dalam **Mode Orkestrator** dan sesi ini adalah **agent utama**.",
    `Batas paralel: ${matched.maxParallel ?? 4} tugas aktif sekaligus. Model bebas di luar roster: ${matched.allowAnyModel !== false ? "diizinkan" : "hanya model di roster"}.`,
  ];
  const activeRoles = (matched.roster ?? []).filter((r) => r.enabled !== false);
  if (activeRoles.length > 0) {
    lines.push("Roster peran aktif:");
    for (const r of activeRoles) {
      const modelLabel =
        r.providerId?.trim() && r.modelId?.trim() ? `${r.providerId.trim()}/${r.modelId.trim()}` : "warisi model induk";
      lines.push(
        `- \`${r.id}\` (${r.name}): ${r.description ?? ""} [model: ${modelLabel}, isolasi bawaan: ${r.isolation ?? "shared"}]`,
      );
    }
  }
  lines.push(
    [
      "Aturan delegasi:",
      "- Delegasikan hanya bila tugas benar-benar layak dipecah atau dikerjakan paralel (delegasi menambah biaya token). Tugas kecil/langsung kerjakan sendiri.",
      "- Tulis brief mandiri yang jelas: tujuan, batasan lingkup, berkas terkait, dan format keluaran (agent anak tidak melihat riwayat chat ini).",
      '- Gunakan `isolation: "worktree"` untuk pekerjaan paralel yang mengedit kode agar anak tidak saling menimpa berkas; gabungkan hasilnya lewat `agent_merge` setelah anak selesai.',
      "- `agent_delegate` bersifat asinkron dan langsung kembali dengan `taskId`. Setelah mendelegasikan, akhiri giliran Anda — JANGAN memanggil `agent_status` berulang-ulang untuk polling karena hasil anak akan dikirim otomatis sebagai `<agent-result>`.",
    ].join("\n"),
  );
  const activeTasks = sid ? tasks.filter((t) => t.parentSessionId === sid && isActiveStatus(t.status)) : [];
  if (activeTasks.length > 0) {
    lines.push("Tugas anak yang sedang berjalan:");
    for (const t of activeTasks) {
      const role = t.roleName?.trim() || t.roleId?.trim() || "Agent";
      lines.push(`- \`${t.id}\` [${t.status ?? "running"}] ${role} — ${t.title ?? ""}`);
    }
  }
  lines.push("</zandor-orchestrator>");
  return lines.join("\n");
}

/** Enam alat orkestrator yang dikirim ke aplikasi lewat `<app_data>/control`. */
export function createOrchestratorTools(controlDir: string) {
  mkdirSync(controlDir, { recursive: true });
  return {
    agent_roster: tool({
      description:
        "Lihat konfigurasi mode Orkestrator, daftar peran agent aktif, batas paralel, dan tugas anak yang sedang berjalan (hanya di project mode Orkestrator).",
      args: {},
      async execute(_args, ctx) {
        const r = await requestControl(
          controlDir,
          { action: "agent_roster", args: {}, sessionID: ctx.sessionID, directory: ctx.directory || ctx.worktree },
          { timeoutMs: 30_000, signal: ctx.abort },
        );
        return format(r);
      },
    }),
    agent_delegate: tool({
      description:
        "Delegasikan tugas mandiri secara asinkron ke agent anak (hanya di project mode Orkestrator; tidak boleh dipanggil oleh agent anak). Langsung kembali dengan taskId dan childSessionId; hasil anak dikirim otomatis saat selesai sebagai <agent-result>.",
      args: {
        title: tool.schema.string().min(1).max(80).describe("Judul singkat tugas (maks 80 karakter)"),
        brief: tool.schema
          .string()
          .min(1)
          .max(20_000)
          .describe("Brief mandiri lengkap: tujuan, batasan lingkup, berkas terkait, dan format keluaran"),
        role: tool.schema.string().optional().describe("ID atau nama peran dari roster project (opsional jika model disebut langsung)"),
        model: tool.schema.string().optional().describe("Override model berformat provider/model (opsional)"),
        variant: tool.schema.string().optional().describe("Varian/tingkat penalaran model (opsional)"),
        isolation: tool.schema
          .enum(["shared", "worktree"])
          .optional()
          .describe("Isolasi folder kerja: shared (bawaan) atau worktree git terpisah untuk edit kode paralel"),
      },
      async execute(args, ctx) {
        const r = await requestControl(
          controlDir,
          { action: "agent_delegate", args, sessionID: ctx.sessionID, directory: ctx.directory || ctx.worktree },
          { timeoutMs: 60_000, signal: ctx.abort },
        );
        return format(r);
      },
    }),
    agent_status: tool({
      description:
        "Lihat status satu atau semua tugas delegasi milik sesi ini beserta hasil bila selesai (hanya di project mode Orkestrator; jangan polling berulang karena hasil datang otomatis).",
      args: {
        taskId: tool.schema
          .string()
          .optional()
          .describe("ID tugas tertentu (opsional; kosongkan untuk melihat semua tugas sesi ini)"),
      },
      async execute(args, ctx) {
        const r = await requestControl(
          controlDir,
          { action: "agent_status", args, sessionID: ctx.sessionID, directory: ctx.directory || ctx.worktree },
          { timeoutMs: 30_000, signal: ctx.abort },
        );
        return format(r);
      },
    }),
    agent_send: tool({
      description:
        "Kirim pesan lanjutan ke agent anak berdasarkan taskId (hanya di project mode Orkestrator). Bila anak masih sibuk, pesan diantrekan otomatis.",
      args: {
        taskId: tool.schema.string().min(1).describe("ID tugas agent anak"),
        message: tool.schema.string().min(1).max(20_000).describe("Pesan lanjutan untuk agent anak"),
      },
      async execute(args, ctx) {
        const r = await requestControl(
          controlDir,
          { action: "agent_send", args, sessionID: ctx.sessionID, directory: ctx.directory || ctx.worktree },
          { timeoutMs: 30_000, signal: ctx.abort },
        );
        return format(r);
      },
    }),
    agent_cancel: tool({
      description:
        "Hentikan agent anak yang sedang berjalan dan tandai tugasnya dibatalkan (hanya di project mode Orkestrator).",
      args: {
        taskId: tool.schema.string().min(1).describe("ID tugas yang akan dibatalkan"),
      },
      async execute(args, ctx) {
        const r = await requestControl(
          controlDir,
          { action: "agent_cancel", args, sessionID: ctx.sessionID, directory: ctx.directory || ctx.worktree },
          { timeoutMs: 30_000, signal: ctx.abort },
        );
        return format(r);
      },
    }),
    agent_merge: tool({
      description:
        "Commit perubahan worktree git milik agent anak lalu gabungkan branch-nya ke branch kerja project (hanya di project mode Orkestrator; menolak dan melaporkan daftar berkas bila ada konflik).",
      args: {
        taskId: tool.schema.string().min(1).describe("ID tugas berisolasi worktree yang sudah selesai"),
      },
      async execute(args, ctx) {
        const r = await requestControl(
          controlDir,
          { action: "agent_merge", args, sessionID: ctx.sessionID, directory: ctx.directory || ctx.worktree },
          { timeoutMs: 60_000, signal: ctx.abort },
        );
        return format(r);
      },
    }),
  };
}
