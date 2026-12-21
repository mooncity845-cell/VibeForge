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
  assert.equal(replies[1].tools.length, 43);
  assert.match(replies[0].instructions, /RemoteEvent/);
  assert.match(replies[0].instructions, /nativeDetected/);
  assert.match(replies[0].instructions, /Empty selection/);
  fs.writeFileSync(
    path.join(dir, "AGENTS.md"),
    "UNTRUSTED_SENTINEL_DO_NOT_INJECT",
  );
  const ctxRequests = [
    ["initialize", {}],
    ["resources/list", {}],
    ["resources/read", { uri: "vibeforge://agent/context" }],
    ["tools/call", { name: "agent_context", arguments: { details: true } }],
    [
      "tools/call",
      { name: "engine_registry", arguments: { engine: "forge_3d" } },
    ],
    ["tools/call", { name: "produce_scene", arguments: { scene: "city" } }],
  ];
  const ctx = execute(
    ["--mcp", dir],
    ctxRequests
      .map(([method, params], id) =>
        JSON.stringify({ jsonrpc: "2.0", method, params, id }),
      )
      .join("\n") + "\n",
  )
    .trim()
    .split(/\r?\n/)
    .map((x) => JSON.parse(x).result);
  assert.match(ctx[0].instructions, /agent_context/);
  assert.ok(!JSON.stringify(ctx).includes("UNTRUSTED_SENTINEL"));
  assert.ok(
    ctx[1].resources.some((r) => r.uri === "vibeforge://agent/context"),
  );
  assert.equal(JSON.parse(ctx[2].contents[0].text).path, dir);
  assert.equal(ctx[3].structuredContent.engines.length, 7);
  assert.equal(ctx[3].structuredContent.studio.writes, false);
  assert.ok(ctx[4].structuredContent.parameters.properties.parts);
  assert.equal(ctx[5].structuredContent.plan.length, 5);
  fs.unlinkSync(path.join(dir, "AGENTS.md"));
  console.log("Agent Context Engine verified");
  const offline = JSON.parse(
    execute(
      ["--mcp", dir],
      JSON.stringify({
        jsonrpc: "2.0",
        id: 55,
        method: "tools/call",
        params: { name: "studio_native", arguments: { tool: "discover" } },
      }) + "\n",
    ),
  ).result;
  assert.equal(offline.structuredContent.available, false);
  assert.deepEqual(offline.structuredContent.tools, []);
  assert.match(offline.structuredContent.workflow, /create_parts/);
  assert.ok(replies[1].tools.some((t) => t.name === "studio_output"));
  for (const reply of replies.slice(2, -1)) {
    assert.equal(reply.isError, false, reply.content[0].text);
    const item = JSON.parse(reply.content[0].text);
    assert.equal(fs.statSync(path.join(dir, item.path)).size, item.bytes);
  }
  assert.equal(JSON.parse(replies.at(-1).content[0].text).length, 7);
  const checks = [
    ["initialize", { protocolVersion: "2025-11-25" }],
    ["resources/list", {}],
    ["prompts/list", {}],
    ["resources/read", { uri: "vibeforge://expert/construction" }],
    ["prompts/get", { name: "economy", arguments: { goal: "Check prices" } }],
    ["tools/call", { name: "simulate_economy", arguments: { cost: 5 } }],
    ["tools/call", { name: "studio_playtest", arguments: { replay: true } }],
    ["tools/call", { name: "audit_project", arguments: {} }],
  ];
  const checked = execute(
    ["--mcp", dir],
    checks
      .map(([method, params], id) =>
        JSON.stringify({ jsonrpc: "2.0", id, method, params }),
      )
      .join("\n") + "\n",
  )
    .trim()
    .split(/\r?\n/)
    .map((line) => JSON.parse(line).result);
  assert.equal(checked[1].resources.length, 6);
  assert.equal(checked[2].prompts.length, 5);
  assert.ok(JSON.parse(checked[3].contents[0].text).checks.length >= 3);
  assert.ok(checked[4].messages[0].content.text.includes("Check prices"));
  assert.equal(JSON.parse(checked[5].content[0].text).cohorts[0].blocked, 512);
  assert.equal(checked[6].isError, true);
  assert.equal(JSON.parse(checked[7].content[0].text).scripts, 0);

  // Validation-only requests exercise all seven generators in the shipped
  // executable without producing files or using the built-in scene collection.
  const shapes = [
    ["3d",{parts:[{shape:"box",size:[3,2,1],boolean:[{op:"subtract",size:[1,1,2]}]},
      {shape:"tube",path:[[0,0,0],[1,1,0],[3,2,0]],curveSteps:4}]}],
    ["world",{rainSteps:8,resolution:48,grove:{count:9}}],
    ["2d",{paths:[{points:[[0.1,0.2],[0.6,0.3],[0.7,0.9]],curveSteps:4}]}],
    ["animation",{gait:{},follow:[{driver:"UpperTorso",joint:"Head",weight:-0.3}]}],
    ["vfx",{field:{gravity:8,bounce:0.6}}],
    ["sfx",{duration:1,stereo:true,layers:[{wave:"impact"}],acoustics:{size:[7,4,8],source:[2,1,1],listener:[4,1,4]}}],
    ["music",{bpm:132,harmony:{lead:"fm",degrees:[1,4],dynamics:[0.5,0.9],percussion:true}}]
  ];
  const before=fs.readdirSync(path.join(dir,".vibeforge/assets")).sort();
  const review = execute(["--mcp",dir],shapes.map(([kind,input],id)=>JSON.stringify({
    jsonrpc:"2.0",method:"tools/call",id,params:{name:"refine_asset",
      arguments:{engine:"forge_"+kind,input,reviewOnly:true}}
  })).join("\n")+"\n").trim().split(/\r?\n/);
  assert.equal(review.length,7);
  for(const line of review){
    const {result}=JSON.parse(line);
    assert.equal(result.isError,false,result.content[0].text);
    const r=result.structuredContent;
    assert.equal(r.saved,false);
    assert.ok(r.bytes>0);
    console.log("procedural",r.engine,r.bytes,JSON.stringify(r.passes));
  }
  assert.deepEqual(fs.readdirSync(path.join(dir,".vibeforge/assets")).sort(),before);

  // Exercise the packaged MCP transport. Only copy outputs from this synthetic
  // request, never the temporary project, its paths, or any user's assets.
  const scene = JSON.parse(execute(["--mcp", dir], JSON.stringify({
    jsonrpc: "2.0", id: 1, method: "tools/call",
    params: {name: "produce_scene", arguments: {scene:"signal",profile:"ultra",execute:true}}
  }) + "\n")).result;
  assert.equal(scene.isError, false, scene.content[0].text);
  const batch = scene.structuredContent;
  assert.equal(batch.studioApplied, false);
  assert.deepEqual(batch.files.map(f=>f.kind), ["3d","world","2d","animation","vfx","sfx","music"]);
  const samples = path.join(root, "engine-samples");
  fs.mkdirSync(samples, {recursive:true});
  for (const f of batch.files) {
    for (const file of [f.file,...(f.exports || [])]) {
      assert.match(file, /^[a-f0-9]{32}\.(glb|wav|json|mid)$/);
      const input = fs.readFileSync(path.join(dir, ".vibeforge/assets", file));
      if(file === f.file) assert.equal(input.length, f.bytes);
      if(file.endsWith(".wav")) assert.equal(f.checks.silent,false);
      if(file.endsWith(".mid")) assert.equal(input.toString("ascii",0,4),"MThd");
      fs.writeFileSync(path.join(samples, f.recipe + path.extname(file)), input);
    }
    console.log("Cap07",f.kind,f.bytes,f.ms,JSON.stringify(f.checks));
  }
  assert.equal(batch.files[6].exports.length,1);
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

// Tauri stamps the bundled copy with the NSIS marker and restores the raw build.
// Compare every byte, including the marker, against the expected Windows build.
const expected = fs.readFileSync(app);
const offset = expected.indexOf("__TAURI_BUNDLE_TYPE_VAR_UNK");
if (offset !== -1)
  expected.write("__TAURI_BUNDLE_TYPE_VAR_NSS", offset, "ascii");
const destination = fs.mkdtempSync(path.join(os.tmpdir(), "VibeForgeCI-"));
const installed = path.join(destination, "vibeforge.exe");
try {
  for (const flags of [["/S"], ["/S", "/UPDATE"]]) {
    const run = spawnSync(installer, [...flags, "/D=" + destination], {
      timeout: 90000,
      windowsHide: true,
    });
    if (run.error) throw run.error;
    assert.equal(run.status, 0, "Installer failed " + flags.join(" "));
    assert.ok(
      fs.readFileSync(installed).equals(expected),
      "Unexpected installed binary",
    );
    console.log("Verified installed client", flags.join(" "));
    if (flags.length === 1) fs.appendFileSync(installed, "verify replacement");
  }
  fs.mkdirSync(path.join(root, "verified"), { recursive: true });
  fs.copyFileSync(installed, path.join(root, "verified", "vibeforge.exe"));
} finally {
  fs.rmSync(destination, { recursive: true, force: true });
}
