import {
  configure,
  permissionCards,
  readActions,
  validActions,
  permissionNote,
  automaticNote,
} from "./onboarding.js";
import { outputText, geometryText } from "./review.js";
import { updates } from "./updates.js";
import { compile, timelines } from "./versions.js";
import { voice } from "./voice.js";
import { art, coverKey } from "./covers.js";
import logoURL from "../src-tauri/icons/icon.png";
import "./style.css";
import "./orbit.css";
import { sky } from "./constellation.js";
import "./indigo.css";
import "./home.css";
import "./qwen.css";
import { openLocal } from "./qwen.js";
let localChat;
import { batchView } from "./batch.js";
import { sceneName, studioLabel, homeList, openedLabel } from "./home.js";
import { Pause, Play } from "lucide";
import "@xterm/xterm/css/xterm.css";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  createElement,
  History,
  Users,
  Mic,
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
  Ellipsis,
  UserRound,
  List,
  LayoutGrid,
  Pin,
} from "lucide";
import { providers, modes, escapeText as esc, basename } from "./catalog.js";
const icons = {
  Pause,
  Play,
  History,
  Users,
  Mic,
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
  Ellipsis,
  UserRound,
  List,
  LayoutGrid,
  Pin,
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
  qwen: ["Sparkles", "IA locale"],
  assets: ["Library", "Créations"],
  versions: ["History", "Versions"],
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
const selectedActions = () => validActions(saved("autoActions18"));
// A separate opt-in. Existing custom grants never escalate during updates.
const fullEnabled = () =>
  saved("studioAll20") === true && saved("autonomous") === true;
const autoEnabled = () =>
  fullEnabled() ||
  (saved("autonomous") === true && selectedActions().length > 0);
const lowMotion = () =>
  saved("still") === true ||
  matchMedia("(prefers-reduced-motion: reduce)").matches;
const setMotion = () =>
  document.documentElement.classList.toggle("quiet", lowMotion());
setMotion();
matchMedia("(prefers-reduced-motion: reduce)").addEventListener(
  "change",
  setMotion,
);
let font = saved("font") || 14;
let installation = {},
  pluginOK = false,
  mcpNote = "",
  diagnosing = false;
$("#app").innerHTML = `<header>
<button class="brand" data-do="home" title="VibeForge · Accueil">${logo} VibeForge</button><div class="tabs"></div>${btn("create", "Plus", "Nouveau projet")}
<span class="space"></span><button class="search" data-do="find">${icon("Search", 14)} Aller à… <kbd>Ctrl K</kbd></button>
<button id="autoBadge" hidden title="Désactiver l’autonomie et revenir aux validations manuelles" data-do="manual">${icon("Sparkles", 14)} IA auto · Arrêter</button><button id="manage" class="sync" data-page="game"><i class="led"></i><span>Détection…</span></button>${btn("settings", "Settings2", "Paramètres")}<button class="account" id="account" data-do="account"></button></header>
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
<footer><span id="count"></span><span class="space"></span><span id="hint"></span><button id="updates" data-section="updates" hidden></button><button class="version" data-section="updates" title="Mises à jour"></button></footer><dialog><div class="dialogtitle"><b></b>${btn("dismiss", "X", "Fermer")}</div><div id="dialogbody"></div></dialog><div id="toast" role="status"></div><div class="splash">${logo}VibeForge</div>`;

$(".switch [data-page=qwen]").title="Installer et démarrer Qwen automatiquement · jusqu’à 1,14 Go au premier lancement";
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
const updater = updates({
  invoke,
  listen,
  saved,
  save,
  show,
  modal,
  notice,
  active: () => sessions.some((s) => !s.ended),
});
const vault = timelines({
  invoke,
  open,
  saved,
  save,
  show,
  modal,
  notice,
  icon,
  active: () => project,
  status: () => connected,
  blocked: () =>
    configuring || modal.open || approval.open || !!connected.pending,
});
let lastWorkspace = "";
async function bindWorkspace(path = project, force = false) {
  if (!connected.running) {
    lastWorkspace = "";
    return;
  }
  const session = connected.session || "";
  const live = path ? vault.live(path, session) : "off";
  const key = JSON.stringify([path, session, live]);
  if (!force && lastWorkspace === key) return;
  await invoke("workspace", { project: path, session, live });
  lastWorkspace = key;
}
const activeFor = (p) =>
  sessions.filter((s) => s.project === p && !s.ended).length;
const keyOf = (p) => p.toLowerCase().replaceAll("/", "\\").replace(/\\+$/, "");
const prefs = saved("covers") || {};
const pins = new Set(saved("pins") || []);
let opened = saved("opened19") || {};
let compact = !!saved("compact");
const projectList = () =>
  [...new Set([...recent, ...projects])].sort(
    (a, b) => Number(pins.has(b)) - Number(pins.has(a)),
  );
function badge(p) {
  const key = prefs[p] || coverKey(basename(p));
  return `<img class="badge" alt="" src="${art[key][2]}">`;
}
function personalize(p) {
  const key = prefs[p] || coverKey(basename(p));
  show(
    "Personnaliser le projet",
    `<div class="identity line">${badge(p)}<div class="copy"><b>${esc(basename(p))}</b><p>${esc(p)}</p></div></div>
 <h3>Icône du projet</h3><div class="swatches">${Object.entries(art)
   .map(
     ([id, [label, , src]]) =>
       `<button data-art="${id}" aria-label="${label}" title="${label}" aria-pressed="${key === id}"><img class="badge" src="${src}" alt=""></button>`,
   )
   .join("")}</div>
 <div class="choices"><button id="pin">${icon("Pin")} ${pins.has(p) ? "Désépingler" : "Épingler en premier"}</button><button id="forget">${icon("X")} Retirer de l’accueil</button></div>`,
  );
  all("[data-art]").forEach(
    (b) =>
      (b.onclick = () => {
        prefs[p] = b.dataset.art;
        save("covers", prefs);
        modal.close();
        renderHeader();
      }),
  );
  $("#pin").onclick = () => {
    if (pins.has(p)) pins.delete(p);
    else pins.add(p);
    save("pins", [...pins]);
    modal.close();
    renderHeader();
  };
  $("#forget").onclick = () => {
    modal.close();
    closeTab(p, true);
  };
}
let profile = null,
  hasClient = false,
  pairing = false,
  expiry = 0,
  attempt = 0;
function avatar() {
  const fallback = profile
    ? esc(Array.from(profile.display)[0])
    : icon("UserRound", 16);
  const src = profile?.avatar;
  return `<span class="avatar">${fallback}${src && /^https:\/\/[a-z0-9.-]+\.rbxcdn\.com\//i.test(src) ? `<img referrerpolicy="no-referrer" alt="" src="${esc(src)}">` : ""}</span>`;
}
function profileBadge() {
  const button = $("#account");
  button.innerHTML =
    avatar() + `<span>${profile ? esc(profile.display) : "Connexion"}</span>`;
  button.title = profile ? "@" + profile.username : "Compte Roblox";
}
document.addEventListener(
  "error",
  (e) => {
    if (e.target.matches?.(".avatar img")) e.target.remove();
  },
  true,
);
function account() {
  if (profile) {
    const rights =
      profile.source === "web"
        ? ["Profil", profile.read && "Lecture", profile.upload && "Import"]
            .filter(Boolean)
            .join(" · ")
        : "Profil via Studio";
    show(
      "Compte Roblox",
      `<div class="identity line">${avatar()}<div><b>${esc(profile.display)}</b><p>@${esc(profile.username)} · ${esc(profile.id)}</p></div></div>
 <div class="checks"><div>Accès<span>${rights}</span></div><div>Serveur local<span>${connected.running ? "Actif" : "Arrêté"}</span></div></div>
 <p>${profile.source === "studio" ? "Pour autoriser tes agents à lire tes expériences ou à importer des fichiers, connecte-toi par navigateur." : "Chaque requête Open Cloud nécessite ta confirmation. Active le serveur local pour que les agents puissent envoyer une demande."}</p>
 <div class="line"><button class="secondary" data-do="logout">Déconnecter</button><button class="primary" data-do="auth">Gérer les accès</button></div><button data-do="bridge">${icon("Radio")} Serveur et scène</button>`,
    );
  } else auth();
}
function auth() {
  show(
    "Compte Roblox",
    `<div class="accountIntro"><div class="heroicon">${icon("UserRound", 25)}</div><h2>Connecter Roblox</h2><p>Choisis les droits de ton agent. Tu confirmeras chaque demande dans VibeForge.</p></div>
 <div class="rights">
 <label><input id="allowRead" type="checkbox" ${profile?.read ? "checked" : ""}><span>Lire les expériences et les créations<small>Consulter leurs informations par identifiant.</small></span></label>
 <label><input id="allowUpload" type="checkbox" ${profile?.upload ? "checked" : ""}><span>Importer des créations<small>Modèles GLB, images PNG ou JPEG et sons WAV.</small></span></label></div>
 ${hasClient ? "" : `<details class="config"><summary>Configurer la connexion web</summary><label>Client ID public de VibeForge<input id="client" inputmode="numeric" maxlength="40" placeholder="Identifiant de l’application OAuth" value="${esc(saved("client") || "")}"></label><p>Utilise uniquement le Client ID de ton application Roblox, jamais son secret. Redirection à enregistrer</p><code>http://localhost:49175/oauth/callback</code></details><small id="clientHint">Le Client ID de VibeForge est nécessaire pour le navigateur.</small>`}
 <button id="webLink" data-do="web" class="primary wide">Continuer avec Roblox ${icon("ArrowUpRight", 15)}</button>
 <button data-do="link" class="wide secondary">Associer via Studio · profil seul</button>`,
  );
  const validate = () =>
    ($("#webLink").disabled =
      !hasClient && !/^\d{1,40}$/.test($("#client").value.trim()));
  if ($("#client")) $("#client").oninput = validate;
  validate();
}
async function logout() {
  ++attempt;
  clearTimeout(expiry);
  profile = null;
  profileBadge();
  pairing = false;
  await invoke("cancel_profile");
}
async function linkProfile(web) {
  if (pairing) return;
  const clientId = web ? $("#client")?.value.trim() || "" : "";
  const read = web && $("#allowRead").checked,
    upload = web && $("#allowUpload").checked;
  if (clientId) save("client", clientId);
  const ticket = ++attempt;
  pairing = true;
  clearTimeout(expiry);
  profile = null;
  profileBadge();
  show(
    "Compte Roblox",
    `<div id="pairing" class="accountIntro"><div class="heroicon spinning">${icon("RefreshCw", 22)}</div><h2>${web ? "Autorisation en attente" : "Associer via Studio"}</h2><p>${web ? "Vérifie le nom de l’application et les accès sur le site officiel de Roblox." : "Dans Roblox Studio, ouvre une scène, puis choisis Plugins → VibeForge → Lier mon profil. Autorise la requête locale si Studio te le demande."}</p><p>${web ? "Reviens ici après la connexion." : "Relance Studio si le bouton manque. Seuls ton identifiant, ton pseudo et ton avatar seront utilisés."}</p><button class="secondary wide" data-do="dismiss">Annuler</button></div>`,
  );
  try {
    const next = await invoke("link_profile", { web, clientId, read, upload });
    if (ticket !== attempt || !modal.open) return;
    profile = next;
    if (next.lifetime)
      expiry = setTimeout(() => {
        logout().catch(notice);
        notice("Session Roblox expirée. Reconnecte-toi.");
      }, next.lifetime * 1000);
    profileBadge();
    account();
  } catch (e) {
    if (ticket === attempt && modal.open) {
      auth();
      notice(e);
    }
  } finally {
    if (ticket === attempt) pairing = false;
  }
}
modal.addEventListener("close", () => {
  if (pairing && !modal.open) logout().catch(notice);
});
const approval = document.createElement("dialog");
approval.id = "approval";
document.body.append(approval);
let requestId = "",
  answered = "";
function selectionPreview(changes) {
  function describe(value) {
    return Array.isArray(value)
      ? value.map((n) => Number(Number(n).toFixed(4))).join(", ")
      : String(value);
  }
  return (
    '<section class="selectionPreview">' +
    changes
      .map((c) => {
        const rows = [
          ["Position", c.position],
          ["Taille", c.size],
          ["Couleur", c.color],
        ]
          .filter(
            ([, values]) =>
              JSON.stringify(values[0]) !== JSON.stringify(values[1]),
          )
          .map(
            ([label, values]) =>
              `<div>${label} · ${esc(describe(values[0]))} → <b>${esc(describe(values[1]))}</b></div>`,
          );
        if (c.yaw)
          rows.push(
            `<div>Rotation locale Y · <b>${esc(String(c.yaw))}°</b></div>`,
          );
        return `<article><strong>${esc(c.path)}</strong> <small>n° ${esc(c.id.split("/").pop())}</small>${rows.join("") || "<div>Valeurs inchangées à l’affichage</div>"}</article>`;
      })
      .join("") +
    "</section>"
  );
}
function confirmPending() {
  const p = connected.pending;
  if (!p || answered === p.id) {
    if (approval.open) approval.close();
    requestId = "";
    if (!p) answered = "";
    return;
  }
  if (requestId === p.id || modal.open || configuring) return;
  requestId = p.id;
  const d = p.details,
    native = d.action === "native",
    logs = native && d.title === "studio_output",
    studio = d.action === "studio" || native,
    selectionEdit = d.action === "studio" && d.title === "edit_selection",
    code = d.action === "studio" && d.title === "sync_script",
    reading = d.action === "read";
  const label = selectionEdit
    ? "Modifier la sélection épinglée ?"
    : logs
      ? "Partager les erreurs de Studio ?"
      : native
        ? d.title === "playtest"
          ? "Autoriser ce scénario de test ?"
          : "Autoriser cet outil Studio ?"
        : code
          ? "Synchroniser ce fichier ?"
          : studio
            ? "Modifier cette scène ?"
            : reading
              ? "Autoriser la lecture ?"
              : "Envoyer sur Roblox ?";
  const details = selectionEdit
    ? selectionPreview(d.args.changes)
    : code
      ? `<p>${esc(d.args.projectName)} · ${esc(d.args.path)}</p><pre>${esc(d.args.source)}</pre>`
      : studio
        ? `<details><summary>Voir les paramètres</summary><pre>${esc(JSON.stringify(d.args, null, 2))}</pre></details>`
        : `<p class="filePath">${esc(d.path)}</p>`;
  approval.innerHTML = `<h2>${label}</h2><p>${studio ? "Scène" : "Compte"} · <b>${esc(d.target)}</b></p><strong dir="auto">${selectionEdit ? "Aperçu en studs" : esc({ place_import: "Placer une création importée", link_assets: "Associer des éléments à la cible épinglée" }[d.title] || d.title)}</strong>${d.bytes ? `<p>${esc(d.kind)} · ${(d.bytes / 1024).toFixed(1)} Ko</p>` : ""}${details}<p>${logs ? "L’agent recevra les erreurs et avertissements de cette connexion. Ils peuvent contenir des informations privées." : native ? (d.title === "playtest" ? (d.outputScene ? `Le test lira aussi les nouvelles erreurs et alertes de VibeForge dans « ${esc(d.outputScene)} ». Vérifie que c’est la même scène. ` : "") + "Ce test peut simuler les commandes indiquées. Il lit aussi la console. L’agent recevra les résultats et les captures demandées. Vérifie la scène et les étapes." : "L’outil pourra modifier le jeu ou transmettre son résultat à l’agent. Les générations peuvent consommer ton quota.") : code ? "Les scripts client et serveur pourront s’exécuter pendant la prochaine partie." : selectionEdit ? "Seules ces pièces seront modifiées. Toute différence avec l’aperçu annule la demande." : studio ? (d.title === "link_assets" && d.args.kind !== "poster" ? "Cette liaison ajoute un script serveur à la cible épinglée. Vérifie les paramètres avant validation." : "Cette action modifiera la scène ouverte dans Studio.") : reading ? "L’agent recevra les informations renvoyées par Roblox." : "Le fichier sera envoyé sur le compte indiqué. Les limites et la modération Roblox s’appliquent."}</p><div class="line"><button autofocus class="secondary" id="deny">Refuser</button><button class="primary" id="accept">${native ? "Autoriser" : reading ? "Lire" : studio ? "Modifier" : "Envoyer"} une fois</button></div>`;
  if (d.remember === true && native) {
    $("#accept").parentElement.insertAdjacentHTML(
      "beforebegin",
      `<p>Seules les catégories cochées dans tes réglages seront automatiques pour cette fenêtre jusqu’à la déconnexion. Les générations restent à confirmer.</p><button class="secondary" id="trust">Autoriser cette fenêtre pour la session</button>`,
    );
  }
  const answer = async (allow, remember = false) => {
    if (requestId !== p.id) return;
    answered = p.id;
    requestId = "";
    approval.close();
    try {
      if (remember) await invoke("trust_window", { id: p.id });
      else await invoke("answer_request", { id: p.id, allow });
    } catch (e) {
      notice(e);
    }
  };
  if ($("#trust")) $("#trust").onclick = () => answer(true, true);
  $("#deny").onclick = () => answer(false);
  $("#accept").onclick = () => answer(true);
  approval.oncancel = (e) => {
    e.preventDefault();
    answer(false);
  };
  approval.showModal();
}

function renderHeader() {
  document.body.dataset.page = page;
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
    `<button class="primary" data-do="launch">${icon("Prompt", 17)} Lancer ${providers[selected]}</button><button class="secondary" data-do="add">Changer d’agent ${icon("ChevronDown", 14)}</button><button data-do="kit" title="Créer trois fichiers locaux dans ForgeKit • visites, notifications et utilitaires UI">${icon("Layers", 15)} Ajouter le kit</button>`;
}
function home() {
  $("#other").innerHTML = `<div class="hub">
    <section class="launchpad tools">
      <div class="vista">${sky()}</div>
      <div class="heroCopy"></div>
      <button class="motion icon"></button>
    </section>
    <div class="line recentTitle tools"><h2>Projets récents</h2><span class="space"></span>
      <button class="secondary" data-page="qwen" title="Installer et démarrer Qwen automatiquement · jusqu’à 1,14 Go au premier lancement">${icon("Sparkles", 16)} IA locale</button>
      <button class="secondary" data-do="create">${icon("Plus", 16)} Nouveau projet</button>
      <button class="secondary" data-do="open">${icon("FolderOpen", 16)} Ouvrir un dossier</button>
      ${btn("refresh", "RefreshCw", "Actualiser")}<button class="icon" data-do="view" id="view"></button></div>
    <div id="cards"></div></div>`;
  const panel = $(".launchpad"),
    motion = $(".motion");
  const play = () => {
    const paused = lowMotion();
    panel.classList.toggle("still", paused);
    motion.title = paused ? "Animer le paysage" : "Suspendre l’animation";
    motion.setAttribute("aria-label", motion.title);
    motion.innerHTML = icon(paused ? "Play" : "Pause", 14);
  };
  motion.disabled = matchMedia("(prefers-reduced-motion: reduce)").matches;
  motion.onclick = () => {
    save("still", !saved("still"));
    setMotion();
    play();
  };
  play();
  panel.onpointermove = (e) => {
    if (panel.classList.contains("still")) return;
    const rect = panel.getBoundingClientRect();
    panel.style.setProperty(
      "--dx",
      ((e.clientX - rect.x) / rect.width - 0.5) * 12 + "px",
    );
    panel.style.setProperty(
      "--dy",
      ((e.clientY - rect.y) / rect.height - 0.5) * 8 + "px",
    );
  };
  panel.onpointerleave = () => {
    panel.style.removeProperty("--dx");
    panel.style.removeProperty("--dy");
  };
  cards();
  updateStatus();
}
function cards() {
  const list = projectList();
  const { featured, others } = homeList(recent, list);
  const last = list[featured];
  const grid = $("#cards");
  const key = JSON.stringify([
    compact,
    list.map((p) => [
      p,
      prefs[p],
      pins.has(p),
      activeFor(p),
      projects.includes(p),
      opened[p],
    ]),
    featured,
  ]);
  if (grid.rendered === key) return;
  grid.rendered = key;
  $(".heroCopy").innerHTML = last
    ? `
    <h2>Reprendre mon projet</h2>
    <h1 title="${esc(last)}">${esc(basename(last))}</h1>
    <div class="line"><button class="primary" data-recent="${featured}">Reprendre le projet ${icon("ArrowRight", 17)}</button>
    <button class="icon heroOptions" data-edit="${featured}" title="Personnaliser le projet" aria-label="Options de ${esc(basename(last))}">${icon("Ellipsis", 18)}</button></div>`
    : `<h1>Mon premier projet</h1><div class="line"><button class="primary" data-do="create">${icon("Plus", 17)} Créer mon premier projet</button><button class="secondary" data-do="open">${icon("FolderOpen", 16)} Ouvrir un dossier</button></div>`;
  if (!last) $(".heroCopy").insertAdjacentHTML("beforeend", `<button style="margin-top:12px" class="secondary" data-page="qwen" title="Installer et démarrer Qwen automatiquement · jusqu’à 1,14 Go au premier lancement">${icon("Sparkles", 16)} IA locale</button>`);
  $(".recentTitle").hidden = !last;
  $(".launchpad").classList.toggle("first", !last);
  $(".vista img")?.remove();
  $(".motion").hidden = matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (last) {
    const cover = new Image();
    cover.alt = "";
    cover.onload = () => {
      if (!grid.isConnected || grid.rendered !== key) return;
      $(".vista").append(cover);
      $(".motion").hidden = true;
    };
    invoke("project_image", { project: last })
      .catch(() => null)
      .then((src) => {
        const fallback = art[prefs[last]]?.[2];
        if (src || fallback) cover.src = src || fallback;
      });
  }
  $("#view").hidden = !others.length;
  $("#view").title = compact ? "Vue grille" : "Vue liste";
  $("#view").setAttribute("aria-label", $("#view").title);
  $("#view").innerHTML = icon(compact ? "LayoutGrid" : "List");
  $("#cards").classList.toggle("compact", compact);
  $("#cards").innerHTML =
    others
      .map(({ p, i }, order) => {
        const count = activeFor(p);
        return `<div class="card" style="--order:${Math.min(order, 8)}"><button class="resume" data-recent="${i}" title="${esc(p)}">${badge(p)}<span class="copy"><b>${esc(basename(p))} ${pins.has(p) ? icon("Pin", 12) : ""}</b><small class="${count ? "online" : ""}">${count ? count + (count === 1 ? " session active" : " sessions actives") : openedLabel(opened[p]) || (projects.includes(p) ? "Onglet ouvert" : "Projet local")}</small></span><small class="location">${esc(p)}</small></button><button data-edit="${i}" class="icon" title="Personnaliser le projet" aria-label="Options de ${esc(basename(p))}">${icon("Ellipsis", 18)}</button></div>`;
      })
      .join("") ||
    (last ? '<p class="noOther">Tes autres projets apparaîtront ici.</p>' : "");
}
async function closeTab(p, forget = false) {
  if (activeFor(p))
    return notice("Ferme d’abord les terminaux actifs de ce projet.");
  if (project === p) {
    try {
      await bindWorkspace("", true);
    } catch (e) {
      notice(e);
      return;
    }
    vault.change();
  }
  for (const s of sessions.filter((s) => s.project === p)) closeSession(s);
  projects = projects.filter((x) => x !== p);
  if (forget) {
    pins.delete(p);
    delete opened[p];
    save("opened19", opened);
    delete prefs[p];
    save("pins", [...pins]);
    save("covers", prefs);
    recent = recent.filter((x) => x !== p);
    save("recent4", recent);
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
  <p>Ton projet commence dans un dossier vide. Tu pourras ensuite le relier à Studio.</p>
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
  try {
    await bindWorkspace(p, true);
  } catch (e) {
    notice(e);
    return false;
  }
  if (before !== generation) {
    await bindWorkspace(project, true);
    return false;
  }
  const existing = projects.includes(p);
  if (!existing) projects.push(p);
  if (project !== p) vault.change();
  project = p;
  recent = [p, ...recent.filter((x) => x !== p)].slice(0, 32);
  save("recent4", recent);
  opened[p] = Date.now();
  opened = Object.fromEntries(
    recent.filter((x) => opened[x]).map((x) => [x, opened[x]]),
  );
  save("opened19", opened);
  maxId = "";
  activeAsset = null;
  await go(
    existing || fast || connected.connected || installation.terminalOnly
      ? "agents"
      : "connect",
  );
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
    if (connected.running) return go("game");
    await toggleServer(b);
  };
  updateStatus();
  poll().catch(notice);
}
let changingServer = false,
  serverError = "",
  revision = 0;
function automatic() {
  return saved("autoStudio") !== false;
}
async function setServer(enabled, b) {
  if (changingServer) return false;
  changingServer = true;
  revision++;
  if (b) b.disabled = true;
  try {
    const state = await invoke("server", {
      enabled,
      autonomous: autoEnabled(),
      actions: fullEnabled() ? ["studio_all"] : selectedActions(),
    });
    if (!state || state.running !== enabled)
      throw Error("Vérifie la connexion locale.");
    connected = state;
    await bindWorkspace(project, true);
    terminalError = "";
    retryAt = 0;
    failures = 0;
    serverError = "";
    return true;
  } catch (e) {
    serverError = String(e?.message || e);
    notice(serverError);
    return false;
  } finally {
    revision++;
    changingServer = false;
    if (b) b.disabled = false;
    updateStatus();
  }
}
async function toggleServer(b) {
  const enabled = !connected.running;
  if (await setServer(enabled, b)) {
    save("autoStudio", enabled);
    if (enabled && !pluginOK) await verifyPlugin();
  }
}
function connectionInfo() {
  const { running, connected: live, writes, windows = [] } = connected;
  const choosing =
    windows.length > 1 && !live && !windows.some((w) => w.selected);
  if (live && connected.protocol !== undefined && connected.protocol < 3)
    return [
      connected.studio || "Studio",
      "Ancien plugin actif. Enregistre ton travail et relance Studio pour activer les outils IA.",
    ];
  if (live)
    return [
      sceneName(connected),
      writes
        ? connected.studioAll
          ? "IA autorisée à tout faire dans Studio."
          : connected.autonomous
            ? "Seules les actions que tu as cochées sont automatiques."
            : "Modifications autorisées. Chaque envoi reste soumis à ton accord."
        : connected.protocol >= 5
          ? "Arrête le test pour reprendre les modifications."
          : "Enregistre ta scène et relance Studio pour charger le plugin mis à jour.",
    ];
  if (serverError) return ["Connexion indisponible", serverError];
  if (!running)
    return [
      "Connexion en pause",
      "Reprends la connexion pour associer Studio à tes agents.",
    ];
  if (choosing)
    return [
      "Choisis une scène",
      "Plusieurs scènes sont ouvertes. Le code à six caractères apparaît dans VibeForge.",
    ];
  if (windows.length)
    return ["Connexion en cours…", "VibeForge vérifie la scène ouverte."];
  if (installation.terminalOnly) {
    if (connected.terminal?.active && connected.terminal.tools)
      return [
        "Terminal Studio prêt",
        "Demande à ton agent de lister les scènes dans Studio. Le plugin est désactivé.",
      ];
    return [
      "Terminal Studio",
      studioOpen
        ? terminalError || "Active le serveur MCP dans l’Assistant de Studio."
        : "Ouvre Roblox Studio pour démarrer la liaison en arrière-plan.",
    ];
  }
  if (!pluginOK)
    return ["Vérifie le plugin", plugin || "Installation en cours…"];
  if (studioOpen)
    return [
      "En attente de la scène",
      plugin.includes("relance")
        ? "Le plugin vient de changer. Enregistre ton travail et relance Studio."
        : "Ouvre une scène en mode édition. Autorise localhost si Studio le demande. Si le plugin est en pause, clique sur Reprendre.",
    ];
  return [
    "Prêt pour Studio",
    "Ouvre une scène dans Roblox Studio. La connexion se fera automatiquement.",
  ];
}
function sceneChoices() {
  const list = $("#sceneChoices");
  if (!list) return;
  const windows = connected.windows || [];
  const key = JSON.stringify(windows);
  if (list.dataset.key === key) return;
  list.dataset.key = key;
  list.hidden = windows.length < 2;
  list.replaceChildren();
  if (list.hidden) return;
  for (const w of windows) {
    const b = document.createElement("button");
    b.className = "secondary";
    b.disabled = w.selected;
    b.textContent =
      (w.selected ? "✓ " : "") + w.name + " · " + w.id.slice(0, 6);
    b.onclick = async () => {
      if (changingServer) return;
      b.disabled = true;
      revision++;
      changingServer = true;
      try {
        connected = await invoke("select_scene", { windowId: w.id });
      } catch (e) {
        b.disabled = false;
        notice(e);
      } finally {
        changingServer = false;
        revision++;
        updateStatus();
      }
    };
    list.append(b);
  }
}
function showState() {
  const { connected: live, running } = connected;
  const [title, info] = connectionInfo();
  if ($("#termState")) {
    const t = connected.terminal;
    $("#termState").textContent = terminalText();
    $("#termRetry").disabled = !!(terminalPending || !running || t?.busy);
    $("#termRetry").title = t?.active ? "Vérifier le terminal" : "Réessayer";
    $("#termLog").textContent = diary.join("\n") || "En attente de Studio";
    $("#statusOrb").closest(".signal").dataset.link = live
      ? "live"
      : running
        ? "waiting"
        : "idle";
    $("#bridgeNote").textContent =
      terminalError ||
      (t?.active
        ? connected.autonomous
          ? "Autonomie active · " +
            (connected.autoCount || 0) +
            " validations automatiques depuis la connexion."
          : "Session locale en arrière-plan. Les commandes de ton agent restent soumises à ton accord."
        : "Le terminal démarre avec Studio si le serveur MCP officiel est disponible.");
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
      : running
        ? connected.windows?.length > 1
          ? "Choisir la scène"
          : "Gérer la connexion"
        : "Reprendre la connexion";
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
  el.innerHTML = `<div class="panehead" draggable="true">${icon("GripVertical", 15)}<span class="cli ${agent}">${icon("Prompt", 15)}</span><b>${providers[agent]}</b><small class="live">Démarrage…</small><span class="space"></span><button class="icon speak" title="Dicter · Ctrl Espace" aria-label="Dicter">${icon("Mic", 15)}</button><button class="icon max" title="Agrandir ou réduire"></button><button class="icon close" title="Fermer le terminal">${icon("X", 15)}</button></div><div class="term"></div>`;
  const term = new Terminal({
    cursorBlink: !lowMotion(),
    scrollback: 1800,
    fontSize: font,
    fontFamily: "Cascadia Mono, Consolas, monospace",
    lineHeight: 1.15,
    theme: {
      background: "#090B10",
      foreground: "#F5F7FF",
      cursor: "#96a5ff",
      selectionBackground: "#383675",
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
  if (agent !== "powershell") {
    const form = document.createElement("form");
    form.className = "composer";
    form.innerHTML = `<textarea rows="1" maxlength="8000" aria-label="Message pour ${providers[agent]}" placeholder="Écris à ${providers[agent]}…" disabled></textarea><button type="submit" class="primary" aria-label="Envoyer au terminal" title="Envoyer au terminal" disabled>${icon("ArrowUpRight", 17)}</button>`;
    const field = form.querySelector("textarea"),
      button = form.querySelector("button");
    field.oninput = () => {
      button.disabled = !s.ready || s.ended || !field.value.trim();
      field.style.height = "auto";
      field.style.height = Math.min(110, field.scrollHeight) + "px";
    };
    field.onkeydown = (e) => {
      if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
        e.preventDefault();
        if (!button.disabled) form.requestSubmit();
      }
    };
    form.onsubmit = async (e) => {
      e.preventDefault();
      if (!s.ready || s.ended || button.disabled || s.project !== project)
        return;
      const text = field.value
        .replace(/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/g, " ")
        .trim();
      if (!text) return;
      button.disabled = true;
      field.disabled = true;
      try {
        await invoke("input", { id, data: text + "\r" });
        field.value = "";
      } catch (err) {
        notice(err);
      } finally {
        field.disabled = s.ended;
        field.oninput();
        if (!s.ended) term.focus();
      }
    };
    el.append(form);
  }
  el.querySelector(".speak").onclick = () =>
    voice(s, { show, modal, invoke, notice, saved, save }).catch(notice);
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
    if (e.ctrlKey && e.code === "Space") {
      if (e.type === "keydown" && !e.repeat && !modal.open && !approval.open) {
        e.preventDefault();
        el.querySelector(".speak").click();
      }
      return false;
    }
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
    await bindWorkspace(s.project, true);
    const result = await invoke("launch", {
      project: s.project,
      id,
      agent,
      cols: term.cols,
      rows: term.rows,
    });
    if (result?.warning) notice(result.warning);
    if (!sessions.includes(s)) return invoke("kill", { id });
    if (!s.ended) {
      s.ready = true;
      const field = el.querySelector(".composer textarea");
      if (field) field.disabled = false;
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
  clearTimeout(s.idle);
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
function pluginState() {
  if (installation.terminalOnly) return "Désactivé";
  if (connected.connected) {
    if (connected.protocol < 3) return "Relance Studio";
    if (connected.pinned > 0)
      return connected.pinned === 1
        ? "1 cible épinglée"
        : connected.pinned + " cibles épinglées";
    return connected.writes
      ? "Modifications autorisées"
      : connected.protocol >= 5
        ? "Test en cours"
        : "Relance Studio";
  }
  if (!pluginOK) return plugin || "Vérification…";
  if (connected.windows?.length) return "Scène détectée";
  if (!connected.running) return "En pause";
  if (studioOpen && plugin.includes("relance")) return "Relance Studio";
  return studioOpen ? "En attente de la scène" : "Prêt pour Studio";
}
function setup() {
  $("#other").innerHTML = `<div class="setup">
  <div class="stepbar" aria-hidden="true"><i></i><i></i><i></i><i></i></div>
  <small>Configuration de VibeForge</small>
  <div class="heroicon" id="checkIcon"></div><h1 id="checkTitle"></h1>
  <p>Le plugin se connecte en mode édition. Tu peux suspendre la connexion à tout moment.</p>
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
    ["Plugin VibeForge", pluginState(), pluginOK],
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
    if (
      connected.running &&
      installation.mcp &&
      (studioOpen || connected.connected)
    ) {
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
        "Détection terminée · " + (pluginOK ? "Plugin VibeForge prêt" : plugin),
      );
  } finally {
    diagnosing = false;
    paintChecks();
    updateStatus();
  }
}
let configuring = false;
async function changeAutonomy(enabled, actions = [], full = false) {
  actions = enabled ? (full ? ["studio_all"] : validActions(actions)) : [];
  if (enabled && !actions.length)
    throw Error("Sélectionne les actions que tu veux autoriser.");
  const next = await invoke("autonomy", { enabled, actions });
  save("studioAll20", enabled && full);
  if (!full) save("autoActions18", actions);
  if (next) connected = next;
  save("autonomous", enabled);
  revision++;
  updateStatus();
}
async function configureStudio(first) {
  if (
    configuring ||
    changingServer ||
    connected.pending ||
    approval.open ||
    modal.open
  )
    return;
  configuring = true;
  let changedPlugin = false,
    firstTimer;
  try {
    await detect();
    const applied = await configure({
      icon,
      logo,
      installed: installation,
      clis,
      agent: selected,
      auto: !fullEnabled() && autoEnabled(),
      actions: selectedActions(),
      verify: async () => {
        const results = await invoke("verify_engines");
        if (!Array.isArray(results) || results.length !== 7)
          throw Error("Diagnostic incomplet");
        const count = results.filter((item) => item.ok).length;
        return count + " / 7 vérifiés";
      },
      status: () => [
        [
          "Roblox Studio",
          connected.connected || studioOpen
            ? "Ouvert"
            : installation.installed
              ? "Installé"
              : "Non détecté",
        ],
        [
          "Plugin",
          installation.terminalOnly
            ? "Désactivé"
            : connected.connected
              ? "Actif"
              : pluginOK || installation.pluginInstalled
                ? "Installé"
                : "Non vérifié",
        ],
        [
          "Connexion",
          connected.connected
            ? connected.studio
            : connected.running
              ? "En attente de Studio"
              : "En pause",
        ],
        [
          "Agents détectés",
          String(
            clis.filter((c) => c.id !== "powershell" && c.installed).length,
          ),
        ],
      ],
      online: automatic(),
      first,
      apply: async ({ connection, permission, agent, actions }) => {
        if (connected.pending || connected.terminal?.busy)
          throw Error("Termine la demande Studio en cours.");
        const online = connection !== "offline",
          autonomous = permission === "auto";
        const enablePlugin = connection === "both";
        if (online && enablePlugin === !!installation.terminalOnly) {
          plugin = await invoke("companion", { enable: enablePlugin });
          installation.terminalOnly = !enablePlugin;
          await bindWorkspace(project, true);
          changedPlugin = true;
        }
        if (!online && connected.running && !(await setServer(false)))
          throw Error(serverError);
        await changeAutonomy(autonomous, actions);
        save("agent", agent === "later" ? null : agent);
        save("autoStudio", online);
        save("autonomous", autonomous);
        if (first) {
          if (online && !connected.running) await setServer(true);
          if (online && enablePlugin) await verifyPlugin();
          await poll().catch(notice);
          firstTimer = setInterval(() => poll().catch(notice), 2000);
        }
      },
    });
    clearInterval(firstTimer);
    if (first) save("onboarding16", true);
    if (first || applied) {
      if (automatic() && !connected.running) await setServer(true);
      await Promise.all([
        detect(),
        automatic() && !(first && applied) ? verifyPlugin() : Promise.resolve(),
        poll(),
      ]);
      if (!first) settings("permissions");
      if (applied === "create") createProject();
      if (changedPlugin)
        notice("Relance Studio pour appliquer le changement de plugin.");
    }
  } finally {
    configuring = false;
    updateStatus();
  }
}
function permissions(out) {
  const current = fullEnabled() ? "all" : autoEnabled() ? "auto" : "manual";
  out.classList.add("vfPermissions");
  out.innerHTML = `<h1>Autorisations de l’IA</h1><p>Le plugin est prêt à modifier la scène dès la connexion. Ce choix s’applique à tous les agents et projets de ce PC.</p>
    ${permissionCards(icon, current === "auto", selectedActions())}
    <p id="autoExplain" ${current === "auto" ? "" : "hidden"}>${automaticNote}</p>
    <details class="advancedAccess" ${current === "all" ? "open" : ""}><summary>Paramètres avancés</summary>
      <label><input id="allStudio" type="radio" name="permission" value="all" ${current === "all" ? "checked" : ""}>
      <strong>IA autorisée à tout faire dans Studio</strong></label>
      <p>Sans nouvelle confirmation, tes agents peuvent modifier les objets même sans épinglage, installer des scripts exécutables, placer des ressources, lire la console, tester le jeu et capturer la fenêtre Studio. Utilise ce mode avec des projets de confiance.</p>
      <p>Le réglage reste actif après redémarrage. Utilise « Arrêter » en haut de la fenêtre pour revenir au mode manuel.</p>
    </details>
    <p>${permissionNote}</p>
    <p id="allWarning" role="status" hidden>IA autorisée à tout faire dans Studio, sans confirmation pour les actions locales.</p>
    <div class="line"><button id="saveMode" class="primary" disabled>Enregistrer</button><button id="wizard" class="secondary">${icon("Settings2", 15)} Refaire la configuration</button></div>`;
  const mode = () => out.querySelector("input[name=permission]:checked").value;
  out.onchange = () => {
    const next = mode(),
      actions = readActions(out);
    $("#autoExplain").hidden = $(".grantList").hidden = next !== "auto";
    $("#allWarning").hidden = next !== "all" || current === "all";
    $("#saveMode").disabled =
      (next === current &&
        (next !== "auto" || String(actions) === String(selectedActions()))) ||
      (next === "auto" && !actions.length);
    $("#saveMode").textContent =
      next === "all"
        ? current === "all"
          ? "Accès complet actif"
          : "Activer l’accès complet"
        : next === "auto"
          ? "Enregistrer la sélection"
          : "Validation manuelle";
  };
  out.onchange();
  $("#saveMode").onclick = async (e) => {
    const next = mode();
    e.currentTarget.disabled = true;
    try {
      await changeAutonomy(next !== "manual", readActions(out), next === "all");
      if (out.isConnected) settings("permissions");
      notice(
        next === "all"
          ? "Accès complet activé pour Studio."
          : "Autorisations enregistrées.",
      );
    } catch (error) {
      notice(error);
      if (out.isConnected) out.onchange();
    }
  };
  $("#wizard").onclick = () => configureStudio(false).catch(notice);
}
function settings(tab = "agents") {
  if (page !== "settings") go("settings");
  $("#other").innerHTML = `<div class="prefs"><aside><h3>Paramètres</h3>
  ${[
    ["agents", "Prompt", "Agents et terminal"],
    ["studio", "PanelsTopLeft", "Roblox Studio"],
    ["permissions", "Sparkles", "Autorisations IA"],
    ["keys", "Settings2", "Raccourcis"],
    ["updates", "RefreshCw", "Mises à jour"],
  ]
    .map(
      ([id, k, t]) =>
        `<button data-section="${id}" class="${tab === id ? "chosen" : ""}">${icon(k)} ${t}</button>`,
    )
    .join("")}
  <button data-do="return">← Retour</button></aside><div class="options"></div></div>`;
  const out = $(".options");
  if (tab === "updates") return updater.page(out);
  if (tab === "permissions") return permissions(out);
  if (tab === "studio") {
    out.innerHTML = `<h1>Roblox Studio</h1><p>Le plugin VibeForge suffit pour inspecter et construire ta scène. Le serveur MCP de Studio ajoute les tests de jeu et les captures.</p><div class="checks"><div>Installation <span>${installation.installed ? "Détectée" : "Non détectée"}</span></div><div>Studio MCP<span>${esc(mcpNote || (installation.mcp ? "Présent" : "Facultatif · non détecté"))}</span></div><div>Plugin VibeForge<span id="settingsPlugin">${esc(pluginState())}</span></div></div><label class="control autoUpdates"><input type="checkbox" id="autoStudio" ${automatic() ? "checked" : ""}> Connexion automatique à Studio</label><p>Dans Studio, ouvre Assistant → … → Manage MCP Servers, puis active « Enable Studio as MCP server ».</p><div class="line"><button class="secondary" data-do="repair">${icon("Layers", 14)} Installer ou vérifier le plugin</button></div><div class="line"><button class="secondary" data-do="setup">${icon("RefreshCw", 14)} Diagnostic complet</button><button class="primary" data-page="game">Gérer la connexion</button><button data-do="account">Compte Roblox</button></div>`;
    $(".options #autoStudio")
      .closest("label")
      .insertAdjacentHTML(
        "afterend",
        `<label class="control autoUpdates"><input type="checkbox" id="companion" ${installation.terminalOnly ? "" : "checked"}> Utiliser aussi le plugin VibeForge</label><p>Le terminal officiel fonctionne en arrière-plan. Le plugin ajoute la sélection épinglée, la création de pièces et la synchronisation des scripts. Désactive-le pour utiliser le terminal seul après redémarrage de Studio.</p>`,
      );
    $("#companion").onchange = async (e) => {
      const b = e.currentTarget,
        enable = b.checked;
      b.checked = !enable;
      if (connected.pending || connected.terminal?.busy)
        return notice("Termine la demande Studio en cours.");
      show(
        enable ? "Réactiver le plugin ?" : "Utiliser le terminal seul ?",
        `<p>${enable ? "VibeForge réinstallera son plugin local." : "Le plugin géré sera sauvegardé puis retiré de Studio. Les outils de sélection et la synchronisation seront indisponibles."} La liaison redémarrera en lecture seule. Enregistre ton travail et relance Studio.</p><div class="line"><button data-do="dismiss">Annuler</button><button class="primary" id="confirmMode">${enable ? "Réactiver" : "Utiliser le terminal seul"}</button></div>`,
      );
      $("#confirmMode").onclick = async (ev) => {
        ev.currentTarget.disabled = true;
        try {
          plugin = await invoke("companion", { enable });
          await detect();
          await poll();
          modal.close();
          settings("studio");
          notice("Relance Studio pour appliquer le changement.");
        } catch (error) {
          modal.close();
          notice(error);
        }
      };
    };
    const checkbox = $("#autoStudio");
    checkbox.onchange = async () => {
      const wanted = checkbox.checked;
      if (await setServer(wanted, checkbox)) {
        save("autoStudio", wanted);
        if (wanted && !pluginOK) await verifyPlugin();
      }
      checkbox.checked = automatic();
    };
    return;
  }
  if (tab === "keys") {
    out.innerHTML = `<h1>Raccourcis</h1><div class="checks"><div>Recherche rapide<span>Ctrl + K</span></div><div>Ajouter un agent<span>Ctrl + Maj + N</span></div><div>Copier la sélection du terminal<span>Ctrl + Maj + C</span></div></div>`;
    return;
  }
  out.innerHTML = `<h1>Agents et terminal</h1><p>Les agents utilisent leurs propres comptes et les autorisations du dossier ouvert.</p>
  <label class="control">Taille du texte <input id="font" type="number" min="10" max="22" value="${font}"></label>
  <h3>Assistants locaux</h3><div class="choices">${clis.map((c) => `<div><span class="cli ${c.id}">${icon("Prompt")}</span>${providers[c.id]}<small>${c.installed ? "Détecté" : "Absent"}</small>${["grok", "agy"].includes(c.id) ? `<button data-mcp="${c.id}" ${!project ? "disabled" : ""}>Activer MCP</button>` : ""}</div>`).join("")}</div>
  <p>Les agents utilisent le contexte du projet au démarrage. Pour Grok et Antigravity, les configurations existantes sont conservées. En cas de conflit, vérifie la configuration MCP.</p><button class="secondary" data-do="detect">${icon("RefreshCw")} Relancer la détection</button>`;
  out.insertAdjacentHTML(
    "beforeend",
    `<label class="control"><input type="checkbox" id="quietMode" ${lowMotion() ? "checked" : ""}> Réduire les animations</label>
    ${project ? `<h3>Consignes pour ${esc(basename(project))}</h3><textarea id="brief" rows="3" maxlength="900" aria-label="Consignes du projet" placeholder="Direction artistique, règles du jeu, contraintes…" disabled></textarea><p>Enregistrées sur ce PC, hors du dossier de jeu. Disponibles aux agents via le contexte MCP.</p><button class="secondary" id="keepBrief" disabled>Enregistrer les consignes</button>` : ""}`,
  );
  $("#quietMode").disabled = matchMedia(
    "(prefers-reduced-motion: reduce)",
  ).matches;
  $("#quietMode").onchange = (e) => {
    save("still", e.target.checked);
    setMotion();
  };
  if (project) {
    const path = project,
      input = $("#brief"),
      button = $("#keepBrief");
    invoke("project_brief", { project: path, text: null })
      .then((text) => {
        if (!input.isConnected || path !== project) return;
        input.value = text || "";
        input.disabled = button.disabled = false;
      })
      .catch(notice);
    button.onclick = async () => {
      try {
        await invoke("project_brief", { project: path, text: input.value });
        notice("Consignes enregistrées.");
      } catch (e) {
        notice(e);
      }
    };
  }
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
      ["UserRound", "Compte Roblox", account],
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
  if (
    !project &&
    ["versions", "assets"].includes(next) &&
    !(await choose(true))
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
  $("#other").scrollTop = 0;
  if (!lowMotion())
    $("#other").animate(
      [
        { opacity: 0, transform: "translateY(6px)" },
        { opacity: 1, transform: "none" },
      ],
      { duration: 245, easing: "ease-out" },
    );
  maxId = "";
  if (page === "home") home();
  else if (page === "qwen") {
    localChat=openLocal({host:$("#other"),invoke,listen,project,status:()=>connected,icon,notice,compile});
    dispose=()=>{localChat.close();localChat=null};
  }
  else if (page === "setup") setup();
  else if (page === "versions") vault.page(project);
  else if (page === "connect") connect();
  else if (page === "agents") {
    layout();
    sessions.find((s) => !s.el.hidden)?.term.focus();
  } else if (page === "game") game();
  else if (page === "assets") await library();
}
let terminalPending = false,
  terminalError = "",
  retryAt = 0,
  failures = 0;
const diary = [];
let lastEntry = "";
function terminalText() {
  const t = connected.terminal;
  return !connected.running
    ? "En pause"
    : t?.busy
      ? "En cours"
      : t?.active && t.tools
        ? `Actif · ${t.tools} outils annoncés`
        : terminalPending
          ? "Démarrage…"
          : terminalError
            ? "À vérifier"
            : !installation.mcp
              ? "Non détecté"
              : "En attente";
}
function recordLink() {
  const entry = [
    connected.running ? "Serveur local actif" : "Serveur arrêté",
    terminalText(),
    connected.connected
      ? connected.studio +
        (connected.writes ? " · écriture autorisée" : " · édition indisponible")
      : "Aucune scène liée",
  ].join("  /  ");
  if (entry === lastEntry) return;
  lastEntry = entry;
  diary.unshift(new Date().toLocaleTimeString("fr-FR") + "   " + entry);
  diary.splice(8);
}
async function wakeTerminal(force = false) {
  if (terminalPending || !connected.running || changingServer) return;
  if (!force) {
    if (
      !installation.mcp ||
      (!studioOpen && !connected.connected) ||
      Date.now() < retryAt ||
      connected.terminal?.tools ||
      diagnosing
    )
      return;
  }
  terminalPending = true;
  terminalError = "";
  updateStatus();
  const ticket = revision;
  try {
    const tools = await invoke("test_studio_mcp");
    if (ticket !== revision) return;
    if (!tools)
      throw Error(
        "Serveur MCP non détecté. Vérifie son activation dans Studio.",
      );
    failures = 0;
    retryAt = Date.now() + 4000;
    connected.terminal = { active: true, tools };
    mcpOK = true;
  } catch (e) {
    if (ticket !== revision) return;
    terminalError = String(e?.message || e);
    mcpOK = false;
    retryAt = Date.now() + Math.min(60000, 4000 * 2 ** Math.min(4, failures++));
  } finally {
    terminalPending = false;
    updateStatus();
  }
}
let studioOpen = null,
  checking = false,
  reportPending = false;
let localTask = "";
async function localAnalysis(job) {
  if (!job || localTask === job.id) return;
  localTask = job.id;
  let result;
  const p = job.params;
  try {
    if (!project || keyOf(p.project) !== keyOf(project))
      throw Error("Ouvre le projet concerné pour le vérifier.");
    if (job.kind === "check_luau") {
      try {
        await compile(p.source, "VibeForge");
        result = { compiled: true, executed: false };
        if (p.forSync && project && keyOf(p.project) === keyOf(project)) {
          const key = "codeid:" + project;
          result.projectKey = saved(key) || crypto.randomUUID();
          save(key, result.projectKey);
        }
      } catch (e) {
        result = {
          compiled: false,
          executed: false,
          diagnostic: String(e?.message || e).slice(0, 2000),
        };
      }
    } else if (job.kind === "preview_model") {
      const { modelViews } = await import("./preview.js");
      const bytes = new Uint8Array(
        await invoke("read_asset", { project, id: p.id }),
      );
      result = await modelViews(p.kind, bytes);
    } else throw Error("Analyse inconnue");
  } catch (e) {
    result = { error: String(e?.message || e) };
  }
  try {
    await invoke("studio", {
      action: "local_result",
      project: p.project,
      options: { id: job.id, result },
    });
  } catch {}
}
function updateStatus() {
  localChat?.update();
  recordLink();
  localAnalysis(connected.analysis);
  showState();
  confirmPending();
  const live = connected.connected,
    running = connected.running;
  const label = studioLabel(connected, serverError);
  $("#manage").title = "Roblox Studio · " + label + " · Réglages de connexion";
  $("#autoBadge").hidden = !(running && connected.autonomous);
  const mode = connected.studioAll ? "Accès complet" : "IA auto";
  if ($("#autoBadge").dataset.mode !== mode) {
    $("#autoBadge").dataset.mode = mode;
    $("#autoBadge").innerHTML =
      icon("Sparkles", 14) + " " + mode + " · Arrêter";
  }
  const sync = $(".sync");
  $(".sync span").textContent = label;
  sync.classList.toggle("online", !!live);
  sync.classList.toggle("waiting", !!running && !live);
  if ($("#settingsPlugin")) $("#settingsPlugin").textContent = pluginState();
  if ($("#server")) {
    $("#server").textContent = running
      ? "Mettre en pause"
      : serverError
        ? "Réessayer"
        : "Reprendre la connexion";
    $("#server").classList.toggle("primary", !running);
    $("#statusOrb").dataset.state = live
      ? "live"
      : running
        ? "waiting"
        : "idle";
    const [title, info] = connectionInfo();
    $("#liveLabel").textContent = title;
    $("#liveName").textContent = info;
    sceneChoices();
    const writes = live && connected.writes === true;
    const syncMode =
      writes && project
        ? (connected.liveSync ?? vault.live(project, connected.session))
        : "off";
    $("#readAccess").textContent = live
      ? "Lecture de " + sceneName(connected) + " active"
      : "Lecture inactive";
    $("#writeAccess").textContent =
      "Modification de la scène " + (writes ? "autorisée" : "désactivée");
    $("#writeHelp").textContent = writes
      ? connected.studioAll
        ? "Accès complet"
        : connected.autonomous
          ? "Actions sélectionnées"
          : "Validation manuelle"
      : live
        ? connected.protocol >= 5
          ? "Arrête le test"
          : "Relance Studio"
        : "En attente de Studio";
    $("#scriptAccess").textContent =
      "Synchronisation des scripts " +
      (syncMode === "synced"
        ? "active"
        : syncMode === "watching"
          ? "en attente"
          : "désactivée");
    $("#liveSettings").textContent = project
      ? "Régler Live Sync"
      : "Ouvrir un projet";
    $("#detected").textContent =
      live || studioOpen || connected.windows?.length
        ? "Ouvert"
        : studioOpen === false
          ? "Non détecté"
          : "Détection indisponible";
    $("#pluginInfo").textContent = pluginState();
    $("#bridge").textContent = live ? "Connecté" : running ? "Actif" : "Arrêté";
    $("#actions").hidden = !live;
    $("#captureViews").hidden = !live || !(connected.protocol >= 4);
    if ($("#captureViews").dataset.session !== connected.session) {
      $("#captureViews").dataset.session = connected.session || "";
      $("#capturedViews").replaceChildren();
      $("#nativeId").value = "";
      $("#nativeList").textContent = "";
    }
    all("[data-inspect]").forEach((b) => (b.disabled = reportPending || !live));
    if (!live || $("#report").dataset.session !== connected.session) {
      $("#report").hidden = true;
      $("#report").textContent = "";
    }
  }
  const insert = $("#insert");
  if (insert)
    insert.disabled = !connected.writes || insert.dataset.busy === "true";
}
async function poll() {
  if (checking || changingServer) return;
  checking = true;
  const current = revision;
  try {
    const before = connected.connected;
    const next = await invoke("status");
    if (revision !== current) return;
    connected = next;
    await bindWorkspace();
    if (connected.connected) studioOpen = true;
    else studioOpen = await invoke("studio_open").catch(() => null);
    if (revision !== current) return;
    if (
      studioOpen === false &&
      !connected.connected &&
      connected.terminal?.active &&
      !connected.terminal.busy
    ) {
      await invoke("stop_studio_terminal").catch(() => {});
      if (revision !== current) return;
      connected.terminal = { active: false };
    }
    if (!studioOpen && !connected.connected) {
      mcpOK = false;
      mcpNote = "";
    }
    if (connected.running) void wakeTerminal();
    if (page !== "home" && before && !connected.connected && !modal.open)
      notice("Studio déconnecté · reconnexion automatique en attente");
    if (!before && connected.connected && !modal.open) {
      if (page !== "home") notice("Scène connectée · " + sceneName(connected));
      if (page === "connect" && !approval.open) await go("agents");
    }
    updateStatus();
  } catch (e) {
    if (revision !== current) return;
    connected = {};
    updateStatus();
    throw e;
  } finally {
    checking = false;
  }
}
function game() {
  $("#other").innerHTML =
    `<div class="game"><div class="studioTitle line"><button class="icon" data-do="return" title="Retour">${icon("ArrowRight", 19)}</button><strong>Roblox Studio</strong><span class="space"></span><button data-section="studio">${icon("Settings2", 15)} Paramètres</button></div><div class="studioGrid"><div class="signal" data-link="idle"><div class="linkArt"><div class="sender">${logo}</div><div class="transit"><i></i><i></i><i></i></div><div id="statusOrb">${icon("Box", 32)}</div></div><h1 id="liveLabel"></h1><p id="liveName"></p>
 <div id="sceneChoices" hidden></div></div><section class="linkDetails"><h2>Connexion locale</h2><div class="checks">
 <div>${icon("Gamepad2")} Roblox Studio <span id="detected"></span></div>
 <div>${icon("Prompt")} Terminal Studio <span id="termState"></span><button id="termRetry" class="icon" aria-label="Vérifier le terminal">${icon("RefreshCw", 14)}</button></div>
 <div>${icon("Layers")} Plugin VibeForge <span id="pluginInfo"></span><button class="icon" title="Vérifier le plugin" data-do="repair">${icon("RefreshCw", 14)}</button></div>
 <div>${icon("Radio")} Serveur local <span id="bridge"></span></div>
 </div><p id="bridgeNote"></p><details class="sessionLog"><summary>Journal de connexion</summary><pre id="termLog"></pre></details></section></div><div class="accessPanel">
    <div><b id="readAccess"></b><button id="server" class="secondary"></button></div>
    <div><b id="writeAccess"></b><button id="writeHelp" class="secondary" data-section="permissions" title="Autorisations de l’IA"></button></div>
    <div><b id="scriptAccess"></b><button id="liveSettings" class="secondary" data-page="versions"></button></div>
    </div><div id="actions" class="line"><button class="secondary" data-inspect="inspect_scene">${icon("Layers")} Lire la scène</button><button class="secondary" data-inspect="audit_scene">${icon("Check")} Vérifier les objets</button><button class="secondary" data-inspect="studio_output">Erreurs Studio</button><button class="secondary" data-inspect="studio_quality">Mesurer la scène</button><button class="secondary" id="routeQA" ${project ? "" : "hidden"}>Parcours de test</button></div><pre id="report" hidden></pre><details id="captureViews" hidden><summary>Captures de contrôle · jour, nuit et intérieur</summary>
    <p>Dans Studio, cadre la vue et règle l’heure. Sélectionne la même scène dans le terminal natif. Chaque capture conserve l’heure mesurée par le plugin. Les images restent ici jusqu’au changement de page ou de scène.</p>
    <button class="secondary" id="listNative">Lister les fenêtres Studio</button><pre id="nativeList"></pre>
    <div class="line"><input id="nativeId" placeholder="studio_id de cette scène" aria-label="Identifiant Studio natif"><select id="angleQA" aria-label="Vue préparée"><option>Jour</option><option>Nuit</option><option>Intérieur</option></select><button id="takeView" class="secondary">Capturer la vue</button></div><div id="capturedViews"></div></details><p class="caution">Tous les agents ouverts partagent la scène connectée.</p></div>`;
  updateStatus();
  poll().catch(notice);
  const capturePanel = $("#captureViews");
  for (const button of [$("#listNative"), $("#takeView")])
    button.onclick = async () => {
      const session = connected.session;
      const valid = () =>
        capturePanel.isConnected &&
        connected.connected &&
        session === connected.session;
      const request = (action, options = {}) =>
        invoke("studio", { action, project, options });
      button.disabled = true;
      try {
        if (button.id === "listNative") {
          const reply = await request("quality_windows");
          if (valid())
            $("#nativeList").textContent =
              (reply.content || [])
                .map((c) => c.text)
                .filter(Boolean)
                .join("\n") || JSON.stringify(reply.structuredContent || {});
          return;
        }
        const studio_id = $("#nativeId").value.trim(),
          label = $("#angleQA").value;
        if (!studio_id)
          throw Error("Renseigne l’identifiant de la fenêtre Studio.");
        const metrics = await request("studio_quality");
        if (!valid() || metrics.session !== session) return;
        const day = metrics.clockTime >= 6 && metrics.clockTime < 18;
        if ((label === "Jour" && !day) || (label === "Nuit" && day))
          throw Error("L’heure Studio ne correspond pas à la vue choisie.");
        const result = await request("quality_capture", { studio_id });
        if (!valid()) return;
        const view = result.content?.find(
          (c) =>
            c.type === "image" &&
            ["image/jpeg", "image/png", "image/webp"].includes(c.mimeType),
        );
        if (result.isError || !view?.data)
          throw Error("Aucune image reçue du terminal Studio.");
        const figure = document.createElement("figure"),
          img = new Image(),
          caption = document.createElement("figcaption");
        caption.textContent =
          label +
          " · " +
          studio_id +
          " · " +
          Number(metrics.clockTime).toFixed(2) +
          " h · " +
          metrics.parts +
          " pièces gérées";
        img.alt = caption.textContent;
        img.src = "data:" + view.mimeType + ";base64," + view.data;
        await img.decode();
        if (!valid()) return;
        figure.append(img, caption);
        figure.dataset.label = label;
        const old = Array.from($("#capturedViews").children).find(
          (c) => c.dataset.label === label,
        );
        if (old) old.replaceWith(figure);
        else $("#capturedViews").append(figure);
      } catch (e) {
        notice(e);
      } finally {
        button.disabled = false;
      }
    };
  $("#routeQA").onclick = async () => {
    await go("versions");
    $("#reviewTests")?.click();
  };
  $("#termRetry").onclick = () => wakeTerminal(true);
  $("#server").onclick = ({ currentTarget: b }) => toggleServer(b);
  all("[data-inspect]").forEach(
    (b) =>
      (b.onclick = async () => {
        reportPending = true;
        updateStatus();
        const out = $("#report");
        const source = connected.session;
        try {
          const r = await invoke("studio", {
            project,
            action: b.dataset.inspect,
            options:
              b.dataset.inspect === "studio_output"
                ? { session: connected.session }
                : {},
          });
          if (connected.connected && connected.session === source) {
            out.hidden = false;
            out.dataset.session = source;
            out.textContent =
              b.dataset.inspect === "studio_output"
                ? outputText(r)
                : b.dataset.inspect === "audit_scene" && r.checked !== undefined
                  ? geometryText(r)
                  : JSON.stringify(r, null, 2);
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
    `<div class="workspace"><aside class="library"><div class="line"><h3>Bibliothèque</h3><span class="space"></span>${btn("reload", "RefreshCw", "Actualiser")}${btn("folder", "FolderOpen", "Afficher les fichiers")}</div><button id="batchOpen" class="secondary" hidden>Import groupé</button><input id="filter" type="search" placeholder="Filtrer les créations"><div id="assetlist"></div></aside><div class="preview grid-bg"><div id="viewer"><div class="center">${icon("Library", 40)}<h2>Créations du projet</h2><p>Les fichiers créés par tes agents apparaîtront ici.</p><button data-page="agents" class="secondary">Retour aux agents</button></div></div><div id="details"></div></div></div>`;
  const items = await invoke("assets", { project });
  if (rev !== generation) return;
  const imports = items.filter((a) =>
    ["3d", "world", "music", "sfx"].includes(a.kind),
  );
  $("#batchOpen").hidden = !imports.length;
  $("#batchOpen").onclick = () => {
    dispose();
    dispose = () => {};
    generation++;
    $("#details").replaceChildren();
    all("[data-id]").forEach((b) => b.classList.remove("chosen"));
    batchView({
      items: imports,
      project,
      host: $("#viewer"),
      invoke,
      status: () => connected,
      saved,
      save,
    });
  };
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

    if (d.edit !== undefined) return personalize(projectList()[d.edit]);
    if (d.section) return settings(d.section);

    if (d.agent) {
      modal.close();
      return await launch(d.agent);
    }
    if (d.mcp)
      return notice(await invoke("configure", { project, agent: d.mcp }));
    switch (d.do) {
      case "account":
        account();
        break;
      case "auth":
        auth();
        break;
      case "web":
        await linkProfile(true);
        break;
      case "link":
        await linkProfile(false);
        break;
      case "logout":
        modal.close();
        await logout();
        notice("Compte déconnecté de VibeForge.");
        break;
      case "bridge":
        modal.close();
        await go("game");
        break;
      case "view":
        compact = !compact;
        save("compact", compact);
        cards();
        break;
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
        await bindWorkspace("", true);
        vault.change();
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
      case "manual":
        await changeAutonomy(false);
        if (page === "settings") settings("permissions");
        notice(
          "Autonomie désactivée. Les prochaines demandes seront à valider.",
        );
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
      case "kit": {
        if (!project) return;
        b.disabled = true;
        try {
          const count = await invoke("starter_kit", { project });
          notice(
            `ForgeKit ajouté · ${count} fichiers locaux. Ouvre Versions pour les synchroniser.`,
          );
        } finally {
          b.disabled = false;
        }
        break;
      }
      case "repair":
        await verifyPlugin();
        if (page === "settings") settings("studio");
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
  if (configuring || page === "setup" || approval.open || pairing || modal.open)
    return;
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
    recent = (saved("recent4") || []).filter((p) => typeof p === "string" && p);
    await listen("terminal-output", ({ payload }) => {
      const session = sessions.find((s) => s.id === payload.id);
      if (!session || session.ended) return;
      session.term.write(new Uint8Array(payload.data));
      const label = session.el.querySelector(".live");
      if (!label.classList.contains("streaming")) {
        label.classList.add("streaming");
        label.textContent = "Sortie en cours";
      }
      clearTimeout(session.idle);
      session.idle = setTimeout(() => {
        if (!session.ended) {
          label.textContent = "Actif";
          label.classList.remove("streaming");
        }
      }, 850);
    });
    await listen("terminal-exit", ({ payload }) => {
      const s = sessions.find((x) => x.id === payload.id);
      if (s) {
        s.ended = true;
        s.el
          .querySelectorAll(".composer textarea,.composer button")
          .forEach((n) => (n.disabled = true));
        clearTimeout(s.idle);
        s.el.querySelector(".live").classList.remove("streaming");
        s.el.querySelector(".live").textContent =
          "Terminé · " + (payload.code ?? "");
        renderHeader();
      }
    });
    const env = await invoke("runtime");
    hasClient = !!env.webLogin;
    profileBadge();
    $(".version").textContent = env.version;
    if (env.smoke) {
      await detect();
      await go("home");
      await poll();
      const mounted =
        !!$("#cards") &&
        !!$("#manage") &&
        !!$(".heroCopy [data-do=create],.heroCopy [data-recent]");
      await go("setup");
      const ready =
        mounted &&
        clis.length === 6 &&
        all(".checklist>div").length === 4 &&
        all(".switch button").length === 4 &&
        !!$(".switch [data-page=qwen]") &&
        !!$(".switch [data-page=versions]");
      await go("qwen");
      const chatReady=!!$(".qa textarea") && !!$(".qa .qsend");
      await go("home");
      search();
      const enter = new KeyboardEvent("keydown", {
        key: "Enter",
        bubbles: true,
        cancelable: true,
      });
      $("#query").dispatchEvent(enter);
      await invoke("smoke_done", {
        ready: ready && chatReady && enter.defaultPrevented && !!$("#newProject"),
      });
      return;
    }
    updater.start(env.version).catch(notice);
    await go("home");
    if (saved("onboarding16") !== true) {
      try {
        await configureStudio(true);
      } catch (error) {
        notice(error);
      }
    } else {
      if (automatic()) await setServer(true);
      await Promise.all([
        detect(),
        automatic() ? verifyPlugin() : Promise.resolve(),
        poll(),
      ]);
    }
    void wakeTerminal();
    timer = setInterval(() => {
      vault.tick().catch(notice);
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
  if (configuring) return;
  if (!checking) poll().catch(notice);
  if (!diagnosing) detect().catch(notice);
});
boot();
