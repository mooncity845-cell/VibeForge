import { escapeText as esc } from "./catalog.js";
import { sceneName } from "./home.js";

export function snapshot(data) {
  return (Array.isArray(data?.objects) ? data.objects : []).slice(0, 16)
    .map(o => [o.name, o.class].map(x => String(x ?? "").replace(/[\x00-\x1f<>]/g, " ").slice(0, 38)).join(" · "))
    .join("\n").slice(0, 500) || "Workspace vide";
}
export function scriptOf(text, partial) {
  if (partial) return "";
  const matches = [...text.matchAll(/```(?:luau?|roblox)?[ \t]*\r?\n([\s\S]*?)```/gi)];
  if (text.includes("```")) return matches.length === 1 && text.split("```").length === 3 ? matches[0][1].trim() : "";
  return /^(?:local\s|--|function\s|game[.:]|workspace[.:]|print\(|return\s)/.test(text.trim()) ? text.trim() : "";
}
export function progressText(step) {
  const {label="Préparation de Qwen",done=0,total=0}=step||{};
  return total>0 ? label+" · "+Math.min(100,Math.floor(done*100/total))+" %" : label;
}
const starters = [
  ["PanelsTopLeft", "Barre de vie", "Crée un HUD de vie minimaliste avec une barre animée en Luau."],
  ["Box", "Porte interactive", "Écris un script Luau pour ouvrir une porte avec un ProximityPrompt."],
  ["Sparkles", "Effet de pluie", "Crée un effet de pluie légère en Luau pour un PC peu puissant."],
];
const mark = `<svg width="66" height="70" viewBox="0 0 76 80" aria-hidden="true">
<defs><linearGradient id="topQ"><stop stop-color="#aaaeff"/><stop offset="1" stop-color="#e4cbff"/></linearGradient>
<linearGradient id="sideQ" x2="0.7" y2="1"><stop stop-color="#867aff"/><stop offset="1" stop-color="#5133c6"/></linearGradient></defs>
<path d="M5 53 38 71 71 53 71 59 38 77 5 59Z" fill="#604fe4" opacity=".5"/>
<path d="M5 43 38 61 71 43 71 49 38 67 5 49Z" fill="#887aff"/>
<path d="M5 22 38 4 71 22 38 40Z M27 22 38 28 49 22 38 16Z" fill="url(#topQ)" fill-rule="evenodd"/>
<path d="M5 22 38 40 38 55 5 37Z" fill="#958cff"/><path d="M38 40 71 22 71 37 38 55Z" fill="url(#sideQ)"/>
<path d="M27 22 38 16 49 22 38 28Z" fill="#392f80"/></svg>`;
const chats = new Map();
export function openLocal({host, invoke, listen, project, status, icon, notice, compile}) {
  const thread = chats.get(project) || {items:[], draft:""};
  chats.set(project, thread);
  const items = thread.items;
  host.innerHTML = `<section class="qa">
    <div class="qbar line"><strong>IA locale</strong><span>Qwen 2.5 Coder · 1,5B</span><span class="space"></span>
    <button class="qimport" hidden title="Choisir un fichier StudioMind-Luau.gguf de confiance">Ajouter StudioMind</button>
    <button class="qfree" hidden>Libérer la RAM</button><button class="qclear">${icon("Plus")} Nouvelle discussion</button></div>
    <div class="qlog"><div class="qwelcome">${mark}<h1>Que veux-tu créer dans Roblox ?</h1>
    <p>Qwen travaille sur ton PC. Tes messages restent sur cet appareil.</p>
    <div class="qideas">${starters.map(([i,title],n)=>`<button data-idea="${n}">${icon(i)} ${title}</button>`).join("")}</div></div>
    <div class="qthread" role="log"></div></div>
    <div class="qbottom">
    <div class="qsetup" hidden>
      <div><span role="status"></span><progress max="100" aria-label="Préparation de Qwen"></progress></div>
      <button class="secondary qpause">Annuler</button>
    </div>
    <div class="qwarn" role="status" hidden></div>
    <form><div class="qline"><span class="qdots" aria-hidden="true"><i></i><i></i><i></i></span>
    <textarea rows="1" aria-label="Message pour Qwen" maxlength="1400" placeholder="Écrire à Qwen…" spellcheck="false"></textarea>
    <button class="primary qsend" aria-label="Envoyer">${icon("ArrowRight",19)}</button></div>
    <div class="line qmeta"><button type="button" class="qscene" aria-pressed="false"></button>
    <span class="space"></span><span class="qstate"></span><button type="button" class="qrefresh" title="Actualiser le moteur" aria-label="Actualiser le moteur">${icon("RefreshCw",14)}</button></div></form></div>
  </section>`;
  const root=host.querySelector(".qa"), q=s=>root.querySelector(s);
  const input=q("textarea"), log=q(".qlog"), send=q(".qsend"), scene=q(".qscene");
  let job="", attached="", disposed=false, info={}, unsubscribe, stopping=false;
  let preparing=false, failed=false, paused=false, checking=0, timer;
  const panel=q(".qsetup"), meter=q(".qsetup progress");
  function warn(msg="") {
    q(".qwarn").textContent=String(msg);
    q(".qwarn").hidden=!msg;
  }
  function resize(){
    input.style.height="auto";
    input.style.height=Math.min(110,input.scrollHeight)+"px";
    send.disabled = stopping || (!job && (preparing || info.busy || !input.value.trim() || !info.engine || !info.model));
    thread.draft=input.value;
  }
  function controls(){
    const s=status();
    if(!s.connected || s.session!==attached) attached="";
    const native=!!s.terminal?.tools;
    const label=s.connected ? sceneName(s) : native ? "Studio · MCP" : "Connecter Studio";
    scene.innerHTML=icon(s.connected||native?"Gamepad2":"Radio",15)+
      `<b>${esc(label)}</b>`+(attached ? icon("Check",14) : s.connected||native ? icon("Plus",13) : "");
    scene.title=s.connected ? "Joindre les noms et types des objets au prochain message" : native ? "Joindre la liste des fenêtres Studio au prochain message" : "Réglages Roblox Studio";
    scene.setAttribute("aria-pressed",String(!!attached || !!nativeAttach));
    scene.disabled=!!job;
    q(".qclear").disabled=!!job;
    const waiting=preparing||!!info.setup;
    q(".qfree").hidden=waiting||!!job||!info.active;
    q(".qimport").hidden=!!info.adapter||!info.model||!info.engine||waiting;
    q(".qimport").disabled=!!job||!!info.busy;
    panel.hidden=!waiting&&!failed;
    const stage=info.setup||{label:info.engine&&info.model?"Démarrage de Qwen":"Installation de Qwen · jusqu’à 1,14 Go"};
    q(".qsetup span").textContent=waiting ? paused ? "Arrêt en cours…" : progressText(stage) : "Préparation interrompue";
    meter.hidden=!waiting;
    if(stage.total>0)meter.value=Math.min(100,stage.done*100/stage.total);
    else meter.removeAttribute("value");
    q(".qpause").textContent=waiting?"Annuler":"Reprendre";
    q(".qpause").disabled=!!job||(waiting&&paused);
    q(".qstate").textContent=(info.adapter?"StudioMind · ":"")+
      (waiting ? "Préparation…" : job ? "Génération…" : info.active ? "En mémoire" : info.engine && info.model ? "En veille" : "Configuration")+
      (info.free!=null ? " · "+(info.free/1024).toFixed(1).replace(".",",")+" Go libres" : "");
    root.classList.toggle("thinking",waiting||!!job);
    send.innerHTML=job ? '<span class="qstop"></span>' : icon("ArrowRight",19);
    send.setAttribute("aria-label",job?"Arrêter":"Envoyer");
    resize();
  }
  let nativeAttach=false;
  function schedule(){
    clearTimeout(timer);
    if(!disposed)timer=setTimeout(()=>{if(job||document.hidden)schedule();else void check()},preparing||info.setup?550:10000);
  }
  async function check(){
    const id=++checking;
    try {
      const current=await invoke("local_status");
      if(disposed||id!==checking)return;
      if(info.setup&&!current.setup&&!preparing&&!current.active)failed=true;
      info=current;
      if(!info.busy&&!preparing&&(!info.model||!info.engine))failed=true;
      if(info.active&&!info.busy)failed=false;
      controls();
    }catch(e){if(!disposed)warn(e)}
    finally{schedule()}
  }
  async function prepare(){
    if(disposed||preparing||job)return;
    failed=false;paused=false;preparing=true;warn();controls();schedule();
    try {
      if(!info.busy)await invoke("local_prepare");
    }catch(e){
      if(disposed)return;
      failed=true;
      warn(paused?"Tu peux reprendre quand tu veux.":e.message||e);
    }finally{
      preparing=false;
      if(!disposed)await check();
    }
  }
  q(".qpause").onclick=async()=>{
    if(!preparing&&!info.setup){await prepare();return}
    paused=true;controls();
    await invoke("local_stop").catch(notice);
  };
  q(".qimport").onclick=async()=>{
    try {
      if(await invoke("local_adapter")){
        if(disposed)return;
        await check();
        await prepare();
      }
    }catch(e){warn(e.message||e)}
  };
  function draw(){
    q(".qwelcome").hidden=items.length>0;
    q(".qthread").innerHTML=items.map((m,i)=>{
      const code=m.role==="ai" && scriptOf(m.text,m.partial);
      return `<div class="qmsg ${m.role}">${m.role==="ai"?'<strong>Qwen</strong>':""}
        ${m.label?`<small>${esc(m.label)}</small>`:""}<pre>${esc(m.text)}</pre>
        ${m.partial?"<small>Réponse tronquée. Demande une version plus courte.</small>":""}
        ${m.role==="ai" ? `<div class="line"><button data-copy="${i}">${code?"Copier le code":"Copier"}</button>
        ${code ? `<select aria-label="Type du brouillon"><option>Script</option><option>LocalScript</option></select><button data-draft="${i}">${icon("Gamepad2",14)} Brouillon dans Studio</button>`:""}</div>`:""}</div>`;
    }).join("");
    log.scrollTop=log.scrollHeight;
  }
  log.onclick=async e=>{
    const button=e.target.closest("button");
    if(!button)return;
    const {idea,copy,draft}=button.dataset;
    if(idea!==undefined){input.value=starters[idea][2];resize();input.focus();return}
    const m=items[copy??draft];
    if(!m)return;
    const code=scriptOf(m.text,m.partial);
    try {
      if(copy!==undefined){await navigator.clipboard.writeText(code||m.text);notice("Copié");return}
      if(!code||job)return;
      const s=status();
      if(!s.connected||!s.writes)throw Error("Ouvre la scène en édition avec le plugin VibeForge Sync.");
      if(m.session && m.session!==s.session)throw Error("La scène a changé. Vérifie le code avant de le réutiliser.");
      button.disabled=true;
      const kind=button.previousElementSibling.value;
      await compile(code,"Brouillon Qwen");
      if(disposed || !button.isConnected || status().session!==s.session)return;
      await invoke("studio",{action:"local_draft",project,options:{source:code,kind,session:s.session}});
      notice("Brouillon désactivé ajouté dans Studio. Relis-le avant activation.");
    }catch(error){notice(error.message||error)}
    finally{button.disabled=false}
  };
  scene.onclick=()=>{
    const s=status();
    if(s.connected) {attached=attached?"":s.session;nativeAttach=false}
    else if(s.terminal?.tools)nativeAttach=!nativeAttach;
    else {document.querySelector("#manage").click();return}
    controls();
  };
  q(".qclear").onclick=()=>{items.length=0;input.value="";attached="";nativeAttach=false;draw();controls();warn();void check();input.focus()};
  q(".qfree").onclick=async()=>{await invoke("local_stop").catch(notice);await check()};
  q(".qrefresh").onclick=()=>void check();
  input.oninput=resize;
  input.onkeydown=e=>{
    if(e.key==="Enter"&&!e.shiftKey&&!e.isComposing){e.preventDefault();if(!job&&!send.disabled)q("form").requestSubmit()}
  };
  const listening=listen("vf-qwen",({payload})=>{
    if(disposed||!job||payload.request!==job)return;
    const bubble=q(".qstream pre");
    if(!bubble)return;
    const atBottom=log.scrollTop+log.clientHeight>log.scrollHeight-60;
    if(!bubble.dataset.started){bubble.textContent="";bubble.dataset.started="yes"}
    bubble.append(document.createTextNode(payload.delta));
    if(atBottom)log.scrollTop=log.scrollHeight;
  }).then(off=>{if(disposed)off();else unsubscribe=off}).catch(()=>{});
  q("form").onsubmit=async e=>{
    e.preventDefault();
    if(job){
      stopping=true;resize();await invoke("local_stop").catch(notice);return;
    }
    const prompt=input.value.trim();
    if(!prompt||send.disabled)return;
    const request=job=crypto.randomUUID(), s=status(), session=attached, useNative=nativeAttach;
    const [prev,last]=items.slice(-2);
    input.value="";failed=false;warn();controls();
    q(".qwelcome").hidden=true;
    q(".qthread").insertAdjacentHTML("beforeend",`<div class="qmsg me"><pre>${esc(prompt)}</pre></div><div class="qmsg ai qstream"><strong>Qwen</strong><pre>Préparation…</pre></div>`);
    log.scrollTop=log.scrollHeight;
    try{
      await listening;
      let context="", label="";
      if(session){
        const data=await invoke("studio",{project,action:"inspect_scene",options:{}});
        if(!status().connected||status().session!==session)throw Error("La scène a changé. Réessaie.");
        context=snapshot(data);label=sceneName(s);
      }else if(useNative){
        const data=await invoke("studio",{project,action:"quality_windows",options:{}});
        if(data.isError)throw Error("Studio ne répond pas.");
        context=(data.content?.map(c=>c.text).filter(Boolean).join(" ")||JSON.stringify(data.structuredContent||{})).slice(0,500);
        label="Fenêtres Studio · MCP";
      }
      if(disposed||stopping)throw Error("Envoi annulé.");
      const prior=last&&!last.partial&&last.session===(s.session||"");
      const reply=await invoke("local_chat",{request,prompt,history:prior?prev.text:"",answer:prior?last.text:"",scene:context});
      items.push({role:"me",text:prompt,label},{role:"ai",text:reply.text,partial:reply.partial,session:s.session||""});
      if(items.length>40)items.splice(0,2);
      attached="";nativeAttach=false;
    }catch(err){
      if(!input.value){input.value=prompt;thread.draft=prompt}
      warn(stopping?"Réponse interrompue.":err.message||err);
    }finally{
      job="";stopping=false;
      if(!disposed){draw();controls();void check();input.focus()}
    }
  };
  input.value=thread.draft;
  draw();controls();input.focus();
  void (async()=>{
    try{
      info=await invoke("local_status");
      if(disposed)return;
      if(info.active||info.busy){controls();schedule()}
      else await prepare();
    }catch(e){failed=true;warn(e.message||e);controls()}
  })();
  return {update:()=>{if(!disposed){if(status().connected||!status().terminal?.tools)nativeAttach=false;controls()}},
    close:()=>{disposed=true;clearTimeout(timer);unsubscribe?.();if(job)void invoke("local_stop").catch(()=>{})}};
}
