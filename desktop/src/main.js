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
  Boxes,
  Gamepad2,
  Map,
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
import {
  providers,
  modes,
  fields,
  rgb,
  escapeText as esc,
  basename,
} from "./catalog.js";
const icons = {
  FolderOpen,
  Plus,
  Search,
  Settings2,
  Prompt,
  Boxes,
  Gamepad2,
  Map,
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
  map: ["Map", "Carte"],
  atelier: ["Boxes", "Ateliers"],
  assets: ["Library", "Assets"],
  game: ["Gamepad2", "Mon jeu"],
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
  mode = "3d",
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
  `<header><button class="brand" data-do="home">${logo} VibeForge</button><div class="tabs"></div>${btn("open", "Plus", "Ouvrir un autre projet")}<span class="space"></span><button class="search" data-do="find">${icon("Search", 14)} Rechercher <kbd>Ctrl K</kbd></button><button class="sync" data-page="game"><i class="led"></i><span>Studio hors ligne</span></button>${btn("settings", "Settings2", "Paramètres")}</header>
<nav><div class="navleft">${btn("open", "FolderOpen", "Ouvrir un dossier")}<span id="project">Aucun projet</span></div><div class="switch">${Object.entries(
    views,
  )
    .map(
      ([id, [i, t]]) =>
        `<button data-page="${id}">${icon(i, 15)} ${t}</button>`,
    )
    .join(
      "",
    )}</div><div class="right"><button class="add" data-do="add">${icon("Plus")} Ajouter un agent</button></div></nav>
<main><section id="agents"><div id="empty" class="grid-bg"><canvas id="terrain"></canvas><div class="welcome"><div class="symbol">${icon("Prompt", 32)}</div><h1></h1><p></p><div id="start"></div><div id="recent"></div></div></div><div id="panes"></div></section><section id="other" hidden></section></main>
<footer><span id="count"></span><span class="space"></span><span id="hint"></span><span class="version">VibeForge 2</span></footer><dialog><div class="dialogtitle"><b></b>${btn("dismiss", "X", "Fermer")}</div><div id="dialogbody"></div></dialog><div id="toast" role="status"></div><div class="splash">${logo}VibeForge</div>`;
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
function meshBackdrop() {
  const canvas = $("#terrain"),
    w = canvas.clientWidth,
    h = canvas.clientHeight;
  if (!w || !h) return;
  canvas.width = w * 1.5;
  canvas.height = h * 1.5;
  const c = canvas.getContext("2d");
  c.scale(1.5, 1.5);
  const point = (u, v) => {
    const x = (u - 0.5) * (1 + v * 0.85) + 0.5;
    const fall = Math.pow(2 * Math.abs(x - 0.5), 1.6);
    const ridge =
      Math.sin(u * 19 + v * 3) * 0.035 +
      Math.cos(u * 8.1 - v * 4) * 0.045 +
      Math.sin(u * 35 - v * 1.4) * 0.012;
    return [
      w * x,
      h *
        (0.78 + v * 0.36 - fall * (0.22 + ridge * 2) + ridge * (1 - v) * 0.55),
    ];
  };
  for (let j = 0; j < 27; j++) {
    let v = j / 26;
    c.beginPath();
    for (let i = 0; i <= 105; i++) c.lineTo(...point(i / 105, v));
    c.strokeStyle = `rgba(100,211,172,${0.19 - 0.11 * v})`;
    c.stroke();
  }
  for (let i = 0; i <= 105; i++) {
    c.beginPath();
    for (let j = 0; j <= 26; j++) c.lineTo(...point(i / 105, j / 26));
    c.strokeStyle = "rgba(100,211,172,.105)";
    c.stroke();
  }
}
new ResizeObserver(meshBackdrop).observe($("#empty"));
function renderHeader() {
  $(".tabs").innerHTML = projects
    .map(
      (p, i) =>
        `<button data-project="${i}" class="tab ${p === project ? "chosen" : ""}" title="${esc(p)}">${icon("Folder", 14)}<span>${esc(basename(p))}</span></button>`,
    )
    .join("");
  $("#project").textContent = project ? basename(project) : "Aucun projet";
  $("#project").title = project;
  all(".switch button").forEach((b) =>
    b.classList.toggle("chosen", b.dataset.page === page),
  );
  $("#count").innerHTML =
    icon("Prompt", 13) +
    " " +
    sessions.filter((x) => !x.ended).length +
    " / 4 terminaux actifs";
  $("#hint").textContent =
    page === "game"
      ? "Synchronisation locale · une scène à la fois"
      : page === "agents"
        ? "Ctrl + Maj + N   Nouvel agent"
        : "Enregistrement local dans le projet";
  $(".add").disabled = sessions.filter((x) => !x.ended).length >= 4;
}
function renderEmpty() {
  const installed = clis.filter((c) => c.installed && c.id !== "powershell");
  $(".welcome h1").textContent = project
    ? "Lancer un agent"
    : "Ouvrir un projet";
  $(".welcome p").textContent = project
    ? basename(project) +
      "  ·  " +
      (installed.length
        ? installed.length +
          " CLI IA détecté" +
          (installed.length > 1 ? "s" : "")
        : "Aucun CLI IA détecté")
    : "Choisis le dossier de ton jeu pour ouvrir les terminaux et les ateliers.";
  $("#start").innerHTML = project
    ? `<button class="primary" data-do="launch">${icon("Prompt")} Lancer ${providers[selected]}</button><button class="secondary" data-do="add">Choisir un autre agent ${icon("ChevronDown")}</button>`
    : `<button class="primary" data-do="open">${icon("FolderOpen")} Choisir un dossier ${icon("ArrowRight")}</button>`;
  $("#recent").innerHTML = project
    ? ""
    : recent
        .slice(0, 3)
        .map(
          (p, i) =>
            `<button data-recent="${i}" title="${esc(p)}">${icon("Folder", 14)} ${esc(basename(p))} ${icon("ArrowUpRight", 13)}</button>`,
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
    `<input id="query" placeholder="Projet, agent, atelier…" autocomplete="off"><div class="choices" id="results"></div>`,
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
      ...Object.entries(modes).map(([key, v]) => [
        v.icon,
        v.name,
        () => {
          mode = key;
          go(key === "world" ? "map" : "atelier");
        },
      ]),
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
  if (
    !project &&
    ["map", "atelier", "assets"].includes(next) &&
    !(await choose())
  )
    return;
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
  else {
    if (page === "map") mode = "world";
    else if (mode === "world") mode = "3d";
    atelier();
  }
}
function updateStatus() {
  const label = !connected.running
    ? "Serveur arrêté"
    : connected.connected
      ? connected.writes
        ? "Studio connecté"
        : "Lecture seule"
      : "En attente de Studio";
  $(".sync span").textContent = label;
  $(".sync").classList.toggle("online", !!connected.connected);
  if ($("#server")) {
    $("#server").textContent = connected.running
      ? "Arrêter le serveur"
      : "Activer le serveur";
    $("#server").classList.toggle("primary", !connected.running);
    $("#liveLabel").textContent = label;
    $("#liveName").textContent = connected.connected
      ? connected.studio
      : "Aucune scène connectée";
    all("[data-inspect]").forEach((x) => (x.disabled = !connected.connected));
  }
  const insert = $("#insert");
  if (insert)
    insert.disabled = !connected.writes || insert.dataset.busy === "true";
}
async function poll() {
  connected = await invoke("status");
  updateStatus();
}
function game() {
  $("#other").innerHTML =
    `<div class="game"><div class="eyebrow">${icon("Radio")} ROBLOX STUDIO</div><h1>Mon jeu</h1><div class="surface"><div class="row"><div><h3 id="liveLabel"></h3><div id="liveName"></div></div><button id="server" class="secondary"></button></div><div class="row"><div><b>Plugin VibeForge Sync</b><p id="pluginInfo">${esc(plugin)}</p></div><button data-do="repair" class="secondary">${icon("RefreshCw")} Vérifier</button></div>
 <p>Active le serveur, puis ouvre <b>Plugins → Sync V2</b> dans Studio et clique sur <b>Connecter cette scène</b>. Tous les agents ouverts partagent la scène connectée. Autorise les modifications uniquement pour les projets de confiance. Le serveur local s’arrête à la fermeture de VibeForge.</p>
 <div class="line"><button class="secondary" data-inspect="inspect_scene">${icon("Layers")} Lire la scène</button><button class="secondary" data-inspect="audit_scene">${icon("Check")} Vérifier les objets</button></div><pre id="report" hidden></pre></div></div>`;
  updateStatus();
  $("#server").onclick = async () => {
    try {
      connected = await invoke("server", { enabled: !connected.running });
      updateStatus();
    } catch (e) {
      notice(e);
    }
  };
  all("[data-inspect]").forEach(
    (b) =>
      (b.onclick = async () => {
        b.disabled = true;
        try {
          const r = await invoke("studio", {
            project,
            action: b.dataset.inspect,
            options: {},
          });
          $("#report").hidden = false;
          $("#report").textContent = JSON.stringify(r, null, 2);
        } catch (e) {
          notice(e);
        } finally {
          b.disabled = false;
        }
      }),
  );
}
function field(name) {
  if (name === "color")
    return '<label class="control">Couleur<input name="color" type="color" value="#81d9b6"></label>';
  if (name === "rig")
    return '<label class="control">Rig<select name="rig"><option>R15</option><option>R6</option></select></label>';
  let [label, value, min, max, step] = fields[name];
  if (mode === "world" && ["width", "depth"].includes(name)) value = 72;
  if (name === "duration" && mode === "music") {
    value = 8;
    max = 24;
  }
  if (name === "duration" && mode === "sfx") {
    value = 1;
    min = 0.1;
    max = 24;
  }
  return `<label class="control">${label}<input required type="number" name="${name}" min="${min}" max="${max}" step="${step}" value="${value}"></label>`;
}
function atelier() {
  const m = modes[mode];
  $("#other").innerHTML = `<div class="workspace"><aside>${
    page === "map"
      ? ""
      : `<div class="engines">${Object.entries(modes)
          .filter(([k]) => k !== "world")
          .map(
            ([k, v]) =>
              `<button data-mode="${k}" class="${k === mode ? "chosen" : ""}">${icon(v.icon)} ${v.name}</button>`,
          )
          .join("")}</div>`
  }
 <form id="create"><h3>${m.name}</h3><label>Nom<input name="name" maxlength="60" placeholder="${m.name}"></label>
 <label>Modèle<select name="preset">${Object.entries(m.presets)
   .map(([k, v]) => `<option value="${k}">${v}</option>`)
   .join(
     "",
   )}</select></label>${m.fields.map(field).join("")}<button class="primary" type="submit">${icon("Plus")} Créer dans Assets</button></form></aside>
 <div class="preview grid-bg"><div id="viewer"><div class="center">${icon(m.icon, 46)}<h2>${m.name}</h2><p>Choisis les paramètres pour créer ton fichier ${m.ext}.</p></div></div><div id="details"></div></div></div>`;
  const form = $("#create");
  form.onchange = () => {
    if (mode === "3d") {
      const preset = form.elements.preset.value;
      form.elements.floors.parentElement.hidden = preset !== "building";
      form.elements.floors.disabled = preset !== "building";
    }
  };
  form.onsubmit = async (e) => {
    e.preventDefault();
    const button = form.querySelector("button");
    const rev = generation;
    button.disabled = true;
    try {
      const options = {};
      for (const [k, v] of new FormData(form)) {
        if (k === "color") options.color = rgb(v);
        else if (k in fields) options[k] = Number(v);
        else if (v) options[k] = v;
      }
      const a = await invoke("generate", { project, kind: mode, options });
      if (rev === generation) {
        notice("Création enregistrée dans Assets");
        await preview(a);
      }
    } catch (e) {
      notice(e);
    } finally {
      button.disabled = false;
    }
  };
}
async function library() {
  const rev = generation;
  $("#other").innerHTML =
    `<div class="workspace"><aside class="library"><div class="line"><h3>Bibliothèque</h3><span class="space"></span>${btn("reload", "RefreshCw", "Actualiser")}${btn("folder", "FolderOpen", "Afficher les fichiers")}</div><input id="filter" type="search" placeholder="Filtrer les créations"><div id="assetlist"></div></aside><div class="preview grid-bg"><div id="viewer"><div class="center">${icon("Library", 40)}<h2>Assets du projet</h2><p>Les créations de tes agents et des ateliers apparaissent ici.</p><button data-page="atelier" class="secondary">Ouvrir les ateliers</button></div></div><div id="details"></div></div></div>`;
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
  const clean = await render(
    el,
    a,
    Uint8Array.from(atob(data), (c) => c.charCodeAt(0)),
  );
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
    if (d.project !== undefined) return switchProject(projects[d.project]);
    if (d.agent) {
      modal.close();
      return await launch(d.agent);
    }
    if (d.mode) {
      mode = d.mode;
      return await go("atelier");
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
          all(".switch button").length === 5,
      });
      return;
    }
    try {
      plugin = await invoke("plugin");
    } catch (e) {
      plugin = String(e);
      notice(e);
    }
    timer = setInterval(() => {
      if (connected.running) poll().catch(notice);
    }, 1500);
  } catch (e) {
    notice(e);
    renderEmpty();
  } finally {
    setTimeout(() => $(".splash")?.remove(), 450);
  }
}
boot();
