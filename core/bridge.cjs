'use strict';
const http=require('node:http');
const {randomBytes,timingSafeEqual,randomUUID}=require('node:crypto');
const {tools}=require('./catalog.cjs');
const {building,road,vec,number}=require('./geometry.cjs');
function same(a,b){ const x=Buffer.from(String(a||'')),y=Buffer.from(b);return x.length===y.length&&timingSafeEqual(x,y); }
function normalizeParts(a){
  if (!Array.isArray(a.parts)||!a.parts.length||a.parts.length>200) throw Error('1 à 200 pièces attendues');
  return {name:String(a.name||'Modèle Forge').slice(0,70),parts:a.parts.map(p=>{
    const size=vec(p.size,null,200); if(!size||size.some(x=>x<0.035)) throw Error('Taille invalide : 0.035 à 200');
    const color=vec(p.color,[0.7,0.7,0.7],1);if(color.some(x=>x<0))throw Error('Couleur RGB entre 0 et 1');
    return {name:String(p.name||'Part').slice(0,70),position:vec(p.position),size,color,rotation:vec(p.rotation,[0,0,0],360),material:String(p.material||'SmoothPlastic'),shape:String(p.shape||'Block'),transparency:number(p.transparency,0,1,0),collidable:p.collidable!==false};
  })};
}
function createBridge({port=0, onActivity=()=>{}, timeoutMs=15000, pairingToken}={}){
  const pluginToken=typeof pairingToken==='string'&&/^[a-f0-9]{48}$/.test(pairingToken)?pairingToken:randomBytes(24).toString('hex'), agentToken=randomBytes(32).toString('hex');
  let lastSeen=0, studio='', studioId='', writes=false, pending=[], executions=new Map();
  const status=()=>({connected:Date.now()-lastSeen<5000,studio,writeEnabled:Date.now()-lastSeen<5000&&writes,queued:pending.length});
  const send=(res,code,data)=>{if(res.destroyed)return;res.writeHead(code,{'Content-Type':'application/json','Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});res.end(JSON.stringify(data));};
  async function body(req){let chunks=[],size=0;for await(const chunk of req){size+=chunk.length;if(size>512000)throw Error('Requête trop grande');chunks.push(chunk);}return JSON.parse(Buffer.concat(chunks).toString()||'{}');}
  async function execute(name,args={}){
    const t=tools.find(x=>x.name===name);if(!t)throw Error('Outil inconnu');
    if(name==='studio_status')return status();
    if(!status().connected)throw Error('Roblox Studio non connecté. Ouvre le plugin VibeForge.');
    if(!t.annotations.readOnlyHint&&!writes)throw Error('Active les modifications dans le plugin Roblox Studio.');
    let action=name, data=args;
    if(name==='create_building'){action='create_parts';data=building(args);}
    if(name==='create_road'){action='create_parts';data=road(args);}
    if(name==='create_parts')data=normalizeParts(args);
    if(pending.length+executions.size>30)throw Error('File Studio saturée');
    const id=randomUUID();onActivity({name,phase:'queued'});
    return new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>{pending=pending.filter(j=>j.id!==id);executions.delete(id);reject(Error('Délai Studio dépassé; vérifie la scène avant de relancer.'));onActivity({name,phase:'timeout'});},timeoutMs);
      executions.set(id,{resolve,reject,timer,name,studioId});
      pending.push({id,action,args:data});
    });
  }
  const server=http.createServer(async(req,res)=>{
    try{
      const path=req.url; const plugin=path==='/poll'||path==='/result';
      if(req.method!=='POST'||!['/poll','/result','/tool'].includes(path))return send(res,404,{error:'Not found'});
      if(req.headers.origin||!same(req.headers['x-vibeforge-token'],plugin?pluginToken:agentToken))return send(res,403,{error:'Non autorisé'});
      const data=await body(req);
      if(path==='/poll'){
        const id=String(data.id||'');if(!id||id.length>100)return send(res,400,{error:'ID Studio requis'});
        if(status().connected&&studioId!==id)return send(res,409,{error:'Un autre Studio est déjà connecté'});
        if(studioId!==id){pending=[];for(const x of executions.values()){clearTimeout(x.timer);x.reject(Error('Studio changé'));}executions.clear();}
        studioId=id;lastSeen=Date.now();studio=String(data.studio||'Roblox Studio').slice(0,100);writes=Boolean(data.writes);
        return send(res,200,{job:pending.shift()||null});
      }
      if(path==='/result'){
        const item=executions.get(data.id);
        if(item&&item.studioId===data.studioId){executions.delete(data.id);clearTimeout(item.timer);
          if(data.ok){item.resolve(data.result);onActivity({name:item.name,phase:'completed'});}
          else {item.reject(Error(String(data.error||'Erreur Studio')));onActivity({name:item.name,phase:'failed'});}
        }
        return send(res,200,{ok:true});
      }
      try{const result=await execute(data.name,data.arguments||{});return send(res,200,{result});}
      catch(e){return send(res,400,{error:e.message});}
    }catch(e){send(res,400,{error:e.message});}
  });
  return {start:()=>new Promise((resolve,reject)=>{server.once('error',reject);server.listen(port,'127.0.0.1',()=>resolve(server.address().port));}),status,pluginToken,agentToken,execute,
    close:()=>{for(const x of executions.values()){clearTimeout(x.timer);x.reject(Error('Bridge fermé'));}executions.clear();pending=[];server.closeAllConnections();server.close();}};
}
module.exports={createBridge,normalizeParts};
