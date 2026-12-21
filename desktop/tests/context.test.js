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


test("Signal covers all seven engines with discoverable procedural controls",()=>{
  const scene=JSON.parse(read("signal.json"));
  const names=["3d","world","2d","animation","vfx","sfx","music"];
  assert.equal(Object.keys(scene).length,names.length);
  for(const [i,recipe] of Object.values(scene).entries()){
    const name="forge_"+names[i];
    const schema=tools.find(t=>t.name===name).inputSchema;
    for(const input of [recipe,registry[name].advanced.example]){
      for(const field of Object.keys(input)) assert.ok(field in schema.properties,name+"."+field);
    }
  }
  assert.ok(tools.find(t=>t.name==="produce_scene").inputSchema.properties.scene.enum.includes("signal"));
});

test("Freeform controls are discoverable independently of the scene library",()=>{
  const refine=tools.find(t=>t.name==="refine_asset");
  assert.deepEqual(refine.inputSchema.properties.engine.enum.sort(),Object.keys(registry).sort());
  assert.equal(refine.annotations.destructiveHint,false);
  for(const [kind,key] of Object.entries({world:"rainSteps","2d":"paths",animation:"follow",vfx:"field",sfx:"acoustics",music:"harmony"})){
    assert.ok(tools.find(t=>t.name==="forge_"+kind).inputSchema.properties[key]);
  }
  assert.ok(tools.find(t=>t.name==="forge_3d").inputSchema.properties.parts.items.properties.boolean);
  assert.match(read("roblox-rules.md"),/No example assets/);
  assert.doesNotMatch(read("refine.rs"),/collection.json|signal.json|production::run/);
});
