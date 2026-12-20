export function sceneName(status) {
  return (
    String(status.studio || "")
      .replace(/\s·\s\d+$/, "")
      .trim() || "Roblox Studio"
  );
}
export function studioLabel(status, error) {
  if (status.connected)
    return (
      sceneName(status) +
      (status.writes === true
        ? " · Modifications autorisées"
        : status.protocol >= 5
          ? " · Test en cours"
          : " · Relancer Studio")
    );
  if (error) return "Connexion indisponible";
  if (status.running === false) return "Connexion en pause";
  if (status.windows?.length > 1) return "Choisir la scène";
  return "En attente de Studio";
}
export function homeList(recent, list) {
  const featured = list.indexOf(recent[0]);
  return {
    featured,
    others: list.map((p, i) => ({ p, i })).filter(({ i }) => i !== featured),
  };
}
export function openedLabel(time) {
  if (!Number.isSafeInteger(time) || time <= 0 || time > Date.now()) return "";
  return (
    "Ouvert le " +
    new Date(time).toLocaleDateString("fr-FR", {
      day: "numeric",
      month: "short",
      year: "numeric",
    })
  );
}
