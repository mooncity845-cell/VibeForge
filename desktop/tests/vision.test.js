import test from "node:test";
import assert from "node:assert/strict";
import {measureView} from "../src/vision.js";

test("Render analysis separates empty, clipped and shadowed geometry",()=>{
  const data=new Uint8ClampedArray(4*100);
  const read=()=>measureView(data,10,10);
  assert.deepEqual(read().flags,["empty render"]);
  for(let y=2;y<8;y++)for(let x=2;x<8;x++)data[(10*y+x)*4+3]=255;
  assert.equal(read().coverage,36);
  assert.equal(read().marginPx,2);
  assert.ok(read().flags.includes("mostly dark"));
  data[3]=255;
  assert.ok(read().flags.includes("touches frame"));
  for(let i=0;i<100;i++)data.set([255,255,255,255],4*i);
  assert.ok(read().flags.includes("highlights dominate"));
});
