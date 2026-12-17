import { landscape } from "./horizon.js";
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
  page = "agents",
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
$("#app").innerHTML =
  `<header><button class="brand" data-do="home" title="Accueil">${logo} VibeForge</button>
 <div class="projectnav"><button data-do="projects" id="projectMenu">${icon("Folder", 15)}<span id="project"></span>${icon("ChevronDown", 13)}</button></div>
 <div class="switch">${Object.entries(views)
   .filter(([id]) => id !== "game")
   .map(
     ([id, [i, t]]) => `<button data-page="${id}">${icon(i, 15)} ${t}</button>`,
   )
   .join("")}</div>
 <span class="space"></span><button class="search icon" data-do="find" title="Recherche rapide · Ctrl K">${icon("Search", 16)}</button><button class="sync" data-page="game"><i class="led"></i><span>Détection…</span></button>${btn("settings", "Settings2", "Réglages")}<button class="add" data-do="add" title="Ajouter un agent · Ctrl Maj N">${icon("Plus")} Agent</button></header>
<main><section id="agents"><div id="empty"><canvas id="terrain" aria-hidden="true"></canvas><div class="welcome"><h1></h1><p></p><div id="start"></div><div id="recent"></div></div></div><div id="panes"></div></section><section id="other" hidden></section></main>
<footer><span id="count"></span><span class="space"></span><span id="hint"></span><span class="version">2.0 alpha 2</span></footer><dialog><div class="dialogtitle"><b></b>${btn("dismiss", "X", "Fermer")}</div><div id="dialogbody"></div></dialog><div id="toast" role="status"></div><div class="splash">${logo}VibeForge</div>`;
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
const canvas = $("#terrain");
let sceneFrame;
new ResizeObserver(() => {
  cancelAnimationFrame(sceneFrame);
  sceneFrame = requestAnimationFrame(() => landscape(canvas));
}).observe(canvas);
function projectMenu() {
  const list = [...new Set([...projects, ...recent])];
  show(
    "Projets",
    `<div class="choices">${list.map((p, i) => `<button data-project="${i}" title="${esc(p)}">${icon("Folder")} ${esc(basename(p))} <small>${sessions.filter((s) => s.project === p && !s.ended).length || ""}</small> ${p === project ? icon("Check") : ""}</button>`).join("")}</div><button id="newFolder" class="secondary">${icon("FolderOpen")} Ouvrir un autre dossier</button>`,
  );
  $("#newFolder").onclick = () => {
    modal.close();
    choose().catch(notice);
  };
  all("[data-project]").forEach(
    (b, i) =>
      (b.onclick = () => {
        modal.close();
        switchProject(list[i]);
      }),
  );
}
function renderHeader() {
  $("#app").classList.toggle("landing", !project && page === "agents");
  $(".projectnav").hidden = !project;
  $(".switch").hidden = !project;
  $(".add").hidden = !project;
  $("#project").textContent = basename(project);
  $("#project").title = project;
  all("[data-page]").forEach((b) =>
    b.classList.toggle("chosen", b.dataset.page === page),
  );
  const active = sessions.filter((s) => !s.ended).length;
  const detected = clis.filter(
    (c) => c.id !== "powershell" && c.installed,
  ).length;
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
}
function renderEmpty() {
  $(".welcome h1").textContent = project
    ? basename(project)
    : "Bienvenue sur VibeForge";
  $(".welcome p").textContent = project
    ? "Choisis un agent pour travailler sur ton jeu."
    : "Ouvre le dossier de ton jeu Roblox pour commencer.";
  $("#start").innerHTML = project
    ? `<button class="primary" data-do="launch">${icon("Prompt", 18)} Lancer ${providers[selected]}</button><button class="secondary" data-do="add">Changer d’agent ${icon("ChevronDown", 14)}</button>`
    : `<button class="primary" data-do="open">${icon("FolderOpen", 18)} Ouvrir un projet ${icon("ArrowRight", 16)}</button>`;
  $("#recent").innerHTML = project
    ? ""
    : recent
        .slice(0, 3)
        .map(
          (p, i) =>
            `<button data-recent="${i}" title="${esc(p)}">${icon("Folder", 14)} <span>${esc(basename(p))}</span> ${icon("ArrowUpRight", 13)}</button>`,
        )
        .join("");
}
function switchProject(p) {
  if (!p) return;
  if (!projects.includes(p)) projects.push(p);
  project = p;
  recent = [p, ...recent.filter((x) => x !== p)].slice(0, 8);
  save("recent", recent);
  maxId = "";
  activeAsset = null;
  go("agents");
}
async function choose() {
  const p = await open({
    directory: true,
    multiple: false,
    title: "Ouvrir un projet Roblox",
  });
  if (typeof p === "string") switchProject(p);
  return !!p;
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
  if (!project && !(await choose())) return;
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
      background: "#0e1218",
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
function settings() {
  show(
    "Réglages",
    `<label class="control">Taille du terminal <input id="font" type="number" min="10" max="22" value="${font}"></label>
 <h3>Assistants locaux</h3><div class="choices">${clis.map((c) => `<div><span class="cli ${c.id}">${icon("Prompt")}</span>${providers[c.id]}<small>${c.installed ? "Détecté" : "Absent"}</small>${["grok", "agy"].includes(c.id) ? `<button data-mcp="${c.id}" ${!project ? "disabled" : ""}>Activer MCP</button>` : ""}</div>`).join("")}</div>
 <p>Les outils sont fournis au démarrage de Codex, Claude Code et OpenCode. Pour Grok ou Antigravity, « Activer MCP » crée une configuration dans le projet ouvert. Les fichiers existants sont préservés.</p><button class="secondary" data-do="detect">${icon("RefreshCw")} Relancer la détection</button>`,
  );
  $("#font").onchange = (e) => {
    font = Math.min(22, Math.max(10, Number(e.target.value) || 14));
    e.target.value = font;
    save("font", font);
    sessions.forEach((s) => (s.term.options.fontSize = font));
    layout();
  };
}
function search() {
  show(
    "Recherche rapide",
    `<input id="query" placeholder="Projet ou agent…" autocomplete="off"><div class="choices" id="results"></div>`,
  );
  const query = $("#query"),
    targets = [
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
          found[i][2]();
        }),
    );
  };
  query.onkeydown = (e) => {
    if (e.key === "Enter") $("#results button")?.click();
  };
  query.oninput();
  query.focus();
}
async function go(next) {
  if (!project && next === "assets" && !(await choose())) return;
  dispose();
  dispose = () => {};
  generation++;
  page = next;
  renderHeader();
  $("#agents").hidden = page !== "agents";
  $("#other").hidden = page === "agents";
  $("#other").replaceChildren();
  maxId = "";
  if (page === "agents") layout();
  else if (page === "game") game();
  else if (page === "assets") await library();
}
let studioOpen = null,
  checking = false,
  reportPending = false;
function updateStatus() {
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
    if (page === "game" || studioOpen === null || !connected.running)
      studioOpen = await invoke("studio_open").catch(() => null);
    if (before && !connected.connected) notice("Studio déconnecté");
    if (!before && connected.connected)
      notice("Scène connectée · " + connected.studio);
    updateStatus();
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
  $("#server").onclick = async ({ currentTarget: b }) => {
    b.disabled = true;
    try {
      connected = await invoke("server", { enabled: !connected.running });
      updateStatus();
    } catch (e) {
      notice(e);
    } finally {
      b.disabled = false;
    }
  };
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
    if (d.recent !== undefined) return switchProject(recent[d.recent]);
    if (d.do === "projects") return projectMenu();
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
        if (!project && !(await choose())) break;
        agents();
        break;
      case "home":
        project = "";
        await go("agents");
        break;
      case "find":
        search();
        break;
      case "settings":
        settings();
        break;
      case "detect":
        clis = await invoke("detect");
        if (
          !clis.some((c) => c.id === selected && c.installed) ||
          (selected === "powershell" && !saved("agent"))
        )
          selected = clis.find((c) => c.installed)?.id || "powershell";
        settings();
        renderEmpty();
        break;
      case "repair":
        plugin = await invoke("plugin");
        if ($("#pluginInfo")) $("#pluginInfo").textContent = plugin;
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
  if (e.ctrlKey && e.key.toLowerCase() === "k" && !e.target.closest(".term")) {
    e.preventDefault();
    search();
  }
  if (e.ctrlKey && e.shiftKey && e.code === "KeyN") {
    e.preventDefault();
    if (!modal.open) $(".add").click();
  }
});
async function boot() {
  try {
    recent = saved("recent") || [];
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
    clis = await invoke("detect");
    selected =
      clis.find((x) => x.installed && x.id === saved("agent"))?.id ||
      clis.find((x) => x.installed)?.id ||
      "codex";
    await go("agents");
    await poll();
    if (env.smoke) {
      await invoke("smoke_done", {
        ready:
          clis.length === 6 &&
          !!$("#start button") &&
          all(".switch button").length === 2,
      });
      return;
    }
    try {
      plugin = await invoke("plugin");
    } catch (e) {
      plugin = String(e);
      notice(e);
    }
    updateStatus();
    timer = setInterval(() => {
      if (connected.running || page === "game") poll().catch(notice);
    }, 1500);
  } catch (e) {
    notice(e);
    renderEmpty();
  } finally {
    setTimeout(() => $(".splash")?.remove(), 450);
  }
}
window.addEventListener("focus", () => {
  studioOpen = null;
  if (!checking) poll().catch(notice);
  invoke("detect")
    .then((next) => {
      clis = next;
      renderHeader();
    })
    .catch(notice);
});
boot();
