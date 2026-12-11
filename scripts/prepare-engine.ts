// Siapkan artefak engine untuk build/dev: (1) unduh sidecar `opencode` yang di-pin (engine.json) dan verifikasi
// sha256; (2) bundel plugin Zandor (packages/plugin) menjadi satu berkas resource Tauri; (3) siapkan dependensi plugin
// engine (`@opencode-ai/plugin` + turunannya) agar run pertama di laptop pengguna tidak perlu mengunduh dari npm.
// Pemakaian: bun scripts/prepare-engine.ts [--fetch] [--plugin] [--deps]   (tanpa flag = semuanya)
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dir, "..");
const tauri = join(root, "apps", "desktop-gpui"); // binaries/ + resources/ aplikasi GPUI
const args = new Set(process.argv.slice(2));
const both = !args.has("--fetch") && !args.has("--plugin") && !args.has("--deps");

const sha256 = (file: string) => createHash("sha256").update(readFileSync(file)).digest("hex");

async function hostTriple(): Promise<string> {
  const out = await Bun.$`rustc -vV`.text();
  const m = out.match(/^host: (.+)$/m);
  if (!m?.[1]) throw new Error("tidak bisa menentukan target rustc");
  return m[1].trim();
}

async function fetchEngine() {
  const pin = JSON.parse(readFileSync(join(root, "engine.json"), "utf8")) as {
    version: string;
    targets: Record<string, { package: string; binary: string; sha256: string }>;
  };
  const triple = await hostTriple();
  const target = pin.targets[triple];
  if (!target) throw new Error(`engine.json belum mendefinisikan target ${triple} (ADR-027: Windows dulu)`);
  const exe = triple.includes("windows") ? ".exe" : "";
  const dest = join(tauri, "binaries", `opencode-${triple}${exe}`);

  if (existsSync(dest) && sha256(dest) === target.sha256) {
    console.log(`engine ${pin.version}: sudah ada dan hash cocok (${dest})`);
    return;
  }
  const work = mkdtempSync(join(tmpdir(), "zandor-engine-"));
  try {
    console.log(`mengunduh ${target.package}@${pin.version} ...`);
    await Bun.$`npm pack ${`${target.package}@${pin.version}`} --silent`.cwd(work).quiet();
    const tgz = (await Bun.$`ls`.cwd(work).text()).split(/\r?\n/).find((f) => f.endsWith(".tgz"));
    if (!tgz) throw new Error("npm pack tidak menghasilkan .tgz");
    await Bun.$`tar -xzf ${tgz}`.cwd(work).quiet();
    const src = join(work, "package", target.binary);
    const got = sha256(src);
    if (got !== target.sha256) {
      throw new Error(
        `sha256 binary engine TIDAK cocok.\n  diharapkan ${target.sha256}\n  didapat    ${got}\nJangan lanjut; periksa engine.json.`,
      );
    }
    mkdirSync(join(tauri, "binaries"), { recursive: true });
    copyFileSync(src, dest);
    if (!exe) chmodSync(dest, 0o755);
    // v2 mencetak "opencode v2.4.4".
    const ver = (await Bun.$`${dest} --version`.text()).trim().replace(/^opencode\s+v?/, "");
    if (ver !== pin.version) throw new Error(`versi binary ${ver} ≠ pin ${pin.version}`);
    console.log(`engine ${ver} siap: ${dest} (${(statSync(dest).size / 1048576).toFixed(0)} MB, sha256 terverifikasi)`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

async function buildPlugin() {
  const out = join(tauri, "resources");
  mkdirSync(out, { recursive: true });
  const r = await Bun.build({
    // opencode v2 memuat plugin dari folder berisi `server.js`; `@opencode/plugin` disediakan engine.
    entrypoints: [join(root, "packages", "plugin", "src", "v2", "server.ts")],
    outdir: join(out, "zandor-plugin"),
    naming: "server.js",
    target: "bun",
    external: ["@opencode/plugin"],
    minify: true,
  });
  if (!r.success) throw new Error(`build plugin gagal:\n${r.logs.join("\n")}`);
  const dir = join(out, "zandor-plugin");
  writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "zandor", version: "0.0.0", type: "module" }) + "\n");
  console.log(`plugin Zandor dibundel: ${join(dir, "server.js")} (${(statSync(join(dir, "server.js")).size / 1024).toFixed(0)} KB)`);
}

// opencode (Npm.install) melewati pemasangan bila `node_modules` ada dan semua dependensi package.json tercatat di
// package-lock.json. Tanpa salinan ini, run pertama mengunduh ±60 MB dari registry npm sebelum plugin guard dimuat;
// di jaringan lambat/terblokir engine gagal start ("plugin guard env tidak termuat").
async function prepareDeps() {
  // opencode v2 membawa `@opencode/plugin` sendiri; tidak ada dependensi npm yang perlu disiapkan.
  console.log("dependensi engine: tidak diperlukan untuk opencode v2");
  if (Date.now() > 0) return;
  const pin = JSON.parse(readFileSync(join(root, "engine.json"), "utf8")) as { version: string };
  const out = join(tauri, "resources", "engine-deps");
  const stamp = join(out, ".zandor-version");
  if (existsSync(stamp) && readFileSync(stamp, "utf8").trim() === pin.version && existsSync(join(out, "node_modules"))) {
    console.log(`dependensi engine ${pin.version}: sudah ada (${out})`);
    return;
  }
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  writeFileSync(
    join(out, "package.json"),
    JSON.stringify({ dependencies: { "@opencode-ai/plugin": pin.version } }, null, 2) + "\n",
  );
  console.log(`memasang @opencode-ai/plugin@${pin.version} untuk dibawa installer ...`);
  await Bun.$`npm install --ignore-scripts --no-audit --no-fund --omit=dev`.cwd(out).quiet();
  if (!existsSync(join(out, "node_modules", "@opencode-ai", "plugin"))) throw new Error("npm install tidak menghasilkan @opencode-ai/plugin");
  writeFileSync(stamp, pin.version + "\n");
  console.log(`dependensi engine siap: ${out}`);
}

if (both || args.has("--fetch")) await fetchEngine();
if (both || args.has("--deps")) await prepareDeps();
if (both || args.has("--plugin")) await buildPlugin();
