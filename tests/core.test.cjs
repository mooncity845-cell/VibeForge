'use strict';
const test=require('node:test');
const assert=require('node:assert/strict');
const {building,road}=require('../core/geometry.cjs');
const {createBridge,normalizeParts}=require('../core/bridge.cjs');
const {providerRun,parseLine}=require('../core/providers.cjs');
const {tools}=require('../core/catalog.cjs');
const {spawn}=require('node:child_process');
const fs=require('node:fs/promises');
const os=require('node:os');
const path=require('node:path');
const readline=require('node:readline');

test('building geometry has positive dimensions, real entry and multiple floors',()=>{
 const b=building({width:50,depth:30,floors:3,style:'modern'});
 assert.ok(b.parts.length>50);assert.ok(b.parts.length<400);
 assert.ok(b.parts.some(p=>p.name==='Cadre haut entrée'));
 assert.ok(b.parts.some(p=>p.name==='Vitrage'&&p.material==='Glass'));
 assert.ok(b.parts.every(p=>p.size.every(n=>n>0)&&p.position.every(Number.isFinite)));
 assert.throws(()=>building({floors:1.2}));assert.throws(()=>building({width:0}));
});
test('road is centered, contains sidewalks and bounded lane marks',()=>{
 const r=road({length:80,width:20,origin:[10,0,20]});
 assert.equal(r.parts[0].position[0],10);assert.ok(r.parts.some(p=>p.name==='Trottoir'));
 assert.ok(r.parts.every(p=>p.size.every(n=>n>0)));assert.throws(()=>road({length:10000}));
});
test('parts validation rejects unsafe sizes, colors and excessive count',()=>{
 assert.throws(()=>normalizeParts({parts:[{size:[0,1,1]}]}));
 assert.throws(()=>normalizeParts({parts:[{size:[1,1,1],color:[-1,0,0]}]}));
 assert.throws(()=>normalizeParts({parts:Array(201).fill({size:[1,1,1]})}));
 assert.equal(normalizeParts({parts:[{size:[1,1,1]}]}).parts[0].material,'SmoothPlastic');
});
test('five genuine CLI commands and no shell interpolation',()=>{
 const mcp={command:'C:\\Program Files\\VibeForge\\VibeForge.exe',script:'C:\\test\\mcp.cjs',state:'C:\\test\\bridge.json',env:{ELECTRON_RUN_AS_NODE:'1'}};
 const p='Build this; whoami & echo hi';
 for(const id of ['codex','claude','opencode','grok','agy']){
  const r=providerRun(id,p,null,mcp);assert.ok(r.args.length>1);assert.ok(r.stdin===p||r.args.includes(p));assert.ok(!r.args.includes('--yolo')&&!r.args.includes('--dangerously-skip-permissions'));
 }
 assert.ok(providerRun('codex',p,'abc-123',mcp).args.includes('resume'));
 assert.ok(providerRun('claude',p,'abc-123',mcp).args.includes('--resume'));
 assert.ok(providerRun('opencode',p,null,mcp).env.OPENCODE_CONFIG_CONTENT.includes('vibeforge'));
 assert.throws(()=>providerRun('codex',p,'bad;cmd',mcp));
});
test('structured provider output parsers',()=>{
 assert.equal(parseLine('codex',JSON.stringify({type:'thread.started',thread_id:'abc'})).id,'abc');
 assert.equal(parseLine('codex',JSON.stringify({type:'item.completed',item:{type:'agent_message',text:'Hi'}})).text,'Hi');
 assert.equal(parseLine('claude',JSON.stringify({type:'result',result:'Done',session_id:'xyz'})).kind,'final');
 assert.equal(parseLine('opencode',JSON.stringify({type:'text',part:{text:'Hello'},sessionID:'ses_1'})).text,'Hello');
 assert.equal(parseLine('agy',JSON.stringify({status:'SUCCESS',response:'Hello',conversation_id:'1'})).text,'Hello');
});
test('localhost bridge pairs, rejects unauthorized, requires writes and returns Studio result',async t=>{
 const b=createBridge({timeoutMs:1000});const port=await b.start();t.after(()=>b.close());
 assert.ok(port>0);assert.notEqual(b.pluginToken,b.agentToken);
 async function post(route,token,data,origin){
  const res=await fetch('http://127.0.0.1:'+port+route,{method:'POST',headers:{'Content-Type':'application/json','x-vibeforge-token':token,...(origin?{Origin:origin}:{})},body:JSON.stringify(data)});
  return {status:res.status,...await res.json()};
 }
 assert.equal((await post('/poll','bad',{})).status,403);
 assert.equal((await post('/poll',b.pluginToken,{id:'studio'},'https://evil.example')).status,403);
 assert.equal((await post('/tool',b.pluginToken,{name:'studio_status'})).status,403);
 assert.equal((await post('/tool',b.agentToken,{name:'studio_status'})).result.connected,false);
 assert.equal((await post('/poll',b.pluginToken,{id:'studio',writes:false,studio:'Test'})).status,200);
 assert.equal((await post('/tool',b.agentToken,{name:'create_building'})).status,400);
 assert.equal((await post('/poll',b.pluginToken,{id:'another-studio',writes:true})).status,409);
 await post('/poll',b.pluginToken,{id:'studio',writes:true});
 const request=post('/tool',b.agentToken,{name:'create_building',arguments:{width:30}});
 await new Promise(r=>setTimeout(r,30));
 const polled=await post('/poll',b.pluginToken,{id:'studio',writes:true});assert.equal(polled.job.action,'create_parts');assert.ok(polled.job.args.parts.length>10);
 await post('/result',b.pluginToken,{id:polled.job.id,studioId:'studio',ok:true,result:{parts:polled.job.args.parts.length}});
 assert.ok((await request).result.parts>10);
});
test('MCP stdio lists tools, initializes and executes authenticated status',async t=>{
 const b=createBridge();const port=await b.start();t.after(()=>b.close());
 const dir=await fs.mkdtemp(path.join(os.tmpdir(),'vibeforge-test-'));t.after(()=>fs.rm(dir,{recursive:true,force:true}));
 const file=path.join(dir,'bridge.json');await fs.writeFile(file,JSON.stringify({port,token:b.agentToken}));
 const child=spawn(process.execPath,[path.join(__dirname,'../core/mcp.cjs'),file],{stdio:['pipe','pipe','pipe']});
 t.after(()=>child.kill());
 const messages=new Map();const rl=readline.createInterface({input:child.stdout});
 rl.on('line',line=>{const m=JSON.parse(line);messages.get(m.id)?.(m);});
 function request(id,method,params){return new Promise((resolve,reject)=>{const timeout=setTimeout(()=>reject(Error('MCP timeout')),3000);messages.set(id,m=>{clearTimeout(timeout);resolve(m);});child.stdin.write(JSON.stringify({jsonrpc:'2.0',id,method,params})+'\n');});}
 assert.equal((await request(1,'initialize',{protocolVersion:'2025-03-26'})).result.protocolVersion,'2025-03-26');
 assert.equal((await request(2,'tools/list',{})).result.tools.length,tools.length);
 const r=await request(3,'tools/call',{name:'studio_status',arguments:{}});assert.equal(r.result.isError,false);assert.equal(JSON.parse(r.result.content[0].text).connected,false);
 child.stdin.end();
});
