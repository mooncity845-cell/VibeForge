'use strict';
const fs=require('node:fs');
const path=require('node:path');
const os=require('node:os');
const {spawn}=require('node:child_process');
const readline=require('node:readline');
const {randomUUID}=require('node:crypto');
const providers=[
 {id:'codex',name:'Codex',vendor:'OpenAI',bin:'codex',npm:'@openai/codex',link:'https://developers.openai.com/codex/cli/'},
 {id:'claude',name:'Claude Code',vendor:'Anthropic',bin:'claude',npm:'@anthropic-ai/claude-code',link:'https://code.claude.com/docs/en/setup'},
 {id:'opencode',name:'OpenCode',vendor:'OpenCode',bin:'opencode',npm:'opencode-ai',link:'https://opencode.ai/docs/'},
 {id:'grok',name:'Grok Build',vendor:'xAI',bin:'grok',link:'https://docs.grok.com/build/overview'},
 {id:'agy',name:'Antigravity',vendor:'Google',bin:'agy',link:'https://antigravity.google/docs/getting-started/'}
];
function exists(p){try{return fs.statSync(p).isFile();}catch{return false;}}
function nodeProgram(env=process.env){
 const exe=process.platform==='win32'?'node.exe':'node';
 for(const dir of (env.PATH||env.Path||'').split(path.delimiter).filter(Boolean)){
  const file=path.resolve(dir,exe); if(exists(file))return {file,env:{}};
 }
 return {file:process.execPath,env:process.versions.electron?{ELECTRON_RUN_AS_NODE:'1'}:{}};
}
function detectOne(p, env=process.env, executableOverride){
 if(executableOverride&&exists(executableOverride)&&!/[.](cmd|bat|ps1)$/i.test(executableOverride))return {file:executableOverride,prefix:[],env:{}};
 const homes=[path.join(os.homedir(),'.local','bin'),path.join(os.homedir(),'.grok','bin'),path.join(os.homedir(),'.opencode','bin'),path.join(os.homedir(),'.claude','bin')];
 if(env.LOCALAPPDATA)homes.push(path.join(env.LOCALAPPDATA,'agy','bin'),path.join(env.LOCALAPPDATA,'Programs','Claude','bin'));
 if(env.APPDATA)homes.push(path.join(env.APPDATA,'npm'));
 const dirs=[...new Set([...(env.PATH||env.Path||'').split(path.delimiter),...homes].filter(Boolean).map(x=>x.replace(/^"|"$/g,'')))];
 for(const dir of dirs){
  const file=path.resolve(dir,process.platform==='win32'?p.bin+'.exe':p.bin);
  if(exists(file))return {file,prefix:[],env:{}};
  // npm-generated Windows .cmd shims are never passed to a shell. Read the
  // known package manifest and invoke its actual entrypoint with Node.
  if(p.npm){
   const pkgDir=path.resolve(dir,'node_modules',p.npm);
   try {
    const pkg=JSON.parse(fs.readFileSync(path.join(pkgDir,'package.json'),'utf8'));
    const rel=typeof pkg.bin==='string'?pkg.bin:pkg.bin?.[p.bin];
    if(rel){
      const entry=path.resolve(pkgDir,rel);
      if(entry.startsWith(pkgDir+path.sep)&&exists(entry)){
        if(entry.toLowerCase().endsWith('.exe'))return {file:entry,prefix:[],env:{}};
        if(/\.(?:c?m?js|ts)$/i.test(entry)||!path.extname(entry)){
          const node=nodeProgram(env);return {file:node.file,prefix:[entry],env:node.env};
        }
      }
    }
   }catch{}
  }
 }
 return null;
}
function detectAll(overrides={}){return providers.map(p=>{const launch=detectOne(p,process.env,overrides[p.id]);return {...p,installed:!!launch,path:launch?(launch.prefix[0]||launch.file):null};});}
const toml=x=>JSON.stringify(x);
function mcpArgs(m){return {command:m.command,args:[m.script,m.state],env:m.env||{}};}
function providerRun(id,prompt,session,mcp,model=''){
 if(typeof prompt!=='string'||!prompt.trim()||prompt.length>40000)throw Error('Message vide ou trop long.');
 if(session&&!/^[a-zA-Z0-9_-]{1,160}$/.test(session))throw Error('ID de session invalide');
 if(model&&!/^[a-zA-Z0-9._:/-]{1,120}$/.test(model))throw Error('Modèle invalide');
 const opt=model?['--model',model]:[], cfg=mcpArgs(mcp);
 switch(id){
  case 'codex': {
   const args=['-c','mcp_servers.vibeforge.command='+toml(cfg.command),'-c','mcp_servers.vibeforge.args='+toml(cfg.args),'-c','mcp_servers.vibeforge.env='+('{'+Object.entries(cfg.env).map(([k,v])=>k+'='+toml(v)).join(',')+'}'),'-c','mcp_servers.vibeforge.tool_timeout_sec=25','--ask-for-approval','never','exec','--json','--skip-git-repo-check','--sandbox','workspace-write',...opt];
   if(session)args.push('resume',session,'-');else args.push('-');
   return {args,stdin:prompt};
  }
  case 'claude': return {args:['-p','--output-format','stream-json','--verbose','--mcp-config',JSON.stringify({mcpServers:{vibeforge:cfg}}),'--allowedTools','mcp__vibeforge__*',...(session?['--resume',session]:[]),...opt],stdin:prompt};
  case 'opencode': {
   let existing={};try{existing=JSON.parse(process.env.OPENCODE_CONFIG_CONTENT||'{}');}catch{}
   const server={type:'local',command:[cfg.command,...cfg.args],environment:cfg.env,codemode:false,protocol:'legacy',timeout:30000};
   const config={...existing,mcp:{...existing.mcp,servers:{...existing.mcp?.servers,vibeforge:server}}};
   return {args:['run','--format','json',...(session?['--session',session]:[]),...opt,'--',prompt],env:{OPENCODE_CONFIG_CONTENT:JSON.stringify(config)}};
  }
  case 'grok':{
   const next=session||randomUUID();
   return {args:['--output-format','plain',...(session?['--resume',session]:['--session-id',next]),...opt,'-p',prompt],session:next};
  }
  case 'agy':return {args:['--sandbox','--output-format','json',...(session?['--conversation',session]:[]),...opt,'-p',prompt]};
  default:throw Error('Assistant inconnu');
 }
}
function parseLine(id,line){
 let m;try{m=JSON.parse(line);}catch{return {kind:'log',text:line.slice(0,4000)};}
 if(id==='codex'){
  if(m.type==='thread.started')return {kind:'session',id:m.thread_id};
  if(m.type==='item.completed'&&m.item?.type==='agent_message')return {kind:'message',text:m.item.text};
  if(m.type==='item.started')return {kind:'progress',text:m.item?.type==='mcp_tool_call'?'Outil Studio : '+m.item.tool:'Étape : '+(m.item?.type||'traitement')};
  if(m.type==='error'||m.type==='turn.failed')return {kind:'error',text:m.message||m.error?.message||'Codex a signalé une erreur.'};
 }
 if(id==='claude'){
  if(m.type==='system'&&m.session_id)return {kind:'session',id:m.session_id};
  if(m.type==='assistant'){
   const content=m.message?.content||[];
   const msg=content.filter(x=>x.type==='text').map(x=>x.text).join('\n');
   if(msg)return {kind:'message',text:msg};
   if(content.some(x=>x.type==='tool_use'))return {kind:'progress',text:'Claude utilise un outil'};
  }
  if(m.type==='result')return {kind:m.is_error?'error':'final',text:m.result||m.errors?.join('\n')||'',id:m.session_id};
 }
 if(id==='opencode'){
  if(m.type==='text')return {kind:'message',text:m.part?.text||'',id:m.sessionID};
  if(m.type==='tool_use')return {kind:'progress',text:'OpenCode : '+(m.part?.tool||'outil'),id:m.sessionID};
  if(m.type==='error')return {kind:'error',text:m.error?.data?.message||m.error?.message||'OpenCode a signalé une erreur.',id:m.sessionID};
  if(m.sessionID)return {kind:'session',id:m.sessionID};
 }
 if(id==='agy'&&('response' in m||'conversation_id' in m))return {kind:m.status==='SUCCESS'?'final':'error',text:m.response||m.error||'Antigravity : '+m.status,id:m.conversation_id};
 return null;
}
function startProvider({id,prompt,session,mcp,model,cwd,overrides={},onEvent=()=>{}}){
 const p=providers.find(p=>p.id===id);if(!p)throw Error('Assistant inconnu');
 const launch=detectOne(p,process.env,overrides[id]);if(!launch)throw Error(p.name+' introuvable. Installe et connecte son CLI officiel.');
 const run=providerRun(id,prompt,session,mcp,model);
 const child=spawn(launch.file,[...launch.prefix,...run.args],{cwd,env:{...process.env,...launch.env,...run.env},stdio:['pipe','pipe','pipe'],windowsHide:true,shell:false});
 let ended=false,stopped=false,stderr='',stdout='',reportedError=false;
 if(run.session)onEvent({kind:'session',id:run.session});
 if(id==='grok')child.stdout.on('data',x=>{const t=x.toString();onEvent({kind:'delta',text:t});});
 else if(id==='agy')child.stdout.on('data',x=>{stdout+=x.toString();if(stdout.length>2e6){stdout=stdout.slice(-2e6);}});
 else readline.createInterface({input:child.stdout,crlfDelay:Infinity}).on('line',line=>{const result=parseLine(id,line);if(result){if(result.kind==='error')reportedError=true;onEvent(result);}});
 child.stderr.on('data',x=>{stderr=(stderr+x.toString()).slice(-8000);});
 child.stdin.on('error',()=>{});
 child.stdin.end(run.stdin||'');
 const finish=(code,error)=>{if(ended)return;ended=true;onEvent({kind:'done',code,stopped,error});};
 child.on('error',e=>finish(-1,e.message));
 child.on('close',code=>{
  if(id==='agy'&&stdout.trim()){
   const parsed=parseLine(id,stdout.trim());if(parsed){if(parsed.kind==='error')reportedError=true;onEvent(parsed);}
  }
  finish(reportedError&&code===0?1:code,stopped?null:code!==0?(stderr||'Le CLI a quitté avec le code '+code):reportedError?'Le CLI a signalé une erreur.':null);
 });
 return {stop(){stopped=true;if(!child.killed){if(process.platform==='win32'&&child.pid)spawn('taskkill.exe',['/pid',String(child.pid),'/t','/f'],{windowsHide:true,stdio:'ignore'}).on('error',()=>child.kill());else child.kill('SIGTERM');}}};
}
module.exports={providers,detectOne,detectAll,providerRun,parseLine,startProvider,nodeProgram,mcpArgs};
