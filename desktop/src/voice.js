export const languages = {
  fr: "Français",
  en: "English",
  es: "Español",
  de: "Deutsch",
  it: "Italiano",
  pt: "Português",
  nl: "Nederlands",
  pl: "Polski",
  ru: "Русский",
  uk: "Українська",
  tr: "Türkçe",
  ar: "العربية",
  he: "עברית",
  hi: "हिन्दी",
  bn: "বাংলা",
  id: "Bahasa Indonesia",
  vi: "Tiếng Việt",
  th: "ไทย",
  ja: "日本語",
  ko: "한국어",
  zh: "中文",
  sv: "Svenska",
  da: "Dansk",
  fi: "Suomi",
  el: "Ελληνικά",
};
export const oneLine = (text) =>
  text.replace(/[\x00-\x1f\x7f-\x9f\u2028\u2029]/g, " ").trim();
export function encode(samples) {
  const bytes = new Uint8Array(samples.length * 2),
    view = new DataView(bytes.buffer);
  for (let i = 0; i < samples.length; i++)
    view.setInt16(
      i * 2,
      Math.round(Math.max(-1, Math.min(1, samples[i])) * 32767),
      true,
    );
  let s = "";
  for (let i = 0; i < bytes.length; i += 16384)
    s += String.fromCharCode(...bytes.subarray(i, i + 16384));
  return btoa(s);
}
export async function voice(s, { show, modal, invoke, notice, saved, save }) {
  const $ = (q) => modal.querySelector(q);
  show(
    "Dicter une consigne",
    `<div class="speech">
 <select aria-label="Langue" id="language">${Object.entries(languages)
   .map(([k, l]) => `<option value="${k}">${l}</option>`)
   .join("")}</select>
 <button class="secondary wide" disabled id="record">Vérification…</button>
 <p id="micState">Ton micro reste éteint jusqu’au clic. La dictée est traitée sur ce PC.</p>
 <textarea dir="auto" id="draft" rows="5" placeholder="Relis la consigne ici. Tu peux aussi utiliser Windows + H."></textarea>
 <button class="primary wide" id="paste">Insérer sans envoyer</button></div>`,
  );
  const button = $("#record"),
    lang = $("#language"),
    draft = $("#draft"),
    hint = $("#micState");
  lang.value = saved("voiceLang") || "fr";
  const run = (action, pcm = "") =>
    invoke("voice_input", { action, lang: lang.value, pcm });
  let context,
    stream,
    processor,
    timeout,
    clips = [],
    count = 0,
    ready = false,
    closed = false;
  const release = () => {
    clearTimeout(timeout);
    processor?.disconnect();
    stream?.getTracks().forEach((t) => t.stop());
    context?.close().catch(() => {});
    context = null;
    stream = null;
    processor = null;
  };
  modal.addEventListener(
    "close",
    () => {
      closed = true;
      release();
    },
    { once: true },
  );
  const ok = () => !closed && button.isConnected && modal.open;
  const reset = () => {
    button.disabled = false;
    lang.disabled = false;
    button.textContent = ready
      ? "Démarrer la dictée"
      : "Télécharger la dictée locale · 82 Mo";
  };
  $("#paste").onclick = () => {
    const line = oneLine(draft.value);
    if (!line || !s.ready || s.ended)
      return notice("Vérifie le texte et le terminal.");
    modal.close();
    s.term.paste(line);
    s.term.focus();
  };
  try {
    ready = await run("check");
    if (!ready)
      hint.textContent =
        "Téléchargement facultatif depuis GitHub et Hugging Face. Whisper Tiny fonctionne ensuite en local, jusqu’à 60 secondes par prise.";
    reset();
  } catch (e) {
    hint.textContent = String(e);
  }
  button.onclick = async () => {
    button.disabled = true;
    lang.disabled = true;
    try {
      if (!ready) {
        button.textContent = "Téléchargement…";
        ready = await run("install");
        hint.textContent = "Dictée prête. Aucun son n’a été enregistré.";
        return;
      }
      if (stream) {
        release();
        button.textContent = "Transcription…";
        const samples = new Float32Array(count);
        let i = 0;
        for (const arr of clips) {
          samples.set(arr, i);
          i += arr.length;
        }
        clips = [];
        const text = await run(
          "transcribe",
          encode(samples.subarray(0, 960000)),
        );
        if (ok()) {
          draft.value = oneLine(draft.value + " " + text);
          draft.focus();
          hint.textContent = "Vérifie la transcription avant de l’insérer.";
        }
        return;
      }
      save("voiceLang", lang.value);
      context = new AudioContext({ sampleRate: 16000 });
      await context.resume();
      if (!ok()) {
        release();
        return;
      }
      stream = await navigator.mediaDevices.getUserMedia({
        audio: { channelCount: 1, echoCancellation: true },
      });
      if (!ok()) {
        release();
        return;
      }
      clips = [];
      count = 0;
      const source = context.createMediaStreamSource(stream);
      processor = context.createScriptProcessor(4096, 1, 1);
      processor.onaudioprocess = (e) => {
        if (!stream || count >= 960000) return;
        const clip = e.inputBuffer.getChannelData(0).slice();
        clips.push(clip);
        count += clip.length;
        hint.textContent =
          "Micro actif · " +
          Math.min(60, Math.floor(count / 16000)) +
          " / 60 s";
      };
      source.connect(processor);
      processor.connect(context.destination);
      button.disabled = false;
      button.textContent = "Arrêter et transcrire";
      timeout = setTimeout(() => button.click(), 60000);
    } catch (e) {
      release();
      hint.textContent = String(e?.message || e);
    } finally {
      if (!stream && ok()) reset();
    }
  };
}
