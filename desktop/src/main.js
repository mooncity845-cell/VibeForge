import logoURL from "../src-tauri/icons/icon.png";
import "./style.css";
import "@xterm/xterm/css/xterm.css";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  createElement,
  FolderOpen,
  Plus,
  Search,
  Settings2,
  Terminal as Prompt,
  Gamepad2,
  Library,
  Box,
  Mountain,
  PanelsTopLeft,
  PersonStanding,
  Sparkles,
  AudioLines,
  Music2,
  X,
  Maximize2,
  Minimize2,
  GripVertical,
  ChevronDown,
  ArrowRight,
  RefreshCw,
  Check,
  Folder,
  Radio,
  Layers,
  ArrowUpRight,
} from "lucide";
import { providers, modes, escapeText as esc, basename } from "./catalog.js";
const icons = {
  FolderOpen,
  Plus,
  Search,
  Settings2,
  Prompt,
  Gamepad2,
  Library,
  Box,
  Mountain,
  PanelsTopLeft,
  PersonStanding,
  Sparkles,
  AudioLines,
  Music2,
  X,
  Maximize2,
  Minimize2,
  GripVertical,
  ChevronDown,
  ArrowRight,
  RefreshCw,
  Check,
  Folder,
  Radio,
  Layers,
  ArrowUpRight,
};
const icon = (k, s = 16) =>
  createElement(icons[k], {
    width: s,
    height: s,
    "stroke-width": 1.65,
    "aria-hidden": "true",
  }).outerHTML;
const $ = (s) => document.querySelector(s),
  all = (s) => [...document.querySelectorAll(s)];
const btn = (a, k, title) =>
  `<button data-do="${a}" class="icon" title="${title}" aria-label="${title}">${icon(k)}</button>`;
const views = {
  agents: ["Prompt", "Agents"],
  assets: ["Library", "Créations"],
  game: ["Gamepad2", "Roblox Studio"],
};
const logo = `<img class="logo" src="${logoURL}" alt="">`;
let project = "",
  projects = [],
  page = "home",
  selected = "codex",
  clis = [],
  sessions = [],
  maxId = "",
  side = 0.5,
  stack = 0.5,
  connected = {},
  plugin = "",
  timer,
  toastTimer,
  dispose = () => {},
  generation = 0,
  recent = [],
  activeAsset = null;
const saved = (key) => {
  try {
    return JSON.parse(localStorage.getItem("vf2-" + key));
  } catch {
    return null;
  }
};
const save = (key, v) => localStorage.setItem("vf2-" + key, JSON.stringify(v));
let font = saved("font") || 14;
let installation = {},
  pluginOK = false,
  mcpNote = "",
  diagnosing = false;
$("#app").innerHTML = `<header>
<button class="brand" data-do="home" title="VibeForge · Accueil">${logo} Accueil</button><div class="tabs"></div>${btn("create", "Plus", "Nouveau projet")}
<span class="space"></span><button class="search" data-do="find">${icon("Search", 14)} Aller à… <kbd>Ctrl K</kbd></button>
<button class="sync" data-page="game"><i class="led"></i><span>Détection…</span></button>${btn("settings", "Settings2", "Paramètres")}</header>
<nav class="line" hidden><span id="sessionCount"></span><div class="switch">${Object.entries(
  views,
)
  .filter(([id]) => id !== "game")
  .map(
    ([id, [i, t]]) => `<button data-page="${id}">${icon(i, 15)} ${t}</button>`,
  )
  .join("")}</div>
<button class="add" data-do="add" title="Ctrl Maj N">${icon("Plus", 15)} Ajouter un agent ${icon("ChevronDown", 13)}</button></nav>
<main><section id="agents" hidden><div id="empty"><div class="welcome"><div class="heroicon">${icon("Prompt", 25)}</div><h1></h1><p></p><div id="start"></div></div></div><div id="panes"></div></section><section id="other"></section></main>
<footer><span id="count"></span><span class="space"></span><span id="hint"></span><span class="version"></span></footer><dialog><div class="dialogtitle"><b></b>${btn("dismiss", "X", "Fermer")}</div><div id="dialogbody"></div></dialog><div id="toast" role="status"></div><div class="splash">${logo}VibeForge</div>`;

const modal = $("dialog");
function notice(e) {
  if (modal.open) {
    let line = $("#dialogStatus");
    if (!line) {
      line = document.createElement("p");
      line.id = "dialogStatus";
      line.role = "status";
      $("#dialogbody").append(line);
    }
    line.textContent = String(e?.message || e);
    line.scrollIntoView({ block: "nearest" });
    return;
  }
  clearTimeout(toastTimer);
  $("#toast").textContent = String(e?.message || e);
  $("#toast").classList.add("show");
  toastTimer = setTimeout(() => $("#toast").classList.remove("show"), 4800);
}
function show(title, html) {
  $(".dialogtitle b").textContent = title;
  $("#dialogbody").innerHTML = html;
  if (!modal.open) modal.showModal();
}
const activeFor = (p) =>
  sessions.filter((s) => s.project === p && !s.ended).length;
const keyOf = (p) => p.toLowerCase().replaceAll("/", "\\").replace(/\\+$/, "");
const projectList = () => [...new Set([...recent, ...projects])];
function badge(p) {
  let seed = 0;
  for (const c of basename(p)) seed = (seed * 31 + c.codePointAt(0)) >>> 0;
  const name = basename(p);
  const i = [
    /île|island|terrain|forest|montagne/i,
    /ville|city|rp\b|maison|build/i,
    /cosmo|nuit|horizon|space/i,
    /circuit|course|obby|race/i,
    /rescue|secours|police|héli/i,
  ].findIndex((re) => re.test(name));
  const style = i < 0 ? (seed ^ (seed >>> 16)) >>> 0 : i;
  return `<span class="badge" style="--h:${[160, 26, 252, 205, 340][style % 5]}">${icon(["Mountain", "Box", "Sparkles", "Gamepad2", "Layers"][style % 5], 21)}</span>`;
}
function renderHeader() {
  $("nav").hidden = !project || ["settings", "setup"].includes(page);
  $(".brand").classList.toggle("chosen", page === "home");
  $(".tabs").innerHTML = projects
    .map(
      (p, i) =>
        `<div class="tab ${p === project ? "current" : ""}"><button data-tab="${i}" title="${esc(p)}">${badge(p)}<span>${esc(basename(p))}</span>${activeFor(p) ? '<i class="led"></i>' : ""}</button><button class="icon" data-close="${i}" aria-label="Fermer cet onglet">${icon("X", 12)}</button></div>`,
    )
    .join("");
  $(".tab.current")?.scrollIntoView({ block: "nearest", inline: "nearest" });
  all("[data-page]").forEach((b) =>
    b.classList.toggle("chosen", b.dataset.page === page),
  );
  const active = sessions.filter((s) => !s.ended).length;
  const detected = clis.filter(
    (c) => c.id !== "powershell" && c.installed,
  ).length;
  $("#sessionCount").textContent = activeFor(project)
    ? activeFor(project) + " en cours"
    : basename(project);
  $("#count").innerHTML =
    icon("Prompt", 14) +
    " " +
    (active
      ? active + " / 4 terminaux actifs"
      : detected
        ? detected + " agent" + (detected > 1 ? "s détectés" : " détecté")
        : "Aucun agent détecté");
  $("#hint").textContent =
    page === "game"
      ? "Connexion locale"
      : project
        ? "Ctrl + Maj + N    Nouvel agent"
        : "Ctrl + K    Recherche";
  $(".add").disabled = active >= 4;
  if (page === "home" && $("#cards")) cards();
}
function renderEmpty() {
  $(".welcome h1").textContent = basename(project);
  $(".welcome p").textContent = "Choisis un agent pour travailler sur ton jeu.";
  $("#start").innerHTML =
    `<button class="primary" data-do="launch">${icon("Prompt", 17)} Lancer ${providers[selected]}</button><button class="secondary" data-do="add">Changer d’agent ${icon("ChevronDown", 14)}</button>`;
}
function home() {
  $("#other").innerHTML = `<div class="hub">
    <div class="banner line"><div class="tile">${icon("Box", 22)}</div><div class="copy"><small>Roblox Studio</small><b id="bannerTitle"></b><p id="bannerInfo"></p></div><span class="space"></span><button class="secondary" data-page="game" id="manage"></button></div>
    <div class="line tools"><h1>Projets</h1><span class="space"></span><button data-do="refresh">${icon("RefreshCw", 14)} Actualiser</button><button data-do="open">${icon("FolderOpen")} Ouvrir un dossier</button><button class="primary" data-do="create">${icon("Plus")} Nouveau projet</button></div>
    <div id="cards"></div></div>`;
  cards();
  updateStatus();
}
function cards() {
  $("#cards").innerHTML =
    projectList()
      .map((p, i) => {
        const count = activeFor(p);
        return `<div class="card"><button class="resume" data-recent="${i}" title="${esc(p)}">${badge(p)}<span class="copy"><b>${esc(basename(p))}</b><small class="${count ? "online" : ""}">${count ? count + (count === 1 ? " session active" : " sessions actives") : projects.includes(p) ? "Onglet ouvert" : "Projet local"}</small></span>${icon("ArrowUpRight", 15)}</button>
    <div class="cardfoot"><small title="${esc(p)}">${esc(p)}</small><button class="icon" data-forget="${i}" title="Retirer des projets récents" aria-label="Retirer des projets récents">${icon("X", 13)}</button></div></div>`;
      })
      .join("") ||
    `<div class="blank"><div class="heroicon">${icon("FolderOpen", 27)}</div><h2>Ton premier projet</h2><p>Crée un dossier de travail ou ouvre celui de ton jeu.</p><button class="secondary" data-do="open">${icon("FolderOpen")} Ouvrir un dossier</button></div>`;
}
function closeTab(p, forget = false) {
  if (activeFor(p))
    return notice("Ferme d’abord les terminaux actifs de ce projet.");
  for (const s of sessions.filter((s) => s.project === p)) closeSession(s);
  projects = projects.filter((x) => x !== p);
  if (forget) {
    recent = recent.filter((x) => x !== p);
    save("recent", recent);
  }
  if (project === p) {
    project = "";
    go("home");
  } else renderHeader();
}
function createProject() {
  show(
    "Nouveau projet",
    `<form id="newProject"><label>Nom du projet<input id="name" required maxlength="96" placeholder="Mon jeu Roblox" autocomplete="off"></label>
  <p>Choisis où créer le dossier de travail. Ton jeu dans Roblox Studio reste inchangé.</p>
  <button class="primary">Choisir l’emplacement ${icon("ArrowRight", 15)}</button></form>`,
  );
  $("#name").focus();
  $("#newProject").onsubmit = async (e) => {
    e.preventDefault();
    const name = $("#name").value.trim(),
      button = $("#newProject button");
    if (!name) return notice("Donne un nom à ton projet.");
    button.disabled = true;
    try {
      const parent = await open({
        directory: true,
        multiple: false,
        title: "Emplacement du nouveau projet",
      });
      if (typeof parent !== "string" || !modal.open || !button.isConnected)
        return;
      const path = await invoke("create_project", { parent, name });
      modal.close();
      await switchProject(path);
    } catch (e) {
      notice(e);
    } finally {
      button.disabled = false;
    }
  };
}
async function switchProject(path, fast = false) {
  if (!path) return;
  const p = projectList().find((x) => keyOf(x) === keyOf(path)) || path;
  const before = generation;
  try {
    await invoke("check_project", { project: p });
  } catch (e) {
    notice("Dossier inaccessible · " + e);
    return false;
  }
  if (before !== generation) return false;
  const existing = projects.includes(p);
  if (!existing) projects.push(p);
  project = p;
  recent = [p, ...recent.filter((x) => x !== p)].slice(0, 32);
  save("recent", recent);
  maxId = "";
  activeAsset = null;
  await go(existing || fast ? "agents" : "connect");
  return true;
}
async function choose(fast = false) {
  const p = await open({
    directory: true,
    multiple: false,
    title: "Ouvrir un projet Roblox",
  });
  return typeof p === "string" && (await switchProject(p, fast));
}
function connect() {
  $("#other").innerHTML = `<div class="pair">
    <div class="route"><div>${logo}<small>VibeForge</small></div><div class="wire"><i class="led"></i></div><div><div class="tile">${icon("Box", 24)}</div><small>Roblox Studio</small></div></div>
    <h2>${esc(basename(project))}</h2><p id="pairInfo"></p>
    <div class="progress"><div class="line">${icon("Folder", 14)}<span id="phase"></span><span class="space"></span><small id="steps"></small></div><progress max="3" value="1"></progress></div>
    <button class="primary" id="link"></button><div class="line pairlinks"><button data-do="home">← Retour aux projets</button><button data-page="agents">Continuer sans attendre ${icon("ArrowRight", 13)}</button></div>
  </div>`;
  $("#link").onclick = async ({ currentTarget: b }) => {
    if (connected.connected) return go("agents");
    if (connected.running || !pluginOK) return go("game");
    await toggleServer(b);
  };
  updateStatus();
  poll().catch(notice);
}
async function toggleServer(b) {
  b.disabled = true;
  try {
    connected = await invoke("server", { enabled: !connected.running });
    updateStatus();
  } catch (e) {
    notice(e);
  } finally {
    b.disabled = false;
  }
}
function showState() {
  const { connected: live, running, studio, writes } = connected;
  const name = studio || "Scène";
  const title = live
    ? name + " · " + (writes ? "Modifications autorisées" : "Lecture seule")
    : running
      ? "En attente de la scène"
      : studioOpen
        ? "Studio est ouvert"
        : studioOpen === null
          ? "Détection de Studio indisponible"
          : installation.installed
            ? "Studio est fermé"
            : "Studio non détecté";
  const info = live
    ? "Cette scène est partagée entre tous les projets ouverts."
    : running
      ? "Dans Studio, ouvre Plugins → Sync V2 → Connecter cette scène."
      : !pluginOK
        ? "Vérifie le plugin Sync V2 dans les paramètres."
        : studioOpen
          ? "Active le serveur local pour connecter ta scène."
          : "Tu peux travailler sur les fichiers du projet sans ouvrir Studio.";
  if ($("#bannerTitle")) {
    $("#bannerTitle").textContent = title;
    $("#bannerInfo").textContent = info;
    $("#manage").textContent = running ? "Gérer la connexion" : "Connexion";
    $(".banner").classList.toggle("live", !!live);
  }
  if ($("#pairInfo")) {
    $(".wire").classList.toggle("online", !!live);
    $("#pairInfo").textContent = title + ". " + info;
    $("#phase").textContent = live
      ? "Scène connectée"
      : running
        ? "Serveur local actif"
        : "Dossier de travail prêt";
    $("#link").textContent = live
      ? "Ouvrir les agents"
      : running || !pluginOK
        ? "Gérer la connexion"
        : "Activer le serveur";
    $("#steps").textContent = (live ? 3 : running ? 2 : 1) + " / 3";
    $("progress").value = live ? 3 : running ? 2 : 1;
    $(".pairlinks button:last-child").hidden = !!live;
  }
}

function layout() {
  const grid = $("#panes"),
    list = sessions.filter((x) => x.project === project);
  if (!list.some((x) => x.id === maxId)) maxId = "";
  $("#empty").hidden = !!list.length;
  grid.hidden = !list.length;
  if (!list.length) renderEmpty();
  for (const x of sessions)
    x.el.hidden = x.project !== project || (!!maxId && x.id !== maxId);
  const visible = list.filter((x) => !x.el.hidden);
  grid.dataset.count = visible.length;
  grid.style.setProperty("--split", side * 100 + "%");
  grid.style.setProperty("--row", stack * 100 + "%");
  visible.forEach((s, i) => {
    s.el.style.gridArea =
      visible.length === 3 && i === 0
        ? "1 / 1 / 3 / 2"
        : visible.length === 3
          ? `${i} / 2`
          : `${Math.floor(i / 2) + 1} / ${(i % 2) + 1}`;
    s.el.querySelector(".max").innerHTML = icon(
      maxId ? "Minimize2" : "Maximize2",
      14,
    );
  });
  renderHeader();
  requestAnimationFrame(() => visible.forEach((s) => s.fit.fit()));
}
for (const axis of ["x", "y"]) {
  const bar = document.createElement("div");
  bar.className = "split " + axis;
  $("#panes").append(bar);
  bar.onpointerdown = (e) => {
    bar.setPointerCapture(e.pointerId);
    e.preventDefault();
  };
  bar.onpointermove = (e) => {
    if (!bar.hasPointerCapture(e.pointerId)) return;
    const r = $("#panes").getBoundingClientRect();
    const clamp = (v) => Math.min(0.78, Math.max(0.22, v));
    if (axis === "x") side = clamp((e.clientX - r.left) / r.width);
    else stack = clamp((e.clientY - r.top) / r.height);
    layout();
  };
  bar.ondblclick = () => {
    side = stack = 0.5;
    layout();
  };
}
function agents() {
  show(
    "Ajouter un agent",
    `<div class="choices">${clis.map((c) => `<button data-agent="${c.id}" ${c.installed ? "" : "disabled"}><span class="cli ${c.id}">${icon("Prompt", 17)}</span><b>${providers[c.id]}</b><small>${c.installed ? "Disponible" : "Non détecté"}</small>${icon("ArrowRight", 14)}</button>`).join("")}</div><div class="note">Les CLI utilisent leur propre compte et les permissions du dossier choisi. Pour les détecter, installe-les dans le PATH de Windows.</div><button class="secondary" data-do="settings">${icon("Settings2")} Réglages des agents</button>`,
  );
}
let dragged;
async function launch(agent) {
  if (!project && !(await choose(true))) return;
  if (sessions.filter((x) => !x.ended).length >= 4)
    return notice("Ferme un terminal actif pour en ajouter un autre.");
  if (!clis.find((x) => x.id === agent)?.installed) return agents();
  selected = agent;
  save("agent", agent);
  maxId = "";
  go("agents");
  for (const s of [...sessions])
    if (s.ended && s.project === project) closeSession(s);
  const id = crypto.randomUUID(),
    el = document.createElement("article");
  el.innerHTML = `<div class="panehead" draggable="true">${icon("GripVertical", 15)}<span class="cli ${agent}">${icon("Prompt", 15)}</span><b>${providers[agent]}</b><small class="live">Démarrage…</small><span class="space"></span><button class="icon max" title="Agrandir ou réduire"></button><button class="icon close" title="Fermer le terminal">${icon("X", 15)}</button></div><div class="term"></div>`;
  const term = new Terminal({
    cursorBlink: true,
    scrollback: 3000,
    fontSize: font,
    fontFamily: "Cascadia Mono, Consolas, monospace",
    lineHeight: 1.15,
    theme: {
      background: "#191714",
      foreground: "#e1e6ed",
      cursor: "#86ebbc",
      selectionBackground: "#354d55",
      green: "#81dfb7",
      brightGreen: "#9bfacb",
      blue: "#7baffd",
      brightBlue: "#a2c6ff",
      red: "#f68986",
      yellow: "#ffd19b",
    },
  });
  const fit = new FitAddon();
  term.loadAddon(fit);
  $("#panes").append(el);
  const s = { id, term, fit, el, agent, project, ready: false };
  sessions.push(s);
  term.open(el.querySelector(".term"));
  layout();
  fit.fit();
  s.ro = new ResizeObserver(() => {
    if (!el.hidden && page === "agents" && el.clientWidth > 0) fit.fit();
  });
  s.ro.observe(el.querySelector(".term"));
  term.onResize(({ cols, rows }) => {
    if (s.ready && !s.ended) invoke("resize", { id, cols, rows }).catch(notice);
  });
  // ConPTY may query xterm before the launch promise resolves.
  let pendingInput = "";
  term.onData((data) => {
    if (s.ended) return;
    if (!s.ready) {
      pendingInput += data;
      return;
    }
    invoke("input", { id, data }).catch(notice);
  });
  term.attachCustomKeyEventHandler((e) => {
    if (
      e.type === "keydown" &&
      e.ctrlKey &&
      e.shiftKey &&
      e.code === "KeyC" &&
      term.hasSelection()
    ) {
      navigator.clipboard.writeText(term.getSelection()).catch(notice);
      return false;
    }
    return !(e.ctrlKey && e.shiftKey && e.code === "KeyN");
  });
  const head = el.querySelector(".panehead");
  head.ondragstart = (e) => {
    dragged = s;
    e.dataTransfer.setData("text/plain", id);
  };
  head.ondragend = () => (dragged = null);
  head.ondragover = (e) => e.preventDefault();
  head.ondrop = (e) => {
    e.preventDefault();
    if (!dragged || dragged === s) return;
    const i = sessions.indexOf(s),
      j = sessions.indexOf(dragged);
    [sessions[i], sessions[j]] = [sessions[j], sessions[i]];
    layout();
    dragged = null;
  };
  el.querySelector(".max").onclick = () => {
    maxId = maxId === id ? "" : id;
    layout();
    term.focus();
  };
  el.querySelector(".close").onclick = () => {
    if (s.ended) return closeSession(s);
    show(
      "Fermer ce terminal ?",
      `<p>La session ${providers[agent]} sera arrêtée. Les fichiers déjà enregistrés resteront sur le disque.</p><button id="end" class="primary">Arrêter la session</button>`,
    );
    $("#end").onclick = () => {
      modal.close();
      closeSession(s);
    };
  };
  try {
    await invoke("launch", {
      project: s.project,
      id,
      agent,
      cols: term.cols,
      rows: term.rows,
    });
    if (!sessions.includes(s)) return invoke("kill", { id });
    if (!s.ended) {
      s.ready = true;
      if (pendingInput) {
        invoke("input", { id, data: pendingInput }).catch(notice);
        pendingInput = "";
      }
      el.querySelector(".live").textContent = "Actif";
      fit.fit();
      term.focus();
    }
  } catch (e) {
    closeSession(s);
    notice(e);
  }
}
function closeSession(s) {
  if (!s.ended) invoke("kill", { id: s.id }).catch(notice);
  s.ro.disconnect();
  s.term.dispose();
  s.el.remove();
  sessions = sessions.filter((x) => x !== s);
  layout();
}
let mcpOK = false;
async function detect() {
  [clis, installation] = await Promise.all([
    invoke("detect"),
    invoke("studio_install"),
  ]);
  selected =
    clis.find((x) => x.installed && x.id === saved("agent"))?.id ||
    clis.find((x) => x.installed)?.id ||
    "codex";
  renderHeader();
  if (project) renderEmpty();
}
async function verifyPlugin() {
  try {
    plugin = await invoke("plugin");
    pluginOK = true;
  } catch (e) {
    plugin = String(e);
    pluginOK = false;
  }
  updateStatus();
}
function setup() {
  $("#other").innerHTML = `<div class="setup">
  <div class="stepbar" aria-hidden="true"><i></i><i></i><i></i><i></i></div>
  <small>Configuration de VibeForge</small>
  <div class="heroicon" id="checkIcon"></div><h1 id="checkTitle"></h1>
  <p>La connexion à ta scène reste facultative. Tu pourras l’activer depuis ton projet.</p>
  <div class="checklist" aria-live="polite"></div>
  <div class="line"><button data-do="refresh" class="secondary">${icon("RefreshCw", 14)} Revérifier</button><button class="primary" data-do="done">Continuer ${icon("ArrowRight", 15)}</button></div>
  </div>`;
  paintChecks();
}
function paintChecks() {
  if (!$(".checklist")) return;
  const agents = clis
    .filter((c) => c.installed && c.id !== "powershell")
    .map((c) => providers[c.id]);
  const ready =
    pluginOK && agents.length > 0 && !!(installation.installed || studioOpen);
  const rows = [
    [
      "Roblox Studio",
      studioOpen
        ? "Ouvert"
        : installation.installed
          ? "Installé sur ce PC"
          : "Installation non détectée",
      studioOpen || installation.installed,
    ],
    [
      "Studio MCP",
      mcpNote ||
        (installation.mcp
          ? "Détecté · ouvre Studio pour le tester"
          : "Non trouvé · facultatif"),
      mcpOK,
    ],
    ["Plugin Sync V2", plugin || "Vérification…", pluginOK],
    [
      "Assistants locaux",
      agents.join(", ") || "Aucun CLI détecté dans le PATH",
      agents.length > 0,
    ],
  ];
  $("#checkIcon").innerHTML = icon(
    diagnosing ? "RefreshCw" : ready ? "Check" : "Settings2",
    30,
  );
  $("#checkIcon").classList.toggle("spinning", diagnosing);
  $("#checkTitle").textContent = diagnosing
    ? "Vérification en cours…"
    : ready
      ? "Ton espace est prêt"
      : "Configuration locale";
  $(".checklist").innerHTML = rows
    .map(
      ([t, msg, ok]) =>
        `<div class="line ${ok ? "ok" : ""}">${icon(ok ? "Check" : "Radio", 16)}<div><b>${t}</b><p>${esc(msg)}</p></div></div>`,
    )
    .join("");
  all(".stepbar i").forEach((el, i) =>
    el.classList.toggle("checked", !!rows[i][2]),
  );
  $(".setup [data-do=refresh]").disabled = diagnosing;
}
async function refresh() {
  if (diagnosing) return;
  diagnosing = true;
  mcpNote = "";
  mcpOK = false;
  paintChecks();
  try {
    await Promise.all([detect(), verifyPlugin(), poll()]);
    if (installation.mcp && studioOpen) {
      mcpNote = "Test du serveur local…";
      paintChecks();
      try {
        const count = await invoke("test_studio_mcp");
        mcpOK = count > 0;
        mcpNote = `Serveur opérationnel · ${count} outil${count > 1 ? "s" : ""} annoncé${count > 1 ? "s" : ""}`;
      } catch (e) {
        mcpNote = String(e);
      }
    }
    if (page === "home")
      notice(
        "Détection terminée · " + (pluginOK ? "Sync V2 installé" : plugin),
      );
  } finally {
    diagnosing = false;
    paintChecks();
    updateStatus();
  }
}
function settings(tab = "agents") {
  if (page !== "settings") go("settings");
  $("#other").innerHTML = `<div class="prefs"><aside><h3>Paramètres</h3>
  ${[
    ["agents", "Prompt", "Agents et terminal"],
    ["studio", "Box", "Roblox Studio"],
    ["keys", "Settings2", "Raccourcis"],
  ]
    .map(
      ([id, k, t]) =>
        `<button data-section="${id}" class="${tab === id ? "chosen" : ""}">${icon(k)} ${t}</button>`,
    )
    .join("")}
  <button data-do="return">← Retour</button></aside><div class="options"></div></div>`;
  const out = $(".options");
  if (tab === "studio") {
    out.innerHTML = `<h1>Roblox Studio</h1><p>Le diagnostic MCP vérifie les outils annoncés par Studio. Sync V2 assure la liaison avec tes agents.</p><div class="checks"><div>Installation <span>${installation.installed ? "Détectée" : "Non détectée"}</span></div><div>Studio MCP<span>${esc(mcpNote || (installation.mcp ? "Présent" : "Non détecté"))}</span></div><div>Plugin Sync V2<span>${esc(plugin)}</span></div></div><p>Relance Studio après l’installation du plugin. Autorise la connexion locale dans Studio si nécessaire.</p><div class="line"><button class="secondary" data-do="setup">${icon("RefreshCw", 14)} Diagnostic complet</button><button class="primary" data-page="game">Gérer la connexion</button></div>`;
    return;
  }
  if (tab === "keys") {
    out.innerHTML = `<h1>Raccourcis</h1><div class="checks"><div>Recherche rapide<span>Ctrl + K</span></div><div>Ajouter un agent<span>Ctrl + Maj + N</span></div><div>Copier la sélection du terminal<span>Ctrl + Maj + C</span></div></div>`;
    return;
  }
  out.innerHTML = `<h1>Agents et terminal</h1><p>Les agents utilisent leurs propres comptes et les autorisations du dossier ouvert.</p>
  <label class="control">Taille du texte <input id="font" type="number" min="10" max="22" value="${font}"></label>
  <h3>Assistants locaux</h3><div class="choices">${clis.map((c) => `<div><span class="cli ${c.id}">${icon("Prompt")}</span>${providers[c.id]}<small>${c.installed ? "Détecté" : "Absent"}</small>${["grok", "agy"].includes(c.id) ? `<button data-mcp="${c.id}" ${!project ? "disabled" : ""}>Activer MCP</button>` : ""}</div>`).join("")}</div>
  <p>Codex, Claude Code et OpenCode reçoivent les outils au démarrage. Pour Grok et Antigravity, ouvre un projet puis active MCP ici. Les configurations existantes sont conservées.</p><button class="secondary" data-do="detect">${icon("RefreshCw")} Relancer la détection</button>`;
  $("#font").onchange = (e) => {
    font = Math.min(22, Math.max(10, Number(e.target.value) || 14));
    e.target.value = font;
    save("font", font);
    sessions.forEach((s) => (s.term.options.fontSize = font));
  };
}

function search() {
  show(
    "Recherche rapide",
    `<input id="query" placeholder="Projet ou agent…" autocomplete="off"><div class="choices" id="results"></div>`,
  );
  const query = $("#query"),
    targets = [
      ["Plus", "Nouveau projet", createProject],
      ["FolderOpen", "Ouvrir un dossier", () => choose()],
      ["Settings2", "Paramètres", () => settings()],
      ...Object.entries(views).map(([id, [i, label]]) => [
        i,
        label,
        () => go(id),
      ]),
      ...recent.map((p) => ["Folder", basename(p), () => switchProject(p)]),
      ...clis
        .filter((x) => x.installed)
        .map((c) => ["Prompt", providers[c.id], () => launch(c.id)]),
    ];
  query.oninput = () => {
    const found = targets.filter((t) =>
      t[1].toLowerCase().includes(query.value.toLowerCase()),
    );
    $("#results").innerHTML =
      found
        .map(([i, label]) => `<button>${icon(i)} ${esc(label)}</button>`)
        .join("") || "<p>Aucun résultat</p>";
    all("#results button").forEach(
      (b, i) =>
        (b.onclick = () => {
          modal.close();
          Promise.resolve(found[i][2]()).catch(notice);
        }),
    );
  };
  query.onkeydown = (e) => {
    if (e.key !== "Enter" || e.isComposing) return;
    // Closing a dialog restores focus before the browser handles Enter.
    e.preventDefault();
    if (!e.repeat) $("#results button")?.click();
  };
  query.oninput();
  query.focus();
}
async function go(next) {
  if (!project && next === "agents") next = "home";
  if (!project && next === "assets" && !(await choose(true))) return;
  dispose();
  dispose = () => {};
  generation++;
  page = next;
  renderHeader();
  $("#agents").hidden = page !== "agents";
  $("#other").hidden = page === "agents";
  $("#other").replaceChildren();
  $("#other").scrollTop = 0;
  maxId = "";
  if (page === "home") home();
  else if (page === "setup") setup();
  else if (page === "connect") connect();
  else if (page === "agents") {
    layout();
    sessions.find((s) => !s.el.hidden)?.term.focus();
  } else if (page === "game") game();
  else if (page === "assets") await library();
}
let studioOpen = null,
  checking = false,
  reportPending = false;
function updateStatus() {
  showState();
  const live = connected.connected,
    running = connected.running;
  const label = live
    ? connected.writes
      ? "Studio connecté"
      : "Lecture seule"
    : running
      ? "En attente de Studio"
      : studioOpen
        ? "Studio détecté"
        : "Roblox Studio";
  const sync = $(".sync");
  $(".sync span").textContent = label;
  sync.classList.toggle("online", !!live);
  sync.classList.toggle("waiting", !!running && !live);
  if ($("#server")) {
    $("#server").textContent = running
      ? "Arrêter le serveur"
      : "Activer le serveur";
    $("#server").classList.toggle("primary", !running);
    $("#statusOrb").dataset.state = live
      ? "live"
      : running
        ? "waiting"
        : "idle";
    $("#liveLabel").textContent = live
      ? connected.studio || "Studio connecté"
      : running
        ? "Connecte ta scène"
        : "Roblox Studio";
    $("#liveName").textContent = live
      ? connected.writes
        ? "Les agents peuvent modifier cette scène."
        : "Lecture seule. Autorise les modifications dans le plugin si nécessaire."
      : running
        ? "Dans Studio, ouvre Plugins → Sync V2 puis clique sur « Connecter cette scène »."
        : "Active la connexion locale pour travailler dans la scène ouverte.";
    $("#detected").textContent =
      live || studioOpen
        ? "Ouvert"
        : studioOpen === false
          ? "Non détecté"
          : "Détection indisponible";
    $("#pluginInfo").textContent = plugin || "Vérification…";
    $("#bridge").textContent = live
      ? "Connecté"
      : running
        ? "En attente"
        : "Arrêté";
    $("#actions").hidden = !live;
    all("[data-inspect]").forEach((b) => (b.disabled = reportPending || !live));
    if (!live) $("#report").hidden = true;
  }
  const insert = $("#insert");
  if (insert)
    insert.disabled = !connected.writes || insert.dataset.busy === "true";
}
async function poll() {
  if (checking) return;
  checking = true;
  try {
    const before = connected.connected;
    connected = await invoke("status");
    if (!connected.connected || studioOpen === null)
      studioOpen = await invoke("studio_open").catch(() => null);
    if (!studioOpen && !connected.connected) {
      mcpOK = false;
      mcpNote = "";
    }
    if (before && !connected.connected) notice("Studio déconnecté");
    if (!before && connected.connected)
      notice("Scène connectée · " + connected.studio);
    updateStatus();
  } catch (e) {
    connected = {};
    updateStatus();
    throw e;
  } finally {
    checking = false;
  }
}
function game() {
  $("#other").innerHTML =
    `${!project ? '<button class="backHome" data-do="home">← Accueil</button>' : ""}<div class="game"><div id="statusOrb">${icon("Gamepad2", 32)}</div><h1 id="liveLabel"></h1><p id="liveName"></p>
 <button id="server" class="secondary"></button><div class="checks">
 <div>${icon("Gamepad2")} Roblox Studio <span id="detected"></span></div>
 <div>${icon("Layers")} Plugin Sync V2 <span id="pluginInfo"></span><button class="icon" title="Vérifier le plugin" data-do="repair">${icon("RefreshCw", 14)}</button></div>
 <div>${icon("Radio")} Serveur local <span id="bridge"></span></div>
 </div><div id="actions" class="line"><button class="secondary" data-inspect="inspect_scene">${icon("Layers")} Lire la scène</button><button class="secondary" data-inspect="audit_scene">${icon("Check")} Vérifier les objets</button></div><pre id="report" hidden></pre><p class="caution">Tous les agents ouverts partagent la scène connectée.</p></div>`;
  updateStatus();
  poll().catch(notice);
  $("#server").onclick = ({ currentTarget: b }) => toggleServer(b);
  all("[data-inspect]").forEach(
    (b) =>
      (b.onclick = async () => {
        reportPending = true;
        updateStatus();
        const out = $("#report");
        try {
          const r = await invoke("studio", {
            project,
            action: b.dataset.inspect,
            options: {},
          });
          if (connected.connected) {
            out.hidden = false;
            out.textContent = JSON.stringify(r, null, 2);
          }
        } catch (e) {
          notice(e);
        } finally {
          reportPending = false;
          updateStatus();
        }
      }),
  );
}
async function library() {
  const rev = generation;
  $("#other").innerHTML =
    `<div class="workspace"><aside class="library"><div class="line"><h3>Bibliothèque</h3><span class="space"></span>${btn("reload", "RefreshCw", "Actualiser")}${btn("folder", "FolderOpen", "Afficher les fichiers")}</div><input id="filter" type="search" placeholder="Filtrer les créations"><div id="assetlist"></div></aside><div class="preview grid-bg"><div id="viewer"><div class="center">${icon("Library", 40)}<h2>Créations du projet</h2><p>Les fichiers créés par tes agents apparaîtront ici.</p><button data-page="agents" class="secondary">Retour aux agents</button></div></div><div id="details"></div></div></div>`;
  const items = await invoke("assets", { project });
  if (rev !== generation) return;
  const draw = () => {
    const filtered = items.filter(
      (a) =>
        modes[a.kind] &&
        a.name.toLowerCase().includes($("#filter").value.toLowerCase()),
    );
    $("#assetlist").innerHTML =
      filtered
        .map(
          (a) =>
            `<button data-id="${esc(a.id)}">${icon(modes[a.kind].icon)}<span>${esc(a.name)}</span><small>${modes[a.kind].ext}</small></button>`,
        )
        .join("") || "<p>Aucun fichier</p>";
    all("#assetlist button").forEach(
      (b, i) => (b.onclick = () => preview(filtered[i]).catch(notice)),
    );
  };
  $("#filter").oninput = draw;
  draw();
  const first =
    items.find((a) => a.id === activeAsset?.id) ||
    items.find((a) => modes[a.kind]);
  if (first) await preview(first);
}
async function preview(a) {
  dispose();
  dispose = () => {};
  const rev = ++generation;
  activeAsset = a;
  all("[data-id]").forEach((b) =>
    b.classList.toggle("chosen", b.dataset.id === a.id),
  );
  const el = $("#viewer");
  el.textContent = "Préparation de l’aperçu…";
  const isStudio = ["animation", "2d", "vfx"].includes(a.kind);
  $("#details").innerHTML =
    `<div><b>${esc(a.name)}</b><small>${modes[a.kind].ext} · ${(a.bytes / 1024).toFixed(1)} Ko ${a.payload.triangles ? " · " + Number(a.payload.triangles) + " triangles" : ""}</small></div><span class="space"></span>${isStudio ? '<button id="insert" class="secondary" title="Active les modifications dans Studio pour insérer">Insérer dans Studio</button>' : ""}<button class="secondary" data-do="folder">${icon("FolderOpen")} Fichiers</button>`;
  updateStatus();
  if ($("#insert"))
    $("#insert").onclick = async ({ currentTarget: button }) => {
      button.disabled = true;
      button.dataset.busy = "true";
      try {
        const r = await invoke("studio", {
          project,
          action: "insert_asset",
          options: { id: a.id },
        });
        notice("Créé dans Studio · " + (r.path || r.name));
      } catch (e) {
        notice(e);
      } finally {
        delete button.dataset.busy;
        updateStatus();
      }
    };
  const { render } = await import("./preview.js");
  if (rev !== generation) return;
  const data = await invoke("read_asset", { project, id: a.id });
  if (rev !== generation) return;
  el.replaceChildren();
  const clean = await render(el, a, new Uint8Array(data));
  if (rev !== generation) clean();
  else dispose = clean;
}
document.addEventListener("click", async (e) => {
  const b = e.target.closest("button");
  if (!b || b.disabled) return;
  const d = b.dataset;
  try {
    if (d.page) return await go(d.page);
    if (d.recent !== undefined)
      return await switchProject(projectList()[d.recent]);
    if (d.tab !== undefined) return await switchProject(projects[d.tab]);
    if (d.close !== undefined) return closeTab(projects[d.close]);
    if (d.forget !== undefined) return closeTab(projectList()[d.forget], true);
    if (d.section) return settings(d.section);

    if (d.agent) {
      modal.close();
      return await launch(d.agent);
    }
    if (d.mcp)
      return notice(await invoke("configure", { project, agent: d.mcp }));
    switch (d.do) {
      case "dismiss":
        modal.close();
        break;
      case "launch":
        await launch(selected);
        break;
      case "open":
        await choose();
        break;
      case "add":
        if (!project && !(await choose(true))) break;
        agents();
        break;
      case "home":
        project = "";
        await go("home");
        break;
      case "return":
        await go(project ? "agents" : "home");
        break;
      case "create":
        createProject();
        break;
      case "find":
        search();
        break;
      case "settings":
        modal.close();
        settings();
        break;
      case "setup":
        await go("setup");
        await refresh();
        break;
      case "refresh":
        await refresh();
        break;
      case "done":
        save("configured3", true);
        await go(project ? "agents" : "home");
        break;
      case "detect":
        await detect();
        if (page === "settings") settings();
        break;
      case "repair":
        await verifyPlugin();
        notice(plugin);
        break;
      case "reload":
        await go("assets");
        break;
      case "folder":
        await invoke("folder", { project });
        break;
    }
  } catch (err) {
    notice(err);
  }
});
document.addEventListener("keydown", (e) => {
  if (page === "setup") return;
  if (e.ctrlKey && e.key.toLowerCase() === "k" && !e.target.closest(".term")) {
    e.preventDefault();
    search();
  }
  if (e.ctrlKey && e.shiftKey && e.code === "KeyN") {
    e.preventDefault();
    if (!modal.open && project) $(".add").click();
  }
});
async function boot() {
  try {
    recent = (saved("recent") || []).filter((p) => typeof p === "string" && p);
    await listen("terminal-output", ({ payload }) =>
      sessions
        .find((s) => s.id === payload.id)
        ?.term.write(new Uint8Array(payload.data)),
    );
    await listen("terminal-exit", ({ payload }) => {
      const s = sessions.find((x) => x.id === payload.id);
      if (s) {
        s.ended = true;
        s.el.querySelector(".live").textContent =
          "Terminé · " + (payload.code ?? "");
        renderHeader();
      }
    });
    const env = await invoke("runtime");
    $(".version").textContent = env.version;
    if (env.smoke) {
      await detect();
      await go("home");
      await poll();
      const mounted =
        !!$("#cards") && !!$("#manage") && !!$(".tools [data-do=create]");
      await go("setup");
      const ready =
        mounted &&
        clis.length === 6 &&
        all(".checklist>div").length === 4 &&
        all(".switch button").length === 2;
      await go("home");
      search();
      const enter = new KeyboardEvent("keydown", {
        key: "Enter",
        bubbles: true,
        cancelable: true,
      });
      $("#query").dispatchEvent(enter);
      await invoke("smoke_done", {
        ready: ready && enter.defaultPrevented && !!$("#newProject"),
      });
      return;
    }
    if (!saved("configured3")) {
      await go("setup");
      refresh().catch(notice);
    } else {
      await go("home");
      await Promise.all([detect(), verifyPlugin(), poll()]);
    }
    timer = setInterval(() => {
      if (
        connected.running ||
        (!document.hidden && ["game", "home", "connect"].includes(page))
      )
        poll().catch(notice);
    }, 2300);
  } catch (e) {
    await go("home");
    notice(e);
  } finally {
    setTimeout(() => $(".splash")?.remove(), 450);
  }
}
window.addEventListener("focus", () => {
  if (!checking) poll().catch(notice);
  if (!diagnosing) detect().catch(notice);
});
boot();
