'use strict';
const {app,BrowserWindow,ipcMain,dialog,shell,clipboard,session}=require('electron');
const fs=require('node:fs');
const fsp=require('node:fs/promises');
const path=require('node:path');
const {spawn}=require('node:child_process');
const {createBridge}=require('../core/bridge.cjs');
const {providers,detectAll,detectOne,startProvider,mcpArgs}=require('../core/providers.cjs');
const {tools}=require('../core/catalog.cjs');
let window,bridge,port,statePath,configFile,mcp,active=null;
let config={project:null,overrides:{},conversations:[],provider:'codex'};
const asset=(dir,file)=>path.join(app.isPackaged?process.resourcesPath:path.join(__dirname,'..'),dir,file);
const send=data=>{if(window&&!window.isDestroyed())window.webContents.send('vf:event',data);};
async function persist(){await fsp.mkdir(path.dirname(configFile),{recursive:true});await fsp.writeFile(configFile,JSON.stringify(config,null,2),{mode:0o600});}
function register(name,fn){ipcMain.handle('vf:'+name,async(evt,...args)=>{
 const mainFrame=window?.webContents.mainFrame;
 if(!mainFrame||evt.sender!==window.webContents||evt.senderFrame?.processId!==mainFrame.processId||evt.senderFrame?.routingId!==mainFrame.routingId)throw Error('Accès refusé.');
 return fn(...args);
});}
function checkedProvider(id){const p=providers.find(x=>x.id===id);if(!p)throw Error('Assistant inconnu');return p;}
function runCommand(launch,args,cwd){
 return new Promise((resolve,reject)=>{
  const child=spawn(launch.file,[...launch.prefix,...args],{cwd,env:{...process.env,...launch.env},stdio:['ignore','pipe','pipe'],shell:false,windowsHide:true});
  let output='';for(const stream of [child.stdout,child.stderr])stream.on('data',x=>output=(output+x.toString()).slice(-5000));
  const timeout=setTimeout(()=>{child.kill();reject(Error('Configuration MCP expirée'));},20000);
  child.on('error',e=>{clearTimeout(timeout);reject(e);});
  child.on('close',code=>{clearTimeout(timeout);code===0?resolve(output):reject(Error(output||'Échec configuration MCP'));});
 });
}
async function configureMcp(id){
 const p=checkedProvider(id);
 if(['codex','claude','opencode'].includes(id))return 'Configuration temporaire fournie automatiquement à chaque conversation.';
 if(!config.project)throw Error('Sélectionne un projet.');
 const yes=await dialog.showMessageBox(window,{type:'question',buttons:['Annuler','Configurer'],defaultId:0,cancelId:0,title:'Activer les outils Studio',message:'Ajouter VibeForge à la configuration MCP de '+p.name+' pour ce projet ?',detail:'Les autres serveurs ne seront pas supprimés. Aucun jeton de connexion n’est écrit dans le projet.'});
 if(yes.response!==1)return 'Annulé.';
 const cfg=mcpArgs(mcp);
 if(id==='agy'){
  const file=path.join(config.project,'.agents','mcp_config.json');let existing={};
  try{existing=JSON.parse(await fsp.readFile(file,'utf8'));}catch(e){if(e.code!=='ENOENT')throw Error('Configuration existante non JSON : modifie-la manuellement.');}
  const current=existing.mcpServers?.vibeforge;
  if(current&&JSON.stringify(current)!==JSON.stringify(cfg))throw Error('Serveur vibeforge existant : vérifie sa configuration.');
  await fsp.mkdir(path.dirname(file),{recursive:true});
  await fsp.writeFile(file,JSON.stringify({...existing,mcpServers:{...existing.mcpServers,vibeforge:cfg}},null,2));
  return 'MCP ajouté à .agents/mcp_config.json.';
 }
 if(id==='grok'){
  const launch=detectOne(p,process.env,config.overrides[id]);if(!launch)throw Error('CLI Grok non installé.');
  const args=['mcp','add','--scope','project','vibeforge',...Object.entries(cfg.env).flatMap(([k,v])=>['-e',k+'='+v]),'--',cfg.command,...cfg.args];
  await runCommand(launch,args,config.project);return 'MCP Grok configuré pour le projet.';
 }
}
async function refreshInstalledPlugin(){
 if(!app.isPackaged||process.platform!=='win32'||!process.env.LOCALAPPDATA)return;
 const target=path.join(process.env.LOCALAPPDATA,'Roblox','Plugins','VibeForge.rbxmx');
 try{await fsp.access(target);}catch{return;}
 const source=asset('studio','VibeForge.rbxmx');
 const next=await fsp.readFile(source);
 if((await fsp.readFile(target)).equals(next))return;
 await fsp.writeFile(target+'.vf-tmp',next);
 await fsp.rename(target+'.vf-tmp',target);
 send({type:'plugin-update',message:'Plugin mis à jour. Redémarre Roblox Studio.'});
}
function startUpdates(){
 if(!app.isPackaged||process.platform!=='win32'||process.env.PORTABLE_EXECUTABLE_FILE)return;
 const {autoUpdater}=require('electron-updater');
 autoUpdater.autoDownload=true;
 autoUpdater.autoInstallOnAppQuit=true;
 autoUpdater.on('error',e=>console.warn('VibeForge update:',e.message));
 autoUpdater.on('update-downloaded',async()=>{
  if(!window||window.isDestroyed())return;
  const r=await dialog.showMessageBox(window,{type:'info',buttons:['Plus tard','Redémarrer'],defaultId:0,cancelId:0,message:'Mise à jour VibeForge prête',detail:'Enregistre ton travail avant de redémarrer. Le plugin sera actualisé au prochain lancement.'});
  if(r.response===1&&!active)autoUpdater.quitAndInstall();
 });
 const check=()=>autoUpdater.checkForUpdates().catch(e=>console.warn('VibeForge update:',e.message));
 check();
 const timer=setInterval(check,6*60*60*1000);timer.unref();
}
function setupHandlers(){
 register('boot',()=>({config,providers:detectAll(config.overrides),tools,version:app.getVersion(),bridge:{port,token:bridge.pluginToken,...bridge.status()}}));
 register('detect',()=>detectAll(config.overrides));
 register('project',async()=>{if(active)throw Error('Arrête la tâche avant de changer de projet.');const r=await dialog.showOpenDialog(window,{properties:['openDirectory'],title:'Choisir le dossier de projet Roblox'});if(r.canceled)return null;config.project=r.filePaths[0];await persist();return config.project;});
 register('executable',async id=>{if(active)throw Error('Une tâche est active.');checkedProvider(id);const r=await dialog.showOpenDialog(window,{properties:['openFile'],title:'Choisir un véritable exécutable CLI',filters:process.platform==='win32'?[{name:'Exécutable',extensions:['exe']}]:undefined});if(r.canceled)return null;config.overrides[id]=r.filePaths[0];await persist();return detectAll(config.overrides);});
 register('docs',id=>shell.openExternal(checkedProvider(id).link));
 register('bridge',()=>({port,token:bridge.pluginToken,...bridge.status()}));
 register('copy',text=>{if(typeof text!=='string'||text.length>50000)throw Error('Texte invalide');clipboard.writeText(text);});
 register('plugin',async()=>{const src=asset('studio','VibeForge.rbxmx');const defaultPath=process.platform==='win32'?path.join(process.env.LOCALAPPDATA||app.getPath('home'),'Roblox','Plugins','VibeForge.rbxmx'):path.join(app.getPath('downloads'),'VibeForge.rbxmx');const r=await dialog.showSaveDialog(window,{title:'Installer le plugin local Roblox Studio',defaultPath,filters:[{name:'Roblox Model',extensions:['rbxmx']}]});if(r.canceled)return null;await fsp.mkdir(path.dirname(r.filePath),{recursive:true});await fsp.copyFile(src,r.filePath);return r.filePath;});
 register('mcp',id=>configureMcp(id));
 register('save',async data=>{
  if(!data||typeof data!=='object'||!Array.isArray(data.conversations)||data.conversations.length>100||JSON.stringify(data).length>5e6)throw Error('Historique invalide');
  config.conversations=data.conversations;config.provider=checkedProvider(data.provider).id;await persist();return true;
 });
 register('run',async data=>{
  if(active)throw Error('Une tâche est déjà active.');
  if(!config.project||!(await fsp.stat(config.project)).isDirectory())throw Error('Choisis un dossier de projet.');
  if(!data||typeof data.prompt!=='string')throw Error('Message invalide.');
  checkedProvider(data.provider);
  const runId=String(data.runId);
  const prefix='Tu es l’assistant de création Roblox dans VibeForge. Pour toute modification Roblox Studio, utilise si disponibles les outils MCP VibeForge. Vérifie studio_status d’abord. N’affirme jamais qu’une scène a été modifiée sans retour positif. Respecte les permissions.\n\n';
  active=startProvider({id:data.provider,prompt:prefix+data.prompt,session:data.session||null,mcp,model:data.model||'',cwd:config.project,overrides:config.overrides,onEvent:e=>{send({type:'run',runId,...e});if(e.kind==='done')active=null;}});
  return {started:true};
 });
 register('stop',()=>{active?.stop();return {requested:!!active};});
}
if(process.env.VIBEFORGE_UI_SMOKE==='1'){app.setPath('userData',path.join(app.getPath('temp'),'vibeforge-ui-smoke-'+process.pid));}
if(!app.requestSingleInstanceLock()){app.quit();}
else app.whenReady().then(async()=>{
 configFile=path.join(app.getPath('userData'),'config.json');
 try{config={...config,...JSON.parse(await fsp.readFile(configFile,'utf8'))};}catch{}
 const pairingFile=path.join(app.getPath('userData'),'studio-pairing.json');
 let pairing={};
 try{pairing=JSON.parse(await fsp.readFile(pairingFile,'utf8'));}catch{}
 const preferred=Number.isInteger(pairing.port)&&pairing.port>=1024&&pairing.port<=65535?pairing.port:0;
 const options={pairingToken:pairing.token,onActivity:event=>send({type:'tool',...event})};
 bridge=createBridge({...options,port:preferred});
 try{port=await bridge.start();}catch(e){if(e.code!=='EADDRINUSE')throw e;bridge=createBridge(options);port=await bridge.start();}
 await fsp.mkdir(path.dirname(pairingFile),{recursive:true});
 await fsp.writeFile(pairingFile,JSON.stringify({port,token:bridge.pluginToken}),{mode:0o600});
 statePath=path.join(app.getPath('userData'),'bridge.json');await fsp.mkdir(path.dirname(statePath),{recursive:true});await fsp.writeFile(statePath,JSON.stringify({port,token:bridge.agentToken}),{mode:0o600});
 mcp={command:process.execPath,script:asset('core','mcp.cjs'),state:statePath,env:{ELECTRON_RUN_AS_NODE:'1'}};
 session.defaultSession.setPermissionRequestHandler((_wc,_perm,callback)=>callback(false));
 window=new BrowserWindow({width:1250,height:800,minWidth:880,minHeight:620,backgroundColor:'#101318',title:'VibeForge',autoHideMenuBar:true,webPreferences:{preload:path.join(__dirname,'preload.cjs'),contextIsolation:true,nodeIntegration:false,sandbox:true,webSecurity:true}});
 window.webContents.setWindowOpenHandler(()=>({action:'deny'}));
 window.webContents.on('will-navigate',e=>e.preventDefault());
 setupHandlers();await window.loadFile(path.join(__dirname,'index.html'));
 await refreshInstalledPlugin().catch(e=>console.warn('Plugin update:',e.message));
 startUpdates();
 if(process.env.VIBEFORGE_UI_SMOKE==='1'){
  try {
   await new Promise(resolve=>setTimeout(resolve,1400));
   const check=await window.webContents.executeJavaScript("({providers:document.querySelector('#provider').options.length,tools:document.querySelectorAll('.tool-card').length,visible:document.querySelector('#splash').hidden,port:document.querySelector('#port').textContent})");
   if(check.providers!==5||check.tools!==10||!check.visible||!Number.isInteger(Number(check.port))||Number(check.port)<1024)throw Error('Interface non initialisée : '+JSON.stringify(check));
   const out=path.join(process.cwd(),'ui-preview');await fsp.mkdir(out,{recursive:true});
   await fsp.writeFile(path.join(out,'welcome.png'),(await window.webContents.capturePage()).toPNG());
   await window.webContents.executeJavaScript("document.querySelector('[data-view=studio]').click(); document.querySelector('#token').textContent='Code de jumelage masqué pour la capture'");
   await new Promise(resolve=>setTimeout(resolve,120));
   await fsp.writeFile(path.join(out,'studio.png'),(await window.webContents.capturePage()).toPNG());
   await window.webContents.executeJavaScript("document.querySelector('[data-view=assistants]').click()");
   await new Promise(resolve=>setTimeout(resolve,120));
   await fsp.writeFile(path.join(out,'assistants.png'),(await window.webContents.capturePage()).toPNG());
   console.log('VibeForge UI smoke passed:',check);app.quit();
  } catch(e){console.error('VibeForge UI smoke failed:',e);app.exit(1);}
 }
}).catch(e=>{dialog.showErrorBox('VibeForge — démarrage impossible',e.message);app.quit();});
app.on('second-instance',()=>{if(window){if(window.isMinimized())window.restore();window.focus();}});
app.on('window-all-closed',()=>app.quit());
app.on('before-quit',()=>{active?.stop();bridge?.close();if(statePath)try{fs.unlinkSync(statePath);}catch{}});
