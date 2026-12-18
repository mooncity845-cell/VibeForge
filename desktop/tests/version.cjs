// Run 12 was the last manually distributed build (alpha.6). Re-running a job keeps its number.
const fs = require("node:fs");
const number = Number(process.env.GITHUB_RUN_NUMBER) - 6;
if (!Number.isSafeInteger(number) || number < 7)
  throw Error("Invalid v2 run number");
const version = "2.0.0-alpha." + number;
for (const file of [
  "package.json",
  "package-lock.json",
  "src-tauri/tauri.conf.json",
  "src-tauri/Cargo.toml",
  "src-tauri/Cargo.lock",
]) {
  const original = fs.readFileSync(file, "utf8");
  const pattern = file.endsWith("Cargo.lock")
    ? /(name = "vibeforge"\r?\nversion = ")2\.0\.0-alpha\.\d+(?=")/g
    : /(")2\.0\.0-alpha\.\d+(?=")/g;
  if (!pattern.test(original)) throw Error("Missing version in " + file);
  fs.writeFileSync(
    file,
    original.replace(pattern, (_, prefix) => prefix + version),
  );
}
console.log("VibeForge", version);
if (process.env.GITHUB_OUTPUT)
  fs.appendFileSync(process.env.GITHUB_OUTPUT, "version=" + version + "\n");
