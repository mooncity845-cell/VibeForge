import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  modes,
  providers,
  basename,
  escapeText,
  poseAt,
} from "../src/catalog.js";
test("Every generator has a matching MCP tool and no manual generation controls", () => {
  const tools = JSON.parse(
    readFileSync(new URL("../src-tauri/src/tools.json", import.meta.url)),
  );
  assert.equal(new Set(tools.map((t) => t.name)).size, 40);
  for (const [id, m] of Object.entries(modes)) {
    assert.ok(tools.some((t) => t.name === "forge_" + id));
  }
  const shell = readFileSync(
    new URL("../src/main.js", import.meta.url),
    "utf8",
  );
  assert.doesNotMatch(shell, /atelier|data-mode|invoke\("generate"/i);
  assert.equal(Object.keys(providers).length, 6);
});
test("Project labels", () => {
  assert.equal(basename("C:\\Jeux\\Îles\\"), "Îles");
  assert.equal(escapeText('<">'), "&lt;&quot;&gt;");
});
test("Pose sampling uses time and joint name", () => {
  const frames = [
    { time: 0, poses: [{ name: "Head", rotation: [0, 0, 0] }] },
    {
      time: 2,
      poses: [
        { name: "Torso", rotation: [0, 0, 0] },
        { name: "Head", rotation: [30, 10, -10] },
      ],
    },
  ];
  assert.deepEqual(poseAt(frames, 1)[0].rotation, [15, 5, -5]);
  assert.deepEqual(poseAt(frames, 5), frames[1].poses);
});

import { art, coverKey } from "../src/covers.js";
test("Project artwork is local and distinguishes common project names", () => {
  const keys = [
    "Miami RP",
    "Station Horizon",
    "Îles tropicales",
    "Héli Rescue",
    "Livraison express",
    "Circuit nocturne",
  ].map(coverKey);
  assert.equal(new Set(keys).size, keys.length);
  assert.ok(
    Object.values(art).every((a) => a[2].startsWith("data:image/svg+xml,")),
  );
});
test("Cloud access uses two explicit operations and no arbitrary URL", () => {
  const tools = JSON.parse(
    readFileSync(new URL("../src-tauri/src/tools.json", import.meta.url)),
  );
  const cloud = tools.filter((t) => t.name.startsWith("roblox_"));
  assert.deepEqual(
    cloud.map((t) => t.name),
    ["roblox_read", "roblox_upload"],
  );
  assert.deepEqual(cloud[1].inputSchema.required, ["file", "name"]);
  assert.ok(
    cloud.every(
      (t) =>
        !t.inputSchema.additionalProperties && !t.inputSchema.properties.url,
    ),
  );
});
