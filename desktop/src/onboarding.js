import { sky } from "./constellation.js";
import { providers, escapeText as esc } from "./catalog.js";
import "./onboarding.css";

const modes = [
  [
    "manual",
    "UserRound",
    "Je valide chaque demande",
    "Vérifie les modifications, tests et accès aux journaux avant de les lancer.",
  ],
  [
    "auto",
    "Sparkles",
    "Je sélectionne les actions automatiques",
    "Seules les catégories cochées peuvent passer sans confirmation.",
  ],
];
export const permissionNote =
  "Le compte Roblox, les envois et les générations avec quota demandent toujours ton accord. Les terminaux gardent leurs propres autorisations.";
export const automaticNote =
  "Les écritures exigent le droit de modifier la scène. Les tests nécessitent aussi l’approbation de la fenêtre Studio.";
export const grants = [
  ["build", "Créer des objets, des interfaces et des effets"],
  ["selection", "Modifier la sélection épinglée"],
  ["scripts", "Créer et synchroniser des scripts"],
  ["logs", "Lire les journaux de Studio"],
  ["tests", "Tester, simuler les entrées et capturer l’écran"],
];
export const validActions = (values) =>
  grants
    .map(([key]) => key)
    .filter((key) => Array.isArray(values) && values.includes(key));
export const readActions = (el) =>
  validActions(
    Array.from(el.querySelectorAll("[name=grant]:checked"), (n) => n.value),
  );
export function permissionCards(icon, automatic, actions = []) {
  return (
    cards(icon, "permission", modes, automatic ? "auto" : "manual") +
    `<fieldset class="grantList" ${automatic ? "" : "hidden"}><legend>Actions autorisées</legend>${grants.map(([key, label]) => `<label><input type="checkbox" name="grant" value="${key}" ${actions.includes(key) ? "checked" : ""}>${label}</label>`).join("")}</fieldset>`
  );
}
function cards(icon, group, values, selected) {
  return `<div class="vfChoices">${values
    .map(
      ([id, glyph, title, text]) => `<label>
   <input type="radio" name="${group}" value="${esc(id)}" ${id === selected ? "checked" : ""}>
   <span class="vfGlyph">${icon(glyph, 20)}</span><span class="vfCopy"><b>${esc(title)}</b><small>${esc(text)}</small></span><i>${icon("Check", 14)}</i>
 </label>`,
    )
    .join("")}</div>`;
}
export function configure({
  icon,
  logo,
  installed,
  clis,
  agent,
  auto,
  actions,
  verify,
  status,
  online,
  apply,
  first,
}) {
  const dialog = document.createElement("dialog");
  dialog.className = "vfIntro";
  dialog.setAttribute("aria-labelledby", "vfQuestion");
  const agents = clis.filter(
    (c) =>
      c.installed && c.id !== "powershell" && Object.hasOwn(providers, c.id),
  );
  const draft = {
    connection: online
      ? installed.terminalOnly
        ? "terminal"
        : "both"
      : "offline",
    agent: agents.find((c) => c.id === agent)?.id || agents[0]?.id || "later",
    actions: [...actions],
    permission: auto ? "auto" : "manual",
  };
  const titles = [
    "Comment connecter Studio ?",
    "Avec quel agent commencer ?",
    "Qui valide les actions ?",
    "Ton espace de création",
  ];
  const captions = [
    "Choisis comment VibeForge rejoint ta scène.",
    "Choisis l’assistant proposé à l’ouverture d’un projet.",
    "Décide jusqu’où tes agents peuvent aller dans Studio.",
    "Tu peux commencer localement, même si Studio est fermé.",
  ];
  const stages = [
    "Roblox Studio",
    "Agent par défaut",
    "Autorisations",
    "Vérification",
  ];
  const links = [
    [
      "both",
      "Layers",
      "Plugin et terminal",
      "VibeForge installe son plugin et démarre le terminal officiel s’il est disponible.",
    ],
    [
      "terminal",
      "Prompt",
      "Terminal seul",
      installed.terminalOnly
        ? "Utilise le serveur officiel sans plugin VibeForge."
        : "Désactive le plugin VibeForge. La sélection épinglée et la synchronisation du code ne seront plus disponibles.",
    ],
    [
      "offline",
      "FolderOpen",
      "Travailler hors connexion",
      "Garde la liaison en pause et crée tes fichiers localement.",
    ],
  ];
  const illustration = sky()
    .replaceAll("vf-", "intro-")
    .replace("0 0 960 340", "495 0 340 340");
  dialog.innerHTML = `<div class="vfJourney"><aside><div class="vfMark">${logo} VibeForge</div><ol>${stages.map((s, i) => `<li><span>${i + 1}</span>${s}</li>`).join("")}</ol><div class="vfArt">${illustration}</div></aside><form>
 <div class="vfPanel"></div><div class="vfError" role="alert"></div>
 <div class="vfBottom"><button type="button" class="vfPrev"></button><button type="submit" class="primary vfNext"></button></div>
 </form></div>`;
  document.body.append(dialog);
  const $ = (s) => dialog.querySelector(s);
  const panel = $(".vfPanel"),
    next = $(".vfNext"),
    prev = $(".vfPrev"),
    error = $(".vfError");
  let step = 0,
    busy = false;
  let checkTimer,
    verification = "Vérification des moteurs…";
  const review = () => {
    const rows = status();
    rows.push(["Moteurs locaux", verification]);
    $(".vfVerify").innerHTML = rows
      .map(([k, v]) => `<div><span>${esc(k)}</span><b>${esc(v)}</b></div>`)
      .join("");
  };
  const update = () => {
    if (step === 3) {
      next.innerHTML = `${icon("Plus")} Nouveau projet`;
      prev.textContent = "Aller à l’accueil";
      $(".vfInfo").textContent =
        "Un nouveau projet commence par un dossier vide.";
      review();
      return;
    }
    const custom = draft.permission === "auto";
    if (step === 2) $(".grantList").hidden = !custom;
    next.disabled = step === 2 && custom && !draft.actions.length;
    next.innerHTML =
      step === 2
        ? `${draft.permission === "auto" ? "Activer l’autonomie" : "Terminer"} ${icon("Check")}`
        : `Continuer ${icon("ArrowRight")}`;
    $(".vfInfo").textContent =
      step === 0
        ? draft.connection === "terminal"
          ? (installed.mcp
              ? "Serveur MCP détecté."
              : "Serveur MCP non détecté. Active-le dans l’Assistant de Studio.") +
            (!installed.terminalOnly
              ? " Le plugin géré sera sauvegardé puis retiré. Relance Studio après validation."
              : "")
          : draft.connection === "offline"
            ? "Tu pourras activer la connexion depuis l’accueil."
            : (installed.installed
                ? "Roblox Studio détecté."
                : "Roblox Studio non détecté.") +
              " La scène s’ouvre en lecture seule."
        : step === 1
          ? "Les abonnements et les connexions restent gérés par chaque fournisseur."
          : (draft.permission === "auto" ? automaticNote + " " : "") +
            permissionNote;
  };
  const draw = () => {
    dialog.querySelectorAll("li").forEach((li, i) => {
      li.classList.toggle("passed", i < step);
      li.setAttribute("aria-current", step === i ? "step" : "false");
      li.firstElementChild.innerHTML =
        i < step ? icon("Check", 15) : String(i + 1);
    });
    let content =
      step === 0
        ? cards(icon, "connection", links, draft.connection)
        : step === 1
          ? `<div class="vfAgents">${cards(icon, "agent", [...agents.map((c) => [c.id, "Prompt", providers[c.id], "Installé sur ce PC"]), ["later", "ArrowRight", "Choisir plus tard", agents.length ? "Garder la sélection automatique." : "Aucun agent détecté. Tu pourras en installer un plus tard."]], draft.agent)}</div>`
          : step === 2
            ? permissionCards(icon, draft.permission === "auto", draft.actions)
            : `<div class="vfVerify" aria-live="polite"></div>`;
    panel.innerHTML = `<small>CONFIGURATION  ·  0${step + 1} / 04</small><h1 id="vfQuestion" tabindex="-1">${titles[step]}</h1><p>${captions[step]}</p>${content}<p class="vfInfo" aria-live="polite"></p>`;
    prev.textContent = step
      ? "Retour"
      : first
        ? "Garder les réglages actuels"
        : "Annuler";
    error.textContent = "";
    update();
    $("#vfQuestion").focus({ preventScroll: true });
    dialog.scrollTop = 0;
  };
  return new Promise((resolve) => {
    function close(applied) {
      clearInterval(checkTimer);
      dialog.close();
      dialog.remove();
      resolve(applied);
    }
    dialog.oncancel = (e) => {
      e.preventDefault();
      if (!busy) close(step === 3);
    };
    prev.onclick = () => {
      if (!busy) {
        if (step === 3) return close(true);
        if (step) {
          step--;
          draw();
        } else close(false);
      }
    };
    panel.onchange = (e) => {
      if (e.target.name === "grant") draft.actions = readActions(panel);
      else draft[e.target.name] = e.target.value;
      update();
    };
    $("form").onsubmit = async (e) => {
      e.preventDefault();
      if (busy) return;
      if (step === 3) return close("create");
      if (step < 2) {
        step++;
        draw();
        return;
      }
      busy = true;
      for (const el of $("form").elements) el.disabled = true;
      next.textContent = "Configuration…";
      try {
        await apply({ ...draft });
        busy = false;
        if (!first) return close(true);
        step = 3;
        prev.disabled = false;
        next.disabled = false;
        draw();
        checkTimer = setInterval(review, 1600);
        verify()
          .then((msg) => {
            verification = msg;
          })
          .catch(() => {
            verification = "Vérification indisponible";
          })
          .finally(() => {
            if (dialog.open) review();
          });
      } catch (e) {
        error.textContent = String(e?.message || e);
        for (const el of $("form").elements) el.disabled = false;
        busy = false;
        update();
      }
    };
    dialog.showModal();
    draw();
  });
}
