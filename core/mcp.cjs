'use strict';
// MCP JSON-RPC over stdio (legacy protocol). Never write logs to stdout.
const readline=require('node:readline');
const fs=require('node:fs/promises');
const {tools}=require('./catalog.cjs');
const statePath=process.argv[2]||process.env.VIBEFORGE_CONNECTION;
const supported=['2025-11-25','2025-06-18','2025-03-26','2024-11-05'];
const rl=readline.createInterface({input:process.stdin,crlfDelay:Infinity});
const reply=(id,result,error)=>process.stdout.write(JSON.stringify({jsonrpc:'2.0',id,...(error?{error}:{result})})+'\n');
async function call(name,args){
  if(!statePath)throw Error('Chemin de connexion manquant');
  const state=JSON.parse(await fs.readFile(statePath,'utf8'));
  const r=await fetch('http://127.0.0.1:'+state.port+'/tool',{method:'POST',headers:{'Content-Type':'application/json','x-vibeforge-token':state.token},body:JSON.stringify({name,arguments:args}),signal:AbortSignal.timeout(25000)});
  const data=await r.json();if(!r.ok)throw Error(data.error||'Bridge indisponible');return data.result;
}
rl.on('line',async line=>{
  let m;try{m=JSON.parse(line);}catch{return;}
  if(m.id===undefined)return;
  try{
    if(m.method==='initialize')return reply(m.id,{protocolVersion:supported.includes(m.params?.protocolVersion)?m.params.protocolVersion:supported[0],capabilities:{tools:{}},serverInfo:{name:'vibeforge',version:'0.1.0'},instructions:'Use studio_status before modifying Roblox. Tools create editable native objects in VibeForge folder. Never claim a tool succeeded unless its result confirms it.'});
    if(m.method==='ping')return reply(m.id,{});
    if(m.method==='tools/list')return reply(m.id,{tools});
    if(m.method==='tools/call'){
      try{const result=await call(m.params.name,m.params.arguments||{});return reply(m.id,{content:[{type:'text',text:JSON.stringify(result)}],isError:false});}
      catch(e){return reply(m.id,{content:[{type:'text',text:e.message}],isError:true});}
    }
    reply(m.id,null,{code:-32601,message:'Method not found'});
  }catch(e){reply(m.id,null,{code:-32603,message:e.message});}
});
