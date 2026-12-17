export const providers = {
  codex: "Codex",
  claude: "Claude Code",
  opencode: "OpenCode",
  grok: "Grok Build",
  agy: "Antigravity",
  powershell: "PowerShell",
};
export const modes = {
  "3d": {
    name: "Modèle 3D",
    icon: "Box",
    presets: {
      building: "Bâtiment",
      pillar: "Colonne",
      arch: "Arche",
      sphere: "Sphère",
      crate: "Caisse",
    },
    fields: ["width", "height", "depth", "floors", "color"],
    ext: "GLB",
  },
  world: {
    name: "Terrain",
    icon: "Mountain",
    presets: { terrain: "Relief" },
    fields: ["width", "depth", "height", "seed", "resolution"],
    ext: "GLB",
  },
  "2d": {
    name: "Interface 2D",
    icon: "PanelsTopLeft",
    presets: {
      hud: "Barre de vie",
      menu: "Menu principal",
      inventory: "Inventaire",
    },
    fields: ["color"],
    ext: "JSON",
  },
  animation: {
    name: "Animation",
    icon: "PersonStanding",
    presets: { wave: "Saluer", walk: "Marche", idle: "Repos" },
    fields: ["rig", "duration"],
    ext: "JSON",
  },
  vfx: {
    name: "Particules",
    icon: "Sparkles",
    presets: { magic: "Éclats", smoke: "Fumée", sparks: "Étincelles" },
    fields: ["color", "rate", "speed", "lifetime"],
    ext: "JSON",
  },
  sfx: {
    name: "Bruitages",
    icon: "AudioLines",
    presets: { laser: "Laser", click: "Clic", wind: "Vent", impact: "Impact" },
    fields: ["duration", "volume"],
    ext: "WAV",
  },
  music: {
    name: "Musique",
    icon: "Music2",
    presets: { ambient: "Ambiance", arcade: "Arcade", tension: "Suspense" },
    fields: ["duration", "bpm", "volume"],
    ext: "WAV",
  },
};
export const fields = {
  width: ["Largeur", 8, 1, 100, 1],
  height: ["Hauteur", 9, 1, 80, 1],
  depth: ["Profondeur", 6, 1, 100, 1],
  floors: ["Niveaux", 3, 1, 12, 1],
  seed: ["Graine", 7, 0, 100000, 1],
  resolution: ["Résolution", 40, 8, 96, 1],
  duration: ["Durée (s)", 2, 0.5, 12, 0.1],
  rate: ["Débit / s", 30, 1, 100, 1],
  speed: ["Vitesse", 4, 0.2, 15, 0.1],
  lifetime: ["Vie (s)", 1.3, 0.2, 5, 0.1],
  volume: ["Volume", 0.6, 0, 1, 0.05],
  bpm: ["Tempo (BPM)", 100, 50, 180, 1],
};
export const rgb = (hex) =>
  [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
export const escapeText = (t) =>
  String(t ?? "").replace(
    /[<>&"']/g,
    (x) =>
      ({ "<": "&lt;", ">": "&gt;", "&": "&amp;", '"': "&quot;", "'": "&#39;" })[
        x
      ],
  );
export const basename = (p) =>
  p?.split(/[\\/]/).filter(Boolean).at(-1) || "Projet";
export function poseAt(frames, time) {
  const end = frames.findIndex((x) => x.time >= time);
  if (end < 0) return frames.at(-1).poses;
  if (end === 0) return frames[0].poses;
  const a = frames[end - 1],
    b = frames[end],
    mix = (time - a.time) / (b.time - a.time || 1);
  return a.poses.map((x) => {
    const y = b.poses.find((p) => p.name === x.name) || x;
    return {
      ...x,
      rotation: x.rotation.map((r, i) => r + (y.rotation[i] - r) * mix),
    };
  });
}
