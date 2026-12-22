import test from "node:test";
import assert from "node:assert/strict";
import {scriptOf,snapshot} from "../src/qwen.js";
import {compile} from "../src/versions.js";
test("Studio receives only complete, unambiguous Luau drafts",async()=>{
  const text="Voici un exemple\n```luau\nlocal s = 'Crème'\n```";
  assert.equal(scriptOf(text),"local s = 'Crème'");
  assert.equal(scriptOf(text,true),"");
  assert.equal(scriptOf(text+text),"");
  assert.equal(scriptOf("réponse ordinaire"),"");
  assert.equal(scriptOf("```lua\nprint(12)"),"");
  await compile(scriptOf(text),"Qwen");
  await assert.rejects(compile(scriptOf("local ="),"Qwen"));
});
test("Scene snapshot contains only first-level names and classes, bounded",()=>{
  assert.equal(snapshot({objects:[{name:"Ma porte",class:"Model",source:"private"}]}),"Ma porte · Model");
  assert.ok(snapshot({objects:Array(40).fill({name:"e".repeat(900),class:"abc"})}).length<=500);
});
import { progressText } from "../src/qwen.js";
test("Download feedback stays usable when a server omits the length",()=>{
  assert.equal(progressText({label:"Démarrage"}),"Démarrage");
  assert.equal(progressText({label:"Qwen",done:5,total:20}),"Qwen · 25 %");
  assert.equal(progressText({label:"Qwen",done:22,total:20}),"Qwen · 100 %");
});
