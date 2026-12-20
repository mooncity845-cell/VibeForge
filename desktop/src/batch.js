import { escapeText as esc, modes } from "./catalog.js";
const validId = (x) =>
  /^[1-9]\d{0,15}$/.test(String(x)) && Number.isSafeInteger(Number(x));
export function nextReceipt(reply) {
  if (reply.error)
    throw Error(reply.error.message || "Import refusé par Roblox.");
  const asset =
    reply.response?.assetId ??
    reply.response?.path?.match(/^assets\/(\d+)$/)?.[1];
  if (validId(asset)) return { asset: String(asset) };
  const operation = (reply.operation || reply.path || "").match(
    /(?:^|\/)operations\/([\w-]+)$/,
  )?.[1];
  if (operation && !reply.done) return { operation };
  throw Error("Aucun identifiant confirmé. Vérifie l’import dans Roblox.");
}
// Preserve the operation before polling. An ambiguous timeout never retries a POST.
export async function insertOne(row, request, load, save) {
  const { id, assetId, ...placement } = row;
  let receipt = load(id) || {};
  if (assetId) {
    if (!validId(assetId)) throw Error("ID Roblox numérique requis.");
    receipt = { asset: assetId };
    save(id, receipt);
  }
  if (!receipt.asset) {
    if (receipt.uncertain)
      throw Error(
        "Vérifie Roblox puis saisis l’ID ou confirme un nouvel envoi.",
      );
    const pending = receipt.operation;
    if (!pending) save(id, { uncertain: true });
    const reply = await request(pending ? "batch_operation" : "batch_upload", {
      id: pending || id,
    });
    receipt = nextReceipt(reply);
    save(id, receipt);
    if (!receipt.asset) return "En traitement · reprendre pour vérifier";
  }
  const r = await request("place_import", {
    ...placement,
    sourceId: id,
    assetId: receipt.asset,
  });
  if (!["existing", "inserted"].includes(r?.status) || !r.path)
    throw Error("Placement non confirmé.");
  return (r.status === "existing" ? "Déjà présent · " : "Inséré · ") + r.path;
}
export function batchView({
  items,
  project,
  host,
  invoke,
  status,
  saved,
  save,
}) {
  const key = "imports19:" + project;
  const load = (id) => saved(key)?.[id];
  const store = (id, receipt) => save(key, { ...saved(key), [id]: receipt });
  const field = (title, value, min, max) =>
    `<label>${title}<input type="number" step="any" value="${value}" min="${min}" max="${max}" required></label>`;
  host.innerHTML = `<form class="batch"><h2>Importer dans Studio</h2>
  <p>Chaque envoi sur ton compte demande ton accord. Si tu as déjà un identifiant Roblox, indique-le pour éviter un nouvel envoi.</p>
  <label>Workspace / VibeForge / <input id="destination" value="Imports" required maxlength="45" pattern="[A-Za-z0-9_ \\-]+"></label>
  <div class="topview"><svg role="img" aria-label="Vue de dessus X et Z" viewBox="0 0 480 120"></svg><small></small></div>
  <p>Positions du pivot en studs (−10 000 à 10 000). Échelle des modèles de 0,01 à 100. Les rectangles indiquent les dimensions locales estimées, les cercles les sources audio.</p>
  <fieldset>${items
    .map(
      (a, i) => `<article>
  <label><input type="checkbox" ${i < 12 ? "checked" : ""}> ${i + 1} · ${esc(a.name)} · ${modes[a.kind].ext}</label>
  <div class="line">${["X", "Y", "Z"].map((t) => field(t, 0, -10000, 10000)).join("")}
  ${modes[a.kind].ext === "GLB" ? field("Échelle ×", 1, 0.01, 100) : ""}
  <label>ID Roblox<input type="text" inputmode="numeric" pattern="[1-9][0-9]{0,15}" placeholder="Importer" value="${esc(load(a.id)?.asset || "")}"></label></div>
  <output>${load(a.id)?.operation ? "En attente de Roblox" : ""}</output>
  <button type="button" class="reset" hidden>J’ai vérifié sur Roblox, autoriser un nouvel essai</button></article>`,
    )
    .join("")}</fieldset>
  <button class="primary" type="submit">Importer la sélection</button><p aria-live="polite"></p></form>`;
  const form = host.querySelector("form"),
    destination = form.querySelector("#destination");
  const list = Array.from(form.querySelectorAll("article"));
  const output = form.lastElementChild,
    submit = form.querySelector("[type=submit]");
  function rows() {
    return list.flatMap((el, i) => {
      if (!el.querySelector("[type=checkbox]").checked) return [];
      const [x, y, z, scale = 1] = Array.from(
        el.querySelectorAll("[type=number]"),
        (n) => n.valueAsNumber,
      );
      const asset = items[i],
        bounds = asset.payload?.qc?.bounds;
      const half = (k) =>
        ((Math.abs(bounds?.[1]?.[k] - bounds?.[0]?.[k]) || 0) * scale) / 2;
      return [
        {
          el,
          i,
          x,
          z,
          w: half(0),
          d: half(2),
          data: {
            id: asset.id,
            kind: modes[asset.kind].ext === "GLB" ? "model" : "audio",
            assetId: el.querySelector("[type=text]").value,
            position: [x, y, z],
            scale,
            folder: destination.value.trim(),
          },
        },
      ];
    });
  }
  function draw() {
    const visible = rows().filter((r) =>
      [r.x, r.z, r.w, r.d].every(Number.isFinite),
    );
    const k =
      52 /
      Math.max(
        6,
        ...visible.flatMap((r) => [
          (Math.abs(r.x) + r.w) / 4,
          Math.abs(r.z) + r.d,
        ]),
      );
    const spots = new Map();
    for (const { x, z, i } of visible) {
      const px = Math.round(240 + x * k),
        py = Math.round(60 + z * k);
      const key = Math.round(px / 25) + "," + Math.round(py / 15);
      if (!spots.has(key)) spots.set(key, { px, py, n: [] });
      spots.get(key).n.push(i + 1);
    }
    form.querySelector("svg").innerHTML =
      '<path d="M0 60H480M240 0V120" stroke="#525471"/><text x="458" y="52" fill="white">X</text><text x="245" y="116" fill="white">Z</text>' +
      visible
        .map(
          ({ x, z, i, w, d }) =>
            `<g transform="translate(${240 + x * k},${60 + z * k})" fill="#8064ff66" stroke="#b09bff">${w && d ? `<rect x="${-w * k}" y="${-d * k}" width="${2 * w * k}" height="${2 * d * k}"/>` : '<circle r="5"/>'}</g>`,
        )
        .join("") +
      Array.from(
        spots.values(),
        ({ px, py, n }) =>
          `<text x="${px + 5}" y="${Math.max(11, py - 5)}" stroke="#181825" stroke-width="2" paint-order="stroke" fill="white">${n.length > 3 ? n.length + "×" : n.join(",")}</text>`,
      ).join("");
    form.querySelector(".topview small").textContent =
      visible.length +
      " sélection(s) · largeur de la vue " +
      (480 / k).toFixed(1) +
      " studs";
    submit.disabled = !visible.length;
  }
  list.forEach((el, i) => {
    const reset = el.querySelector(".reset");
    reset.hidden = !load(items[i].id)?.uncertain;
    reset.onclick = () => {
      store(items[i].id, null);
      reset.hidden = true;
      el.querySelector("output").textContent = "Nouvel envoi à confirmer";
    };
  });
  form.oninput = draw;
  draw();
  form.onsubmit = async (e) => {
    e.preventDefault();
    if (submit.disabled) return;
    const queue = rows(),
      session = status().session;
    const request = (action, options) => {
      const s = status();
      if (
        !host.isConnected ||
        form.parentElement !== host ||
        !s.connected ||
        s.session !== session ||
        !s.writes ||
        !(s.protocol >= 4)
      )
        throw Error(
          "Vérifie le projet, le plugin à jour et les droits de modification.",
        );
      return invoke("studio", { action, project, options });
    };
    if (new TextEncoder().encode(destination.value).length > 64)
      return (output.textContent = "Nom de dossier trop long.");
    if (!destination.value.trim())
      return (output.textContent = "Nom de dossier requis.");
    if (!status().connected || !status().writes || !(status().protocol >= 4))
      return (output.textContent =
        "Ouvre la scène en mode édition avec le plugin à jour.");
    form.querySelector("fieldset").disabled =
      destination.disabled =
      submit.disabled =
        true;
    let done = 0;
    try {
      for (const { el, data } of queue) {
        output.textContent = `Traitement · ${done + 1} / ${queue.length}`;
        const line = el.querySelector("output");
        line.textContent = "En attente de confirmation…";
        try {
          const result = await insertOne(
            { ...data, session },
            request,
            load,
            store,
          );
          line.textContent = result;
          if (!load(data.id)?.asset) break;
          el.querySelector("[type=checkbox]").checked = false;
          done++;
        } catch (error) {
          line.textContent = String(error);
          el.querySelector(".reset").hidden = !(
            load(data.id)?.uncertain || load(data.id)?.operation
          );
          break;
        } finally {
          el.querySelector("[type=text]").value = load(data.id)?.asset || "";
        }
      }
      output.textContent = `${done} / ${queue.length} placements confirmés`;
      submit.textContent =
        done === queue.length ? "Importer la sélection" : "Reprendre l’import";
    } finally {
      form.querySelector("fieldset").disabled = destination.disabled = false;
      draw();
    }
  };
}
