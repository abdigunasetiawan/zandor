// Ekspor katalog i18n TS (packages/i18n, React — dibekukan, ADR-078) ke JSON apps/desktop-gpui.
// PERINGATAN: katalog GPUI (`apps/desktop-gpui/assets/i18n/*.json`) kini berkembang sendiri dan berisi ratusan kunci
// yang tidak ada di packages/i18n. Menjalankan ekspor ini MENIMPA dan MENGHAPUS kunci-kunci itu (pernah terjadi
// 29-11-2026). Skrip hanya berjalan dengan `--force`.
import { catalogs } from "../packages/i18n/src/index";

if (!process.argv.includes("--force")) {
  console.error(
    "Ditolak: ekspor akan menimpa apps/desktop-gpui/assets/i18n/*.json dengan katalog React lama dan menghapus kunci GPUI.\n" +
      "Sunting JSON GPUI langsung. Bila benar-benar perlu, jalankan dengan --force lalu periksa `git diff`.",
  );
  process.exit(1);
}
for (const [loc, msgs] of Object.entries(catalogs)) {
  await Bun.write(`apps/desktop-gpui/assets/i18n/${loc}.json`, JSON.stringify(msgs, null, 1));
}
