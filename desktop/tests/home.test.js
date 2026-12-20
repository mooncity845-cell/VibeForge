import test from "node:test";
import assert from "node:assert/strict";
import { homeList, openedLabel, studioLabel } from "../src/home.js";
test("Resume is chronological, cards keep their original menu indices", () => {
  assert.equal(homeList([], []).featured, -1);
  const recent = ["Miami", "Flight", "Shore"];
  assert.deepEqual(homeList(recent, ["Flight", "Miami", "Shore"]), {
    featured: 1,
    others: [
      { p: "Flight", i: 0 },
      { p: "Shore", i: 2 },
    ],
  });
  for (const t of [undefined, 0, "2026", NaN, Date.now() + 20000])
    assert.equal(openedLabel(t), "");
  assert.match(openedLabel(Date.now()), /^Ouvert le /);
});
test("Never advertise editing during play or a disconnected session", () => {
  const s = {
    running: true,
    studio: "Place2 · 0",
    autonomous: true,
    writes: true,
  };
  assert.equal(studioLabel(s), "En attente de Studio");
  assert.equal(
    studioLabel({ ...s, connected: true, protocol: 5, writes: false }),
    "Place2 · Test en cours",
  );
  assert.equal(
    studioLabel({ ...s, connected: true, writes: false }),
    "Place2 · Relancer Studio",
  );
  assert.equal(
    studioLabel({ ...s, connected: true }),
    "Place2 · Modifications autorisées",
  );
});

import { insertOne, nextReceipt } from "../src/batch.js";
test("Receipt and placement survive asynchronous uploads and retries", async () => {
  const receipt = {},
    calls = [];
  const request = async (action, data) => {
    calls.push(action);
    if (action === "batch_upload") return { operation: "operations/ab-cd" };
    if (action === "batch_operation") {
      assert.equal(data.id, "ab-cd");
      return { response: { assetId: "123" } };
    }
    if (calls.length === 3) throw Error("timeout");
    assert.equal(data.assetId, "123");
    return { path: "Game", status: "existing" };
  };
  const run = () =>
    insertOne(
      { id: "A" },
      request,
      (id) => receipt[id],
      (id, value) => (receipt[id] = value),
    );
  assert.match(await run(), /traitement/);
  await assert.rejects(run, /timeout/);
  assert.match(await run(), /Déjà présent/);
  assert.deepEqual(calls, [
    "batch_upload",
    "batch_operation",
    "place_import",
    "place_import",
  ]);
  assert.throws(() => nextReceipt({ error: { message: "refus" } }), /refus/);
});
test("Lost HTTP reply does not resubmit a file", async () => {
  let state,
    count = 0;
  const run = () =>
    insertOne(
      { id: "B" },
      async () => {
        count++;
        throw Error("timeout");
      },
      () => state,
      (_, v) => (state = v),
    );
  await assert.rejects(run, /timeout/);
  await assert.rejects(run, /Vérifie/);
  assert.equal(count, 1);
});
