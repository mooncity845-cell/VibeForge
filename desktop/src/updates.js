import { escapeText as esc } from "./catalog.js";
const $ = (s) => document.querySelector(s);
const pref = "autoUpdates";
export function updates({
  invoke,
  listen,
  saved,
  save,
  show,
  modal,
  notice,
  active,
}) {
  let installed = "",
    state = "idle",
    progress = 0,
    ready = null,
    error = "",
    history = [],
    last = "",
    auto = saved(pref) !== false;
  const badge = $("#updates");
  const busy = () => ["checking", "getting", "installing"].includes(state);
  function paint() {
    const status = {
      idle: "Vérification manuelle",
      checking: "Recherche de mises à jour…",
      getting:
        progress === 100
          ? "Contrôle du fichier…"
          : "Téléchargement · " + progress + " %",
      installing: "Redémarrage en cours…",
      current: "VibeForge est à jour",
      ready: "Version " + (ready?.version || "") + " prête",
      error: "Vérification impossible",
    }[state];
    badge.hidden = !(ready || state === "getting");
    badge.textContent =
      state === "getting"
        ? "Mise à jour · " + progress + " %"
        : "Mise à jour prête";
    const panel = $("#updatePanel");
    if (!panel) return;
    panel.querySelector("strong").textContent = status;
    panel.querySelector("small").textContent =
      error ||
      (ready
        ? `Signature vérifiée · ${(ready.bytes / 1e6).toFixed(1)} Mo`
        : last
          ? "Dernière vérification à " + last
          : "Version installée · " + installed);
    const bar = panel.querySelector("progress");
    bar.hidden = state !== "getting";
    bar.value = progress;
    $("#recheck").disabled = busy();
    $("#installUpdate").hidden = !ready;
    $("#installUpdate").disabled = busy();
    $("#releaseHistory").innerHTML =
      history
        .map(
          (r) =>
            `<article><b>${esc(r.version)}</b><time>${esc(r.date.slice(0, 10))}</time><p>${esc(r.notes || "Mise à jour de VibeForge.")}</p></article>`,
        )
        .join("") ||
      "<p>L’historique s’affichera après la première vérification.</p>";
  }
  async function check(manual = false) {
    if (busy() || !installed || (!manual && !auto)) return;
    state = "checking";
    error = "";
    progress = 0;
    paint();
    try {
      const result = await invoke("check_updates");
      history = result.history;
      last = new Date().toLocaleTimeString("fr-FR", {
        hour: "2-digit",
        minute: "2-digit",
      });
      const fresh = result.ready && result.version !== ready?.version;
      ready = result.ready ? result : null;
      state = ready ? "ready" : "current";
      if (fresh && !modal.open && !document.querySelector("#approval[open]"))
        notice("Mise à jour prête · Redémarre quand tu veux.");
    } catch (e) {
      state = "error";
      error = String(e?.message || e);
    }
    paint();
  }
  function install() {
    if (!ready || busy()) return;
    if (active())
      return notice("Ferme tes terminaux avant de redémarrer VibeForge.");
    const version = ready.version;
    show(
      "Redémarrer VibeForge ?",
      `<p>La version ${esc(version)} est prête. Enregistre ton travail avant de continuer. Tes projets restent sur le disque.</p><p>Le plugin sera actualisé au démarrage. Si Studio est ouvert, relance-le ensuite.</p><div class="line"><button class="secondary" data-do="dismiss" autofocus>Plus tard</button><button id="restartNow" class="primary">Installer et redémarrer</button></div>`,
    );
    $("#restartNow").onclick = async () => {
      if (busy()) return;
      modal.close();
      state = "installing";
      error = "";
      paint();
      try {
        await invoke("apply_update", { version });
      } catch (e) {
        state = "ready";
        error = String(e?.message || e);
        paint();
        notice(error);
      }
    };
  }
  return {
    async start(version) {
      installed = version;
      await listen("vf-update-progress", ({ payload }) => {
        if (state !== "checking" && state !== "getting") return;
        state = "getting";
        progress = payload.percent;
        paint();
      });
      setTimeout(() => check(), 2300);
      setInterval(() => check(), 3 * 60 * 60 * 1000);
    },
    page(el) {
      el.innerHTML = `<h1>Mises à jour</h1><p>VibeForge ${esc(installed)} · Windows x64</p>
     <section id="updatePanel" aria-live="polite"><strong></strong><small></small><progress max="100" aria-label="Téléchargement" hidden></progress><div class="line"><button class="primary" id="installUpdate" hidden>Redémarrer</button><button class="secondary" id="recheck">Vérifier maintenant</button></div></section>
     <label class="control autoUpdates"><input type="checkbox" id="automatic" ${auto ? "checked" : ""}> Télécharger automatiquement les mises à jour</label>
     <p>Vérification au démarrage puis toutes les trois heures. Tu choisis quand redémarrer. Le téléchargement en cours peut se terminer si tu désactives cette option.</p><h3>Historique des versions</h3><div id="releaseHistory"></div>`;
      $("#automatic").onchange = (e) => {
        auto = e.target.checked;
        save(pref, auto);
        if (auto) check();
      };
      $("#recheck").onclick = () => check(true);
      $("#installUpdate").onclick = install;
      paint();
    },
  };
}
