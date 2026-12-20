import { basename, escapeText as esc } from "./catalog.js";
import { mergeDialog, reviewDialog } from "./review.js";
export async function compile(source, name) {
  const { LuauState } = await import("luau-web");
  const state = await LuauState.createAsync();
  try {
    state.loadstring(source, name, true);
  } finally {
    state.destroy();
  }
}
export function timelines({
  invoke,
  open,
  saved,
  save,
  show,
  modal,
  notice,
  active,
  status,
  blocked,
  icon,
}) {
  const $ = (s) => document.querySelector(s),
    pref = (p) => "revisions:" + p;
  const read = (p) =>
    saved(pref(p)) || { author: "Moi", auto: false, vault: "" };
  let watch,
    busy = false,
    saving = false,
    backupNote = "",
    syncNote = "",
    counter = 0;
  const run = (project, op, options = {}) =>
    invoke("versions", { project, opts: { ...read(project), op, ...options } });
  function notes() {
    if ($("#watchCode"))
      $("#watchCode").textContent =
        watch?.p === active() ? "Arrêter le suivi" : "Suivre les fichiers";
    if ($("#watchNote"))
      $("#watchNote").textContent = syncNote || "Surveillance inactive";
    if ($("#backupNote")) $("#backupNote").textContent = backupNote;
    const button = $('[data-page="versions"]');
    button?.classList.toggle("monitoring", !!watch && active() === watch.p);
  }
  const message = (e) => String(e?.message || e);
  async function backup(p, manual) {
    if (saving || !p) return;
    saving = true;
    try {
      const r = await run(p, "save");
      if (active() !== p) return;
      backupNote = r.empty
        ? "Aucun fichier compatible."
        : r.unchanged
          ? "Aucun changement depuis ta dernière version."
          : "Version enregistrée · " + r.count + " fichiers";
      if (manual || r.count) await refresh(p);
    } catch (e) {
      backupNote = message(e);
      notice(backupNote);
    } finally {
      saving = false;
      notes();
    }
  }
  async function refresh(p) {
    const el = $("#revisionList");
    if (!el || p !== active()) return;
    try {
      const list = await run(p, "list");
      if (!el.isConnected) return;
      const merge = $("#mergeVersions");
      if (merge) {
        merge.hidden = list.length < 3;
        merge.onclick = () =>
          mergeDialog(list, {
            show,
            open,
            notice,
            run: (options) => run(p, "merge", options),
          });
      }
      el.innerHTML = list.length
        ? list
            .map(
              (v, i) =>
                `<div class="revision"><div><b>${esc(v.author)}</b> · ${esc(new Date(v.time).toLocaleString("fr-FR"))}<small>${v.count} fichiers · ${esc(v.id.slice(0, 8))}</small></div><button class="secondary" data-discuss="${i}">Notes</button><button class="secondary" data-compare="${i}">Comparer</button><button class="secondary" data-restore="${i}">Restaurer une copie</button></div>`,
            )
            .join("")
        : "<p>Les versions que tu enregistres apparaîtront ici.</p>";
      el.onclick = async (e) => {
        const b = e.target.closest("button");
        if (!b) return;
        const i = b.dataset.discuss ?? b.dataset.compare ?? b.dataset.restore;
        if (i === undefined) return;
        const id = list[i].id;
        try {
          if (b.dataset.discuss !== undefined) {
            const entries = await run(p, "comments", { id });
            if (!el.isConnected) return;
            show(
              "Notes · " + id.slice(0, 8),
              `<form id="addNote" class="speech"><p>${read(p).vault ? "Chaque note est visible par les membres du dossier partagé. Les noms sont déclaratifs." : "Ces notes restent dans ton historique local."}</p><label>Ajouter une note<textarea required maxlength="1200" name="text" placeholder="Ce qui a changé ou reste à vérifier"></textarea></label><button class="primary">${read(p).vault ? "Partager avec l’équipe" : "Enregistrer"}</button></form><section id="notesList"></section>`,
            );
            const notes = $("#notesList");
            const render = (items) =>
              (notes.innerHTML = items
                .map(
                  (v) =>
                    `<article class="runReport"><b>${esc(v.author)}</b> · ${esc(new Date(v.time).toLocaleString("fr-FR"))}<p class="vfDiff">${esc(v.text)}</p></article>`,
                )
                .join(""));
            render(entries);
            $("#addNote").onsubmit = async (ev) => {
              ev.preventDefault();
              const form = ev.target;
              const submit = form.querySelector("button");
              submit.disabled = true;
              try {
                const items = await run(p, "comment", {
                  id,
                  text: form.elements.text.value,
                });
                render(items);
                form.reset();
              } catch (e) {
                notice(e);
              } finally {
                submit.disabled = false;
              }
            };
            return;
          }
          if (b.dataset.compare !== undefined) {
            const changes = await run(p, "diff", { id });
            show(
              "Écarts avec ta copie",
              '<p>+ Ajout · ~ Modification · − Absence</p><pre class="vfDiff">' +
                esc(changes.join("\n") || "Contenu identique") +
                "</pre>",
            );
            return;
          }
          const parent = await open({
            directory: true,
            multiple: false,
            title: "Créer un nouveau dossier restauré dans…",
          });
          if (!parent || !el.isConnected) return;
          const result = await run(p, "restore", { parent, id });
          show(
            "Copie restaurée",
            `<p>Ton dossier original est intact. Vérifie le code reçu avant de l’exécuter.</p><pre class="vfDiff">${esc(parent)}\\${esc(result.name)}</pre>`,
          );
        } catch (e) {
          notice(e);
        }
      };
    } catch (e) {
      el.textContent = message(e);
    }
  }
  function stop(reason) {
    watch = null;
    syncNote = reason;
    notes();
  }
  async function tick() {
    const p = active(),
      state = status();
    if (
      !p ||
      (watch &&
        (p !== watch.p ||
          !state.connected ||
          !state.writes ||
          state.session !== watch.session ||
          state.studio !== watch.scene))
    ) {
      if (watch) stop("Suivi arrêté · projet ou scène modifié.");
      return;
    }
    if (++counter % 12 === 0 && read(p).auto) backup(p, false);
    if (!watch || busy || blocked()) return;
    const w = watch;
    busy = true;
    try {
      const files = await run(p, "scan");
      if (w !== watch || active() !== p) return;
      let pending = false;
      for (const [path, content] of Object.entries(files)) {
        const source = content.replace(/^\uFEFF/, "").replaceAll("\r\n", "\n");
        if (w.sent.get(path) === source) continue;
        if (w.stable.get(path) !== source) {
          w.stable.set(path, source);
          pending = true;
          continue;
        }
        if (!source.trim()) {
          w.sent.set(path, source);
          syncNote = "Fichier vide ignoré · " + path;
          continue;
        }
        await compile(source, path);
        if (
          w !== watch ||
          active() !== p ||
          blocked() ||
          status().session !== w.session
        )
          return;
        syncNote =
          (status().autonomous && status().grants?.includes("scripts")
            ? "Synchronisation · "
            : "Validation en attente · ") + path;
        notes();
        const result = await invoke("studio", {
          project: p,
          action: "sync_script",
          options: {
            session: w.session,
            projectKey: w.key,
            projectName: basename(p),
            path,
            source,
          },
        });
        if (w !== watch) return;
        w.sent.set(path, source);
        w.synced = true;
        syncNote = "Synchronisé · " + result.path;
        return;
      }
      if (pending) syncNote = "Vérification des modifications…";
      for (const path of w.sent.keys())
        if (!Object.hasOwn(files, path)) {
          w.sent.delete(path);
          w.stable.delete(path);
          syncNote = "Fichier retiré localement · copie Studio conservée";
        }
    } catch (e) {
      if (w === watch) {
        stop(message(e) + " · Relance le suivi après vérification.");
        notice(syncNote);
      }
    } finally {
      busy = false;
      notes();
    }
  }
  function page(p) {
    const opts = read(p);
    $("#other").innerHTML = `<section class="vault">
 <div class="vaulthead"><h1>Versions</h1><span class="space"></span><button class="secondary" id="reloadVault" title="Actualiser">${icon("RefreshCw")}</button><button class="primary" id="saveNow">${icon("Plus")} Enregistrer</button></div>
 <div class="vaultrow"><div><b>${opts.vault ? "Dossier partagé" : "Sur cet ordinateur"}</b><p>${esc(opts.vault || "Les sauvegardes restent hors de ton projet.")}</p><small id="backupNote"></small></div><button class="secondary" id="collab">${icon("Users")} Sauvegarde et équipe</button></div>
 <div class="vaultrow"><div><b>Kit de démarrage</b><p>Compteur de visites, notifications et utilitaires UI dans ForgeKit. Ajout local, sans écrasement.</p></div><button data-do="kit" class="secondary">${icon("Layers")} Ajouter le kit</button></div>
 <div class="vaultrow"><div><b>Code vers Studio</b><p>Fichiers Lua et Luau · selon tes autorisations IA</p><small id="watchNote"></small></div><button id="watchCode" class="secondary"></button></div>
 <div class="vaulthead"><h3>Historique ${opts.auto ? "· sauvegarde automatique" : ""}</h3><span class="space"></span><button class="secondary" id="reviewTests">Tests Studio</button><button class="secondary" id="mergeVersions" hidden>Fusionner</button></div><div id="revisionList"></div></section>`;
    $("#reviewTests").onclick = () =>
      reviewDialog({
        show,
        notice,
        modal,
        request: (options) =>
          invoke("studio", { action: "review", project: p, options }),
      }).catch(notice);
    const b = $("#watchCode");
    const update = () => {
      b.textContent =
        watch?.p === p ? "Arrêter le suivi" : "Suivre les fichiers";
      notes();
    };
    b.onclick = () => {
      if (watch?.p === p) {
        stop("Suivi arrêté");
        update();
        return;
      }
      const st = status();
      if (!st.connected || !st.writes || !st.session)
        return notice(
          "Connecte la scène et autorise les modifications dans Studio.",
        );
      let key = saved("codeid:" + p);
      if (!key) {
        key = crypto.randomUUID();
        save("codeid:" + p, key);
      }
      watch = {
        p,
        key,
        session: st.session,
        scene: st.studio,
        stable: new Map(),
        sent: new Map(),
      };
      syncNote = "Suivi actif · " + st.studio;
      update();
      tick();
    };
    $("#reloadVault").onclick = () => refresh(p);
    $("#saveNow").onclick = () => backup(p, true);
    $("#collab").onclick = () => {
      let vault = opts.vault;
      show(
        "Sauvegarde et équipe",
        `<form id="teamForm">
 <label>Ton nom dans l’historique<input required maxlength="40" id="signature" value="${esc(opts.author)}"></label>
 <div class="rights"><label><input id="autoBackup" type="checkbox" ${opts.auto ? "checked" : ""}>Sauvegarde automatique du projet actif</label></div>
 <div class="line"><button type="button" class="secondary" id="localVault">Local</button><button type="button" class="secondary" id="pickVault">Choisir un dossier synchronisé</button></div>
 <small id="targetFolder"></small>
 <p>Pour sauvegarder en ligne, choisis un dossier OneDrive dédié à ce jeu. Partage ce dossier avec ton équipe et sélectionnez-le chacun sur votre PC. Le fournisseur gère les droits et les transferts.</p>
 <p>Les versions incluent scripts, scènes et médias compatibles. Vérifie que le code ne contient aucun secret. Les fichiers sont lisibles par les membres du dossier.</p>
 <button class="primary">Appliquer</button></form>`,
      );
      const label = () =>
        ($("#targetFolder").textContent = vault || "Historique local privé");
      label();
      $("#localVault").onclick = () => {
        vault = "";
        label();
      };
      $("#pickVault").onclick = async () => {
        try {
          const path = await open({
            directory: true,
            multiple: false,
            title: "Dossier synchronisé réservé à ce jeu",
          });
          if (path && $("#targetFolder")) {
            vault = path;
            label();
          }
        } catch (e) {
          notice(e);
        }
      };
      $("#teamForm").onsubmit = (e) => {
        e.preventDefault();
        const author = $("#signature").value.trim();
        if (!author) return;
        save(pref(p), { author, vault, auto: $("#autoBackup").checked });
        modal.close();
        backupNote = "";
        page(p);
      };
    };
    update();
    refresh(p);
  }
  return {
    page,
    tick,
    live(p, session) {
      return watch?.p === p && watch.session === session
        ? watch.synced
          ? "synced"
          : "watching"
        : "off";
    },
    change() {
      stop("");
      backupNote = "";
    },
  };
}
