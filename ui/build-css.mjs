// Build tooling only (not application code): compiles input.css with Tailwind CSS + DaisyUI.
// Trunk runs this as a post_build hook and tells it where the build output is through
// TRUNK_STAGING_DIR. A Node script is used instead of a shell command so the same hook
// works on Windows, macOS and Linux, and with spaces in the project path.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const cliDir = join(here, "node_modules", "@tailwindcss", "cli");

let cliEntry;
try {
  const pkg = JSON.parse(readFileSync(join(cliDir, "package.json"), "utf8"));
  cliEntry = join(cliDir, typeof pkg.bin === "string" ? pkg.bin : pkg.bin.tailwindcss);
} catch {
  console.error("Tailwind CSS is not installed. Run `pnpm install` in the ui/ folder first.");
  process.exit(1);
}

const outDir = process.env.TRUNK_STAGING_DIR ?? join(here, "dist");
const args = [cliEntry, "--input", join(here, "input.css"), "--output", join(outDir, "app.css")];
if (process.env.TRUNK_PROFILE === "release") args.push("--minify");

const result = spawnSync(process.execPath, args, { cwd: here, stdio: "inherit" });
process.exit(result.status ?? 1);
