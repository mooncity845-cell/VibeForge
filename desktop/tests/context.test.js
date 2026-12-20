import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const read = f => readFileSync(new URL("../src-tauri/src/"+f,import.meta.url),"utf8");
const tools = JSON.parse(read("tools.json"));
const registry = JSON.parse(read("registry.json"));
test("Every registered engine is callable and has a bounded local example",()=>{
  assert.deepEqual(Object.keys(registry).sort(), tools.map(t=>t.name).filter(k=>k.startsWith("forge_")).sort());
  for(const [name,item] of Object.entries(registry)){
    const schema=tools.find(t=>t.name===name).inputSchema;
    for(const k of schema.required||[])assert.ok(k in item.example,name+" "+k);
    assert.ok(item.limits && item.format && item.summary);
    assert.ok(JSON.stringify(item.example).length < 1500);
  }
});
test("Project-aware context, no repeated rules and no project content in tool descriptions",()=>{
  assert.equal(tools.filter(t=>t.name==="agent_context").length,1);
  assert.ok(tools.every(t=>!t.description.includes("VibeForge has three independent")));
  assert.ok(tools.find(t=>t.name==="produce_scene").inputSchema.properties.scene.enum.includes("city"));
  assert.equal(read("mcp.rs").includes("sync::remote("),false);
});

