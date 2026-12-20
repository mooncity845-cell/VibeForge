import { sky } from "./sky.js";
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
    "L’IA travaille en autonomie",
    "Tous tes agents peuvent modifier la scène, synchroniser du code et tester le jeu sans validation répétée.",
  ],
];
export const permissionNote =
  "Le compte Roblox, les envois et les générations avec quota demandent toujours ton accord. Les terminaux gardent leurs propres autorisations.";
export const automaticNote =
  "Autorise les modifications dans le plugin. Pour le terminal officiel, tu peux approuver une fenêtre de Studio pour la session. Les agents peuvent recevoir les captures et les journaux.";
export function permissionCards(icon, automatic) {
  return cards(icon, "permission", modes, automatic ? "auto" : "manual");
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
    permission: auto ? "auto" : "manual",
  };
  const titles = [
    "Comment connecter Studio ?",
    "Avec quel agent commencer ?",
    "Qui valide les actions ?",
  ];
  const captions = [
    "Choisis comment VibeForge rejoint ta scène.",
    "Choisis l’assistant proposé à l’ouverture d’un projet.",
    "Décide jusqu’où tes agents peuvent aller dans Studio.",
  ];
  const stages = ["Roblox Studio", "Agent par défaut", "Autorisations"];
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
    .replace("0 0 960 340", "565 0 320 340");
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
  const update = () => {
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
          : permissionCards(icon, draft.permission === "auto");
    panel.innerHTML = `<small>CONFIGURATION  ·  0${step + 1} / 03</small><h1 id="vfQuestion" tabindex="-1">${titles[step]}</h1><p>${captions[step]}</p>${content}<p class="vfInfo" aria-live="polite"></p>`;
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
      dialog.close();
      dialog.remove();
      resolve(applied);
    }
    dialog.oncancel = (e) => {
      e.preventDefault();
      if (!busy) close(false);
    };
    prev.onclick = () => {
      if (!busy) {
        if (step) {
          step--;
          draw();
        } else close(false);
      }
    };
    panel.onchange = (e) => {
      draft[e.target.name] = e.target.value;
      update();
    };
    $("form").onsubmit = async (e) => {
      e.preventDefault();
      if (busy) return;
      if (step < 2) {
        step++;
        draw();
        return;
      }
      busy = true;
      for (const el of $("form").elements) el.disabled = true;
      try {
        await apply({ ...draft });
        close(true);
      } catch (e) {
        error.textContent = String(e?.message || e);
        for (const el of $("form").elements) el.disabled = false;
        busy = false;
      }
    };
    dialog.showModal();
    draw();
  });
}
