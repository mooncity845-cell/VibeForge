'use strict';
const $=id=>document.getElementById(id);
const api=window.forge;
const names={chat:'Atelier IA',assistants:'Assistants',studio:'Roblox Studio',tools:'Outils créatifs'};
const state={providers:[],tools:[],project:null,provider:'codex',conversations:[],current:null,run:null,bridge:null,activity:[],model:'',view:'chat'};
let toastTimer,saveTimer;
function el(tag,cls,text){const node=document.createElement(tag);if(cls)node.className=cls;if(text!==undefined)node.textContent=text;return node;}
function toast(msg,error=false){$('toast').textContent=String(msg);$('toast').className='toast show'+(error?' error':'');clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').className='toast',4400);}
const error=e=>toast(e?.message||String(e),true);
function nameOf(id){return state.providers.find(p=>p.id===id)?.name||id;}
function current(){return state.conversations.find(c=>c.id===state.current);}
function basename(p){return p?p.split(/[\\/]/).filter(Boolean).pop():'Aucun projet';}
function persist(){clearTimeout(saveTimer);saveTimer=setTimeout(()=>api.save({conversations:state.conversations,provider:state.provider}).catch(error),300);}
function selectView(view){
 state.view=view;
 for(const v of Object.keys(names))$(v+'View').hidden=v!==view;
 document.querySelectorAll('.nav').forEach(b=>b.classList.toggle('active',b.dataset.view===view));$('crumb').textContent=names[view];
 if(view==='assistants')renderProviders();if(view==='studio')renderBridge();
}
function renderProject(){
 $('projectName').textContent=state.project?basename(state.project):'Choisir un projet';
 $('projectHint').textContent=state.project?'Projet local':'Dossier local';
 $('project').title=state.project||'Sélectionner un dossier';$('crumbProject').textContent=basename(state.project);
}
function makeChat(){
 if(state.run)return toast('Arrête la tâche avant de créer une autre conversation.',true);
 state.current=null;
 $('prompt').value='';$('runStatus').textContent='';renderHistory();renderMessages();selectView('chat');$('prompt').focus();
}
function renderHistory(){
 const list=$('history');list.replaceChildren();const cs=state.conversations.filter(c=>c.project===state.project);
 $('chatCount').textContent=cs.length;
 if(!cs.length){list.append(el('div','history-empty','Aucune conversation'));return;}
 for(const c of cs){
  const row=el('div','chat-row'+(c.id===state.current?' selected':''));
  const title=el('button','chat-title',c.title);title.title=c.title;title.onclick=()=>{if(state.run)return toast('Une tâche est active.',true);state.current=c.id;state.provider=c.provider;syncSelect();renderHistory();renderMessages();selectView('chat');};
  const del=el('button','delete-chat','×');del.title='Supprimer de l’historique local';del.onclick=()=>{if(state.run)return toast('Une tâche est active.',true);state.conversations=state.conversations.filter(x=>x.id!==c.id);if(state.current===c.id)state.current=null;renderHistory();renderMessages();persist();};
  row.append(title,del);list.append(row);
 }
}
function renderMessages(scroll=true){
 const messages=$('messages'),c=current();messages.replaceChildren();
 $('welcome').hidden=!!c?.messages?.length;
 for(const m of c?.messages||[]){
  const row=el('div','message '+m.role+(m.error?' error':''));
  const avatar=el('div','message-avatar',m.role==='user'?'V':'◈');
  const body=el('div','message-body');
  body.append(el('div','message-name',m.role==='user'?'Vous':nameOf(c.provider)),el('div','message-text',m.text||''));
  row.append(avatar,body);messages.append(row);
 }
 if(scroll)$('conversation').scrollTop=$('conversation').scrollHeight;
}
function syncSelect(){
 const select=$('provider');select.replaceChildren();
 for(const p of state.providers){const opt=el('option','',p.name+(p.installed?'':' · non détecté'));opt.value=p.id;select.append(opt);}
 select.value=state.provider;
 $('providerStatus').textContent=state.providers.find(p=>p.id===state.provider)?.installed?'CLI détecté · authentification locale':'CLI à installer';
 $('modelBtn').textContent=state.model||'Modèle par défaut ⌄';
}
function renderProviders(){
 const list=$('providerCards');list.replaceChildren();
 for(const p of state.providers){
  const card=el('div','provider-card');const avatar=el('div','provider-avatar',p.name.charAt(0));
  const content=el('div');content.append(el('h3','',p.name),el('p','',p.installed?p.path:p.vendor+' · CLI officiel'));const pill=el('span','status-pill'+(p.installed?' good':''),p.installed?'Détecté':'Non détecté');content.append(pill);
  const buttons=el('div','provider-actions');
  const docs=el('button','outline',p.installed?'Connexion / aide':'Installer');docs.onclick=()=>api.docs(p.id).catch(error);
  const find=el('button','outline','Choisir .exe');find.onclick=async()=>{try{const result=await api.selectExecutable(p.id);if(result){state.providers=result;syncSelect();renderProviders();}}catch(e){error(e);}};
  const mcp=el('button','outline',p.id==='grok'||p.id==='agy'?'Activer MCP':'MCP intégré');mcp.onclick=async()=>{mcp.disabled=true;try{toast(await api.setupMcp(p.id));}catch(e){error(e);}finally{mcp.disabled=false;}};
  const use=el('button','primary','Utiliser');use.disabled=!p.installed;use.onclick=()=>{if(state.run)return toast('Une tâche est active.',true);if(state.provider!==p.id)state.current=null;state.provider=p.id;state.model='';syncSelect();renderHistory();renderMessages();persist();selectView('chat');};
  buttons.append(docs,find,mcp,use);card.append(avatar,content,buttons);list.append(card);
 }
}
const toolLabels={
 studio_status:['◇','État du Studio','Vérifie le jumelage et les autorisations.'],
 inspect_scene:['◫','Inspection de scène','Lit les objets de premier niveau du Workspace.'],
 audit_scene:['✓','Audit de scène','Compte les objets générés et les pièces non ancrées.'],
 create_building:['▥','Architecture 3D','Bâtiments paramétriques, vitrages, corniches, auvents et accès.'],
 create_road:['▧','Routes & voirie','Chaussées, trottoirs, bordures et marquages.'],
 create_parts:['⊞','Modèles 3D','Assemblage de primitives Roblox avec matériaux, couleurs et rotations.'],
 create_animation:['↝','Animations','Brouillons de poses et KeyframeSequence pour les rigs.'],
 create_vfx:['✧','Effets visuels','Émetteurs de particules : étincelles, fumée et magie.'],
 create_sound:['♪','Audio spatial','Ajoute un asset audio Roblox en fonction de son ID.'],
 create_script:['⌘','Programmation Luau','Crée des scripts à relire avant l’activation.']
};
function renderTools(){
 const area=$('toolCards');area.replaceChildren();
 for(const t of state.tools){const label=toolLabels[t.name]||['⊞',t.name,t.description];const card=el('div','tool-card');card.append(el('div','tool-icon',label[0]),el('h3','',label[1]),el('p','',label[2]),el('code','',t.name));const launch=el('button','outline tool-launch','Ouvrir dans l’atelier →');launch.onclick=()=>{if(state.run)return toast('Une tâche est active.',true);selectView('chat');$('prompt').value='Utilise l’outil '+t.name+' de VibeForge. '+label[2]+' ';$('prompt').focus();};card.append(launch);area.append(card);}
}
function renderBridge(){
 const b=state.bridge||{},connected=b.connected===true,writes=connected&&b.writeEnabled;
 $('studioStatus').querySelector('.dot').classList.toggle('online',connected);$('studioStatus').querySelector('span').textContent=connected?'Studio connecté':'Studio hors ligne';
 $('navStudioDot').classList.toggle('online',connected);
 $('inspectorState').textContent=connected?'Connecté':'Hors ligne';$('inspectorState').style.color=connected?'var(--accent)':'';
 $('inspectorWrites').textContent=writes?'Autorisées':'Bloquées';$('inspectorWrites').style.color=writes?'var(--accent)':'';
 $('studioHeadline').textContent=connected?(b.studio||'Roblox Studio'):'En attente de connexion';
 $('studioDetail').textContent=connected?(writes?'Création autorisée dans Studio.':'Connecté en lecture seule.'):'Le plugin Studio n’est pas encore jumelé.';
 $('studioBadge').textContent=connected?'Connecté':'Hors ligne';$('studioBadge').className='status-pill'+(connected?' good':'');
 $('port').textContent=b.port||'—';$('token').textContent=b.token||'—';
}
function pushActivity(text,phase){
 state.activity.unshift({text,phase,time:new Date().toLocaleTimeString('fr-FR',{hour:'2-digit',minute:'2-digit'})});if(state.activity.length>50)state.activity.pop();
 $('activityCount').textContent=state.activity.length;
 const list=$('activity');list.replaceChildren();
 for(const a of state.activity){const item=el('div','activity-row');const body=el('div');body.append(el('b','',a.text),el('small','',a.phase+' · '+a.time));item.append(el('span','bullet',a.phase==='Erreur'?'!':'·'),body);list.append(item);}
}
async function refresh(){try{state.providers=await api.detect();syncSelect();renderProviders();}catch(e){error(e);}}
function busy(on){
 $('send').disabled=on;$('stop').hidden=!on;$('provider').disabled=on;$('modelBtn').disabled=on;$('project').disabled=on;$('runStatus').classList.toggle('busy',on);
 if(on)$('runStatus').textContent='● Assistant en cours…';
}
async function send(){
 const prompt=$('prompt').value.trim();if(!prompt||state.run)return;
 if(!state.project)return toast('Choisis d’abord le dossier de ton projet.',true);
 if(!state.providers.find(p=>p.id===state.provider)?.installed){selectView('assistants');return toast('Installe ou sélectionne le CLI de cet assistant.',true);}
 let c=current();
 if(!c||c.provider!==state.provider){c={id:crypto.randomUUID(),title:prompt.slice(0,55),provider:state.provider,project:state.project,session:null,messages:[]};state.conversations.unshift(c);state.current=c.id;}
 c.messages.push({role:'user',text:prompt});$('prompt').value='';const runId=crypto.randomUUID();
 state.run={id:runId,chatId:c.id,answer:null};busy(true);renderMessages();renderHistory();persist();
 try{await api.run({runId,provider:c.provider,prompt,session:c.session,model:state.model});}
 catch(e){c.messages.push({role:'assistant',text:e?.message||String(e),error:true});state.run=null;busy(false);$('runStatus').textContent='Impossible de démarrer';renderMessages();persist();}
}
function onEvent(e){
 if(e.type==='tool'){const label=toolLabels[e.name]?.[1]||e.name;pushActivity(label,({queued:'En cours',completed:'Terminé',failed:'Erreur',timeout:'Délai dépassé'})[e.phase]||e.phase);return;}
 if(e.type!=='run'||state.run?.id!==e.runId)return;
 const c=state.conversations.find(x=>x.id===state.run.chatId);if(!c)return;
 if(e.id&&typeof e.id==='string')c.session=e.id;
 if(e.kind==='message'||e.kind==='delta'||e.kind==='final'){
  const t=String(e.text||'');if(!t)return;
  if(state.run.answer===null){state.run.answer=c.messages.length;c.messages.push({role:'assistant',text:t});}
  else {const m=c.messages[state.run.answer];if(e.kind==='delta')m.text+=t;else if(e.kind==='final')m.text=t;else if(m.text!==t)m.text+='\n\n'+t;}
  renderMessages();persist();
 }
 if(e.kind==='progress'){const t=String(e.text||'Traitement');$('runStatus').textContent=t;pushActivity(t,'En cours');}
 if(e.kind==='error'){c.messages.push({role:'assistant',text:String(e.text||'Erreur du CLI'),error:true});renderMessages();}
 if(e.kind==='done'){
  if(e.error&&!e.stopped)c.messages.push({role:'assistant',text:String(e.error),error:true});
  if(state.run.answer===null&&!e.error&&!e.stopped&&!c.messages.at(-1)?.error)c.messages.push({role:'assistant',text:'Le CLI s’est terminé sans réponse exploitable. Vérifie sa version et sa connexion.',error:true});
  state.run=null;busy(false);$('runStatus').textContent=e.stopped?'Tâche arrêtée':e.code===0?'Terminé':'La tâche a rencontré une erreur';renderMessages();persist();
 }
}
function modal(title){$('modalTitle').textContent=title;$('modalBody').replaceChildren();$('modal').showModal();return $('modalBody');}
async function boot(){
 if(!api){$('splash').classList.add('exit');setTimeout(()=>$('splash').hidden=true,300);toast('Ouvre l’application Electron pour utiliser les fonctions natives.',true);return;}
 try{
  const result=await api.boot();state.providers=result.providers;state.tools=result.tools;state.project=result.config.project;state.provider=result.config.provider||'codex';state.conversations=result.config.conversations||[];state.bridge=result.bridge;
  $('version').textContent='v'+result.version;renderProject();syncSelect();renderHistory();renderMessages();renderTools();renderBridge();api.onEvent(onEvent);
  setInterval(async()=>{try{state.bridge=await api.bridge();renderBridge();}catch{}},1200);
 }catch(e){error(e);}
 finally{setTimeout(()=>{$('splash').classList.add('exit');setTimeout(()=>$('splash').hidden=true,300);},650);}
}
document.querySelectorAll('.nav').forEach(btn=>btn.onclick=()=>selectView(btn.dataset.view));
document.querySelectorAll('[data-prompt]').forEach(btn=>btn.onclick=()=>{$('prompt').value=btn.dataset.prompt;$('prompt').focus();});
$('newChat').onclick=makeChat;
$('send').onclick=send;
$('stop').onclick=()=>api.stop().then(()=>{$('runStatus').textContent='Arrêt demandé…';}).catch(error);
$('provider').onchange=()=>{if(state.run)return;state.provider=$('provider').value;state.current=null;state.model='';syncSelect();renderHistory();renderMessages();persist();};
$('project').onclick=async()=>{try{const p=await api.chooseProject();if(p){state.project=p;state.current=null;renderProject();renderHistory();renderMessages();selectView('chat');}}catch(e){error(e);}};
$('refreshProviders').onclick=refresh;
$('studioStatus').onclick=()=>selectView('studio');
$('connectStudio').onclick=()=>selectView('studio');
$('toggleInspector').onclick=()=>document.querySelector('.app').classList.toggle('no-inspector');
$('installPlugin').onclick=async()=>{try{const p=await api.installPlugin();if(p){$('studioNotice').textContent='Plugin enregistré : '+p+'. Redémarre Roblox Studio pour le charger.';toast('Plugin enregistré.');}}catch(e){error(e);}};
$('copyPort').onclick=()=>api.copy(String(state.bridge?.port||'')).then(()=>toast('Port copié.')).catch(error);
$('copyToken').onclick=()=>api.copy(String(state.bridge?.token||'')).then(()=>toast('Code copié.')).catch(error);
$('closeModal').onclick=()=>$('modal').close();
$('modelBtn').onclick=()=>{const body=modal('Choisir un modèle');body.append(el('p','','Laisse le champ vide pour utiliser le modèle configuré dans ton CLI. Le nom doit être un identifiant reconnu par cet assistant.'));const field=el('input');field.placeholder='Modèle (facultatif)';field.value=state.model;body.append(field);const apply=el('button','primary','Appliquer');apply.onclick=()=>{if(field.value&&!/^[a-zA-Z0-9._:/-]{1,120}$/.test(field.value))return toast('Identifiant de modèle invalide',true);state.model=field.value;syncSelect();$('modal').close();};body.append(apply);};
$('help').onclick=()=>{const body=modal('À propos de VibeForge');body.append(el('p','','VibeForge est gratuit. Aucun service d’IA propre ni clé API n’est imposé. Les assistants externes gardent leurs propres comptes et quotas.'),el('p','','Les tâches utilisent vos CLI installés et leur configuration de permissions. Choisissez un dossier de projet dédié, relisez les changements et gardez une sauvegarde Studio.'),el('p','','Version expérimentale. Le pont est limité à votre ordinateur et ne lance pas vos scripts Roblox.'));};
$('prompt').onkeydown=e=>{if(e.key==='Enter'&&!e.shiftKey&&!e.isComposing){e.preventDefault();send();}};
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='n'){e.preventDefault();makeChat();}});
boot();
