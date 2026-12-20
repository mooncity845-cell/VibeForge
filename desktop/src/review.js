import { escapeText as esc } from "./catalog.js";
const $ = (s) => document.querySelector(s);
export function mergeDialog(versions, { show, run, open, notice }) {
  const options = versions
    .map(
      (v) =>
        `<option value="${esc(v.id)}">${esc(v.author)} · ${esc(new Date(v.time).toLocaleString("fr-FR"))} · ${esc(v.id.slice(0, 8))}</option>`,
    )
    .join("");
  show(
    "Fusionner deux versions",
    `<form id="mergeForm"><p>Choisis la version de départ commune, puis les deux contributions enregistrées. Les changements non sauvegardés sont exclus.</p>${["Base commune", "Version A", "Version B"].map((label, i) => `<label>${label}<select required name="${["base", "left", "right"][i]}"><option value="">Choisir…</option>${options}</select></label>`).join("")}<button class="primary">Examiner les changements</button></form>`,
  );
  $("#mergeForm").onsubmit = async (e) => {
    e.preventDefault();
    const selected = Object.fromEntries(new FormData(e.target));
    if (new Set(Object.values(selected)).size !== 3)
      return notice("Choisis trois versions différentes.");
    try {
      const { changes, conflicts } = await run(selected);
      if (!$("#mergeForm")) return;
      show(
        "Vérifier la fusion",
        `<form id="resolveForm"><p>${changes.length} changement(s) automatique(s) · ${conflicts.length} conflit(s)</p>
 ${changes.length ? `<details><summary>Changements retenus</summary><pre class="vfDiff">${esc(changes.join("\n"))}</pre></details>` : ""}
 ${conflicts.map((f, i) => `<div class="conflict"><b>${esc(f.path)}</b><div class="sides">${["left", "right"].map((side, j) => `<label>Version ${j ? "B" : "A"}<pre class="vfDiff">${esc(f[side])}</pre></label>`).join("")}</div><select aria-label="Résoudre le conflit ${i + 1}" name="choice${i}" required><option value="">Choisir le fichier entier…</option><option value="left">Garder A</option><option value="right">Garder B</option></select></div>`).join("")}
 <p>La fusion sera créée dans un nouveau dossier. Vérifie les scripts avant de les lancer.</p><button class="primary">Créer la copie fusionnée</button></form>`,
      );
      $("#resolveForm").onsubmit = async (ev) => {
        ev.preventDefault();
        const data = new FormData(ev.target);
        const choices = Object.fromEntries(
          conflicts.map((c, i) => [c.path, data.get("choice" + i)]),
        );
        try {
          const parent = await open({
            directory: true,
            multiple: false,
            title: "Emplacement de la copie fusionnée",
          });
          if (!parent || !ev.target.isConnected) return;
          const r = await run({ ...selected, choices, parent });
          show(
            "Fusion terminée",
            `<p>Les versions d’origine sont intactes. Ouvre la copie pour vérifier le résultat.</p><pre class="vfDiff">${esc(parent)}\\${esc(r.name)}</pre>`,
          );
        } catch (e) {
          notice(e);
        }
      };
    } catch (e) {
      notice(e);
    }
  };
}
export function outputText(stream) {
  if (stream.error) return String(stream.error);
  const items = Array.isArray(stream.entries) ? stream.entries : [];
  return [
    stream.truncated &&
      "Historique incomplet · les événements les plus anciens ont expiré.",
    !items.length && "Aucune erreur ni alerte reçue.",
    ...items.map(
      (e) =>
        `#${e.seq} · ${e.level === "error" ? "Erreur" : "Alerte"} · ${e.message}`,
    ),
  ]
    .filter(Boolean)
    .join("\n");
}

export function geometryText(r) {
  const labels = {
    unanchoredParts: "Non ancrées",
    floatingCandidates: "Sans appui détecté",
    collisionPairs: "Intersections",
    zFightingCandidates: "Faces superposées",
  };
  return [
    `${r.checked} pièces examinées · ${r.partial ? "Résultat partiel" : "Dossier VibeForge"}`,
    ...Object.entries(labels).map(([k, v]) => `${v} · ${r[k]}`),
    "",
    ...(Array.isArray(r.issues) ? r.issues : []).map((i) =>
      [
        labels[i.kind],
        i.path,
        i.other,
        i.position?.map((n) => Number(n).toFixed(1)).join(", "),
      ]
        .filter(Boolean)
        .join(" · "),
    ),
  ].join("\n");
}

export async function reviewDialog({ show, request, notice, modal }) {
  const { checks = [], reports = [], images = [] } = await request({});
  const status = {
    PASS: "Critères automatiques réussis",
    FAIL: "Anomalie détectée",
    INCONCLUSIVE: "Vérification incomplète",
  };
  show(
    "Tests Studio",
    `<form id="reviewForm"><p>Ces critères sont transmis à l’assistant du projet. Coche toi-même ce que tu as vérifié. Le serveur conserve la liste et les trois derniers rapports jusqu’à son arrêt.</p>
 <button id="addRoute" class="secondary" type="button">Ajouter le parcours du commissariat</button><div id="checks"></div><div class="line"><button class="secondary" type="button" id="addCheck">+ Critère</button><button class="primary">Enregistrer</button></div></form>
 <h3>Rapports de la session</h3>${reports.length ? "" : "<p>Aucun test lancé pour ce projet.</p>"}
 ${reports.map((r, i) => `<details class="runReport" ${i ? "" : "open"}><summary>${status[r.verdict] || "À vérifier"} · ${esc(r.studio_id || "Studio")}</summary><p>${esc(r.error || "Les captures et les anciens messages de console restent à vérifier.")}</p>${r.pluginOutput ? `<details open><summary>Erreurs et alertes de VibeForge</summary><pre class="vfDiff">${esc(outputText(r.pluginOutput))}</pre></details>` : ""}${(r.steps || []).map((s) => `<details><summary>${esc(s.tool)} · ${esc(s.status)}</summary><pre class="vfDiff">${esc([s.expect && "Attendu · " + s.expect, s.reject && "Interdit · " + s.reject, ...(s.diagnostics || []), s.excerpt].filter(Boolean).join("\n"))}</pre></details>`).join("")}${i ? "" : '<div id="evidence"></div>'}</details>`).join("")}`,
  );
  for (const image of images) {
    if (
      !["image/png", "image/jpeg", "image/webp"].includes(image.mimeType) ||
      !$("#evidence")
    )
      continue;
    const img = new Image();
    img.alt = "Capture du dernier test Studio";
    img.src = "data:" + image.mimeType + ";base64," + image.data;
    $("#evidence").append(img);
  }
  const add = ({ text = "", done = false } = {}) => {
    if ($("#checks").children.length >= 40)
      return notice("Maximum de 40 critères.");
    const item = document.createElement("div");
    item.className = "checkItem";
    item.innerHTML = `<input type="checkbox" aria-label="Contrôlé" ${done ? "checked" : ""}><input aria-label="Critère" required maxlength="240" placeholder="Ex. La porte s’ouvre sans collision" value="${esc(text)}"><button type="button" class="secondary" aria-label="Retirer">×</button>`;
    const [check, input, remove] = item.children;
    input.oninput = () => (check.checked = false);
    remove.onclick = () => item.remove();
    $("#checks").append(item);
    return input;
  };
  checks.forEach(add);
  $("#addRoute").onclick = () => {
    const existing = new Set(
      [
        ...$("#checks").querySelectorAll("input[type=text],input:not([type])"),
      ].map((e) => e.value),
    );
    for (const text of [
      "Jour • capture depuis le parking avec horloge Studio, vérifier POLICE DEPARTMENT.",
      "En jeu • rejoindre l’accueil avec un avatar, contrôler les collisions et le passage de la porte.",
      "Intérieur • capture du hall, traverser les vestiaires, les archives et la sortie de service.",
      "Porte • ouvrir, refermer, écouter le verrou à proximité puis au-delà de sa portée.",
      "Nuit • vérifier l’heure et capturer la façade avec la balise active.",
      "Mobile • relever appareil, qualité, FPS et mémoire en jeu sur téléphone réel. Sinon indiquer non testé.",
    ])
      if (!existing.has(text)) add({ text });
  };
  $("#addCheck").onclick = () => add()?.focus();
  $("#reviewForm").onsubmit = async (e) => {
    e.preventDefault();
    const items = [...$("#checks").children]
      .map(({ children: [box, t] }) => ({
        text: t.value.trim(),
        done: box.checked,
      }))
      .filter((c) => c.text);
    try {
      await request({ checks: items });
      modal.close();
      notice("Critères enregistrés pour cette session.");
    } catch (err) {
      notice(err);
    }
  };
}
