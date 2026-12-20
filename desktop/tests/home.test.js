import test from "node:test";
import assert from "node:assert/strict";
import {homeList, openedLabel, studioLabel} from "../src/home.js";
test("Resume is chronological, cards keep their original menu indices",()=>{
  assert.equal(homeList([],[]).featured,-1);
  const recent=["Miami","Flight","Shore"];
  assert.deepEqual(homeList(recent,["Flight","Miami","Shore"]),{featured:1,others:[{p:"Flight",i:0},{p:"Shore",i:2}]});
  for (const t of [undefined,0,"2026",NaN,Date.now()+20000]) assert.equal(openedLabel(t),"");
  assert.match(openedLabel(Date.now()),/^Ouvert le /);
});
test("A grant or stale scene never overrides read-only or disconnected",()=>{
  const s={running:true,studio:"Place2 · 0",autonomous:true,writes:true};
  assert.equal(studioLabel(s),"En attente de Studio");
  assert.equal(studioLabel({...s,connected:true,writes:false}),"Place2 · Lecture seule");
  assert.equal(studioLabel({...s,connected:true}),"Place2 · Modifications autorisées");
});
