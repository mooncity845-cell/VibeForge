import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { compile } from "../src/versions.js";
import { languages, oneLine, encode } from "../src/voice.js";
test("Syntax checks compile Luau without running it, including Sync V2", async () => {
  await compile("local count: number = 1; error('never execute')", "test");
  await assert.rejects(compile("if then", "syntax"));
  await compile(
    readFileSync(new URL("../studio/Sync.lua", import.meta.url), "utf8"),
    "Sync",
  );
});
test("25 dictation languages, signed PCM and no implicit terminal enter", () => {
  const rust = readFileSync(
    new URL("../src-tauri/src/voice.rs", import.meta.url),
    "utf8",
  );
  assert.equal(Object.keys(languages).length, 25);
  assert.ok(rust.includes(Object.keys(languages).join(" ")));
  assert.equal(oneLine("\nTester\r\nbonjour\x1b"), "Tester  bonjour");
  assert.deepEqual(
    [...Buffer.from(encode([0, 1, -1]), "base64")],
    [0, 0, 255, 127, 1, 128],
  );
});
test("Published creative tool contracts expose all seven upgrades", () => {
  const tools = JSON.parse(
    readFileSync(new URL("../src-tauri/src/tools.json", import.meta.url)),
  );
  const prop = (k) =>
    tools.find((t) => t.name === "forge_" + k).inputSchema.properties;
  assert.ok(prop("3d").parts.items.properties.shape.enum.includes("tube"));
  assert.ok(
    prop("world").corridors && prop("2d").elements.items.properties.toggle,
  );
  assert.ok(
    prop("animation").markers && prop("vfx").emitters.items.properties.flash,
  );
  for (const id of ["sfx", "music"])
    assert.ok(prop(id).room && prop(id).stereo);
  assert.ok(tools.some((t) => t.name === "studio_native"));
  assert.ok(!tools.some((t) => t.name === "sync_script"));
});
