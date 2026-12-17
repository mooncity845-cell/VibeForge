// Local vector artwork. Every scene fits both a 20px tab and a large project tile.
const sky = (a, b, paths) =>
  "data:image/svg+xml," +
  encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96">
<defs><linearGradient id="sky" x2="0" y2="1"><stop stop-color="#${a}"/><stop offset="1" stop-color="#${b}"/></linearGradient>
<linearGradient id="sun" x2="0" y2="1"><stop stop-color="#fffad6"/><stop offset="1" stop-color="#ffac44"/></linearGradient>
<linearGradient id="glow" x2=".8" y2="1"><stop stop-color="#fff7c5"/><stop offset=".48" stop-color="#f599cd"/><stop offset="1" stop-color="#6731a8"/></linearGradient></defs>
<path fill="url(#sky)" d="M0 0H96V96H0z"/>${paths}</svg>`);
const palm = `<path d="M28 87Q20 57 29 28Q24 47 36 87M28 31Q12 25 7 44Q14 36 21 36L24 33 23 37 29 32Q16 43 23 54Q26 42 32 34Q45 40 47 50Q50 35 33 30Q44 26 56 32Q48 18 32 26Q33 15 45 12Q30 8 27 24Q22 10 5 17Q21 20 24 28Q14 20 0 30Q16 27 28 31Z"/>`;
const stars = `<path fill="#fffbed" d="M20 11l1.5 6L28 19l-6.5 1L20 27l-1.6-7-6-1 6-2zM77 62l1 5 5 1-5 1-1 5-1-5-5-1 5-1zM68 8l1 3 3 1-3 1-1 3-1-3-3-1 3-1z"/><g fill="white"><circle cx="9" cy="50" r="1.2"/><circle cx="81" cy="21" r="1"/><circle cx="26" cy="81" r="1.5"/><circle cx="44" cy="10" r="1"/></g>`;
const lines = (n, fn) => Array.from({ length: n }, (_, i) => fn(i)).join("");
export const art = {
  miami: [
    "Miami",
    /miami|vice|city|ville|\brp\b/i,
    sky(
      "662ba8",
      "ff7395",
      `<path fill="#fe7e79" d="M0 49L96 23V76H0z" opacity=".55"/><circle cx="55" cy="46" r="25" fill="url(#sun)"/>
<path fill="#ef666e" d="M23 45h63v2H23zm0 6h63v3H23zm0 6h63v4H23z"/>
<path fill="#52235e" d="M0 44h12v10h12v-8h8v9h12v-6h8v13h9V46h7v-9h9v15h6V31h10v22h5v28H0z"/>
<path stroke="#ffa977" stroke-width="2" stroke-dasharray="3 4" d="M72 40v20M87 36v21M65 48v10"/>
<path fill="#8a3d92" d="M0 65H96V96H0z"/><path stroke="#ff9e84" stroke-width="2" d="M28 68h41m-28 4h27m-22 4h11m7 4h-9"/>
<g fill="#21153f">${palm}<path d="M0 70Q20 68 56 84L96 74V96H0z"/><g transform="translate(101 22) scale(-.7 .68)">${palm}</g></g>`,
    ),
  ],
  space: [
    "Orbite",
    /cosmo|nuit|horizon|space|station|galax/i,
    sky(
      "151c55",
      "9b59de",
      `${stars}<g transform="rotate(-27 48 48)"><circle cx="48" cy="48" r="28" fill="url(#glow)"/>
<path d="M24 33Q45 46 73 37M20 44Q46 56 76 46" fill="none" stroke="#fffacc" stroke-width="3" opacity=".45"/>
<path fill="#c6a9ff" d="M21 39C-41 56 128 55 75 39V35C155 67-56 68 21 35Z"/><path fill="#fff2db" d="M4 48Q40 61 92 48Q57 66 4 48Z"/></g>`,
    ),
  ],
  island: [
    "Lagon",
    /île|island|terrain|forest|montagne|tropic|lagon/i,
    sky(
      "118acb",
      "e9ffdf",
      `<circle cx="69" cy="27" r="14" fill="#fff6b8"/><path fill="#347f95" d="M0 55L20 43l9 8 14-3 25 8 28-14v21H0z"/><path fill="#056991" d="M0 56H96V96H0z"/><path fill="#00d9c7" d="M0 57H96V70L0 89z"/><path fill="#7ef4dc" d="M0 74l31 2 58-15L37 79 0 81z"/>
<ellipse cx="46" cy="66" rx="35" ry="7" fill="#fff3bc"/><path fill="#edd08e" d="M12 66Q36 43 80 66Z"/>
<g fill="#07484e" transform="translate(8 1) scale(.92 .74)">${palm}</g><g fill="#116150" transform="translate(77 21) scale(-.54 .5)">${palm}</g><path fill="#13935e" d="M18 61q0-9 12-6 7-14 17 2 12-10 21 4Z"/>`,
    ),
  ],
  rescue: [
    "Secours",
    /rescue|secours|police|héli|heli|samu|ambulance/i,
    sky(
      "db4355",
      "ffa26d",
      `<circle cx="49" cy="44" r="32" fill="#ffe6bf"/><path d="M0 64l20-16 21 21 25-18 30 20v25H0z" fill="#b63755"/><path d="M0 82l20-8 43 8 33-14v28H0z" fill="#621e43"/>
<g transform="rotate(-10 48 48)" stroke-linejoin="round"><path stroke="#291d35" stroke-width="3" stroke-linecap="round" fill="none" d="M20 22h68M52 22v13M34 67h38l5-3M45 60v6m18-6v6"/><path fill="#e52a3b" stroke="#331f39" stroke-width="2.5" d="M37 41Q38 32 48 32H60Q75 32 80 48Q84 61 66 61H49Q37 61 35 50L14 44 8 29H16L21 38Z"/><path fill="#252641" d="M60 35Q73 35 78 49H60ZM47 35H56V48H44V40z"/><path stroke="white" stroke-width="3" d="M52 55H73M20 40l-9-9m0 9 9-9M34 45h10m-5-5v10"/></g>`,
    ),
  ],
  box: [
    "Livraison",
    /livraison|delivery|colis|trie|express/i,
    sky(
      "f6ae45",
      "e55f22",
      `<g stroke="#ffe0a6" stroke-width="3" stroke-linecap="round"><path d="M5 41h15M10 50h14M4 59h18"/></g><g transform="translate(4 -1) rotate(9 48 48)">
<path fill="#ffefbb" d="M15 34l33-17 33 17-32 19z"/><path fill="#e5943a" d="M15 34l34 18v32L15 65z"/><path fill="#9d4426" d="M49 52l32-18v31L49 84z"/><path fill="#fcb150" d="M28 27l10-5 33 17-10 6z"/><path fill="#fdd392" d="M61 45l10-6v13l-10 6z"/><path fill="white" d="M22 48l15 8v10l-15-8z"/><path stroke="#803628" stroke-width="2" d="M25 53l8 4"/></g>`,
    ),
  ],
  speed: [
    "Circuit",
    /circuit|course|obby|race|voiture|kart/i,
    sky(
      "162457",
      "3678d4",
      `<path fill="#99c6ff" d="M-5 61l91-52-63 56L96 29V96H0z" opacity=".34"/><path fill="#101c36" d="M0 66l96-13v43H0z"/><path stroke="#379bfa" stroke-width="4" d="M0 94l96-26M61 96l35-13"/>
<g transform="rotate(-9 48 50)"><path fill="#151a31" d="M12 50l12-18q22-6 48 0l11 18v23H68v-6H28v6H12z"/><path fill="#39bbfb" d="M9 49l10-4 9-13q20-6 40 0l10 13 9 4-2 17H11z"/><path fill="#172247" d="M24 44l7-10q19-3 34 0l7 10zM28 56h40l-5 9H33z"/><path fill="#e2fcff" d="M13 50l15 2 4 5-17-2zm69 0-15 2-4 5 17-2zM45 46h6v9h-6z"/></g>`,
    ),
  ],
  peak: [
    "Sommets",
    /peak|mont|neige|hiver/i,
    sky(
      "35468d",
      "e58ec2",
      `${stars}<circle cx="63" cy="32" r="17" fill="#ffddc6"/><path fill="#9b9deb" d="M-5 73l25-42 29 49 24-44 34 51v15H0z"/><path fill="#313470" d="M0 90L47 20 95 92V96H0z"/><path fill="#635fa9" d="M0 90L47 20 36 70z"/><path fill="#f5edff" d="M26 51l21-31 18 26-15-6-6 8-5-6z"/><path fill="#151f49" d="M0 66l50 18 46-23v35H0z"/>`,
    ),
  ],
};
export function coverKey(name) {
  const keys = Object.keys(art);
  const match = keys.find((k) => art[k][1].test(name));
  if (match) return match;
  let h = 0;
  for (const c of name) h = (Math.imul(h, 31) + c.codePointAt(0)) >>> 0;
  return keys[h % keys.length];
}
