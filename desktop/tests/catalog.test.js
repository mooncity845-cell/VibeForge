import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  modes,
  fields,
  providers,
  basename,
  escapeText,
  poseAt,
  rgb,
} from "../src/catalog.js";
test("Every generator has a matching MCP tool and controls", () => {
  const tools = JSON.parse(
    readFileSync(new URL("../src-tauri/src/tools.json", import.meta.url)),
  );
  assert.equal(new Set(tools.map((t) => t.name)).size, 19);
  for (const [id, m] of Object.entries(modes)) {
    assert.ok(tools.some((t) => t.name === "forge_" + id));
    for (const field of m.fields)
      assert.ok(field in fields || ["color", "rig"].includes(field));
  }
  assert.equal(Object.keys(providers).length, 6);
});
test("Project labels and colour controls", () => {
  assert.equal(basename("C:\\Jeux\\Îles\\"), "Îles");
  assert.equal(escapeText('<">'), "&lt;&quot;&gt;");
  assert.deepEqual(rgb("#ff00ff"), [1, 0, 1]);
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
