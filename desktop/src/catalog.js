export const providers = {
  codex: "Codex",
  claude: "Claude Code",
  opencode: "OpenCode",
  grok: "Grok Build",
  agy: "Antigravity",
  powershell: "PowerShell",
};
export const modes = {
  "3d": { icon: "Box", ext: "GLB" },
  world: { icon: "Mountain", ext: "GLB" },
  "2d": { icon: "PanelsTopLeft", ext: "JSON" },
  animation: { icon: "PersonStanding", ext: "JSON" },
  vfx: { icon: "Sparkles", ext: "JSON" },
  sfx: { icon: "AudioLines", ext: "WAV" },
  music: { icon: "Music2", ext: "WAV" },
};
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
export function poseAt(frames, time, interpolateRotation) {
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
      position: (x.position || [0, 0, 0]).map(
        (v, i) => v + ((y.position?.[i] ?? 0) - v) * mix,
      ),
      rotation: interpolateRotation
        ? interpolateRotation(x.rotation, y.rotation, mix)
        : x.rotation.map((r, i) => r + (y.rotation[i] - r) * mix),
    };
  });
}
