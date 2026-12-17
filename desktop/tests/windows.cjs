const fs = require("node:fs"),
  path = require("node:path"),
  os = require("node:os"),
  assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const root = path.resolve("src-tauri/target/release"),
  app = path.join(root, "vibeforge.exe"),
  bundle = path.join(root, "bundle/nsis");
const installer = path.join(
  bundle,
  fs.readdirSync(bundle).find((x) => x.endsWith(".exe")),
);
for (const file of [app, installer, "studio/Sync.rbxmx"])
  console.log(path.basename(file), fs.statSync(file).size, "bytes");
console.log(
  "Installer SHA256",
  require("node:crypto")
    .createHash("sha256")
    .update(fs.readFileSync(installer))
    .digest("hex"),
);
function execute(args, input = "") {
  const r = spawnSync(app, args, {
    input,
    encoding: "utf8",
    timeout: 45000,
    windowsHide: true,
  });
  if (r.error) throw r.error;
  assert.equal(r.status, 0, args[0] + " code " + r.status + " " + r.stderr);
  console.log(args[0], "OK");
  return r.stdout;
}
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "VibeForge test "));
try {
  const requests = [
    ["initialize", { protocolVersion: "2025-06-18" }],
    ["tools/list", {}],
    ...["3d", "world", "2d", "animation", "vfx", "music", "sfx"].map((kind) => [
      "tools/call",
      { name: "forge_" + kind, arguments: require("./recipes.json")[kind] },
    ]),
    ["tools/call", { name: "list_assets", arguments: {} }],
  ];
  const replies = execute(
    ["--mcp", dir],
    requests
      .map(([method, params], id) =>
        JSON.stringify({ jsonrpc: "2.0", id, method, params }),
      )
      .join("\n") + "\n",
  )
    .trim()
    .split(/\r?\n/)
    .map((x) => JSON.parse(x).result);
  assert.equal(replies.length, requests.length);
  assert.equal(replies[1].tools.length, 19);
  for (const reply of replies.slice(2, -1)) {
    assert.equal(reply.isError, false, reply.content[0].text);
    const item = JSON.parse(reply.content[0].text);
    assert.equal(fs.statSync(path.join(dir, item.path)).size, item.bytes);
  }
  assert.equal(JSON.parse(replies.at(-1).content[0].text).length, 7);
} finally {
  fs.rmSync(dir, { recursive: true, force: true });
}
for (const probe of ["--smoke", "--test-pty"]) {
  try {
    execute([probe]);
  } catch (e) {
    console.error(e);
    process.exitCode = 1;
  }
}
