// A deterministic little world, built from SVG primitives and animated in layers.
const repeat = (n, f) => Array.from({ length: n }, (_, i) => f(i)).join("");
export function sky() {
  let seed = 1531;
  const r = () =>
    (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  const place = (id, x, y, s = 1) =>
    `<use href="#vf-${id}" transform="translate(${x} ${y}) scale(${s})"/>`;
  const grad = (name, colors, radial = false) =>
    `<${radial ? "radial" : "linear"}Gradient id="vf-${name}" ${radial ? "" : 'x2="0" y2="1"'}>${colors.map((c, i) => `<stop offset="${i / (colors.length - 1)}" stop-color="#${c.slice(0, 6)}" stop-opacity="${c.length > 6 ? Number(c.slice(6)) : 1}"/>`).join("")}</${radial ? "radial" : "linear"}Gradient>`;
  const cloud = (x, y, s, color) =>
    `<g transform="translate(${x} ${y}) scale(${s})" fill="${color}"><path d="M-92 0Q-82 -13 -56 -10Q-49 -27 -28 -23C-17 -64 42 -56 42 -21Q65 -24 72 -8Q96 -8 102 0Z"/><ellipse cy="2" rx="116" ry="3"/></g>`;
  const bridge = repeat(8, (i) => {
    const x = -137 + i * 22,
      y = 35 + Math.sin((i / 7) * Math.PI) * 16 - i * 4;
    return `<g transform="translate(${x} ${y})"><path d="M0 0l17 -3 12 6 -19 4z" fill="#ffc991"/><path d="M10 7l19 -4v4l-19 4z" fill="#6a4083"/><path d="M0 0l10 7v4l-10 -7" fill="#c37677"/>${i % 2 === 0 ? '<path stroke="#672c60" stroke-width="4" d="M10 8v-24"/><circle cx="10" cy="-16" r="3" fill="#fff3ac"/>' : ""}</g>`;
  });
  const rock = (x, y, s) => `<g transform="translate(${x} ${y}) scale(${s})">
 <path d="M-113 -5L-99 31 -75 33 -63 58 -49 57 -32 85 -26 74 -14 77 2 115 18 97 25 61 47 82 59 44 79 42 100 19 113 -6 21 9Z" fill="#302953"/>
 <path d="M-113 -5L-100 31 -77 33 -63 58 -50 58 -68 9 -34 17 -31 83 -18 50 -11 75 4 110 0 16Z" fill="#4a3e83"/>
 <path d="M30 11L23 61 47 82 52 27 79 42 100 17 111 -4Z" fill="#201e43"/>
 <path d="M-112 -6L-104 9 -77 11 -73 30 -69 12 -46 15 -38 33 -34 20 -8 22 3 35 6 22 15 27 19 19 56 16 70 27 69 11 91 10 92 19 104 6 111 -6Z" fill="#127573"/>
 <path d="M-114 -5L-84 -23 -40 -31 16 -30 53 -34 92 -22 114 -6 90 6 32 14 -14 19 -73 8Z" fill="url(#vf-grass)"/>
 <path d="M-114 -5L-84 -23 -40 -31 21 -30 -25 -21 -78 -14 -106 -3Z" fill="#ffdc8c"/>
 <path d="M-88 -10L-34 -21 42 -18 90 -7 33 8 -35 6Z" fill="#3ba488"/>
 ${repeat(18, () => {
   let u = Math.round(r() * 190 - 95);
   return `<path stroke="#71eeb0" stroke-width="1.5" opacity=".8" d="M${u} ${10 - Math.abs(u) * 0.15}l-1 -4m1 4l3 -4"/>`;
 })}
 </g>`;
  return `<svg class="sky" viewBox="0 0 960 340" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
 <defs>
 ${grad("sky", ["232454", "674bb0", "e885ba", "ffc494", "7154b0"])}
 ${grad("grass", ["ffdb8d", "7bdb9b", "38b396"])}
 ${grad("halo", ["fff2b3", "ffca820.55", "ff9c6a0"], true)}
 ${grad("haze", ["ffddd4", "a79ce4", "7167b9"])}
 ${grad("night", ["504c9d", "1f214b"])}
 ${grad("fall", ["dcfff3", "50f7ed", "48d8ff0.6", "4be6fa0"])}
 ${grad("portal", ["ffffff", "91fffa", "28eed60"], true)}
 ${grad("inside", ["3ffdda", "99fff6", "efffff"])}
 <g id="vf-tree"><path fill="#392754" d="M-3 0L-1 -67 3 0Z"/><path fill="#12415e" d="M-24 -11L-13 -31 -20 -30 -9 -50 -15 -47 0 -81 14 -49 10 -50 19 -29 12 -30 24 -13 3 -18Z"/><path fill="#198880" d="M0 -81L-15 -47 -10 -49 -20 -30 -13 -31 -24 -11 -5 -21 0 -19 3 -40 -2 -39 3 -54Z"/><path d="M-1 -80L-15 -47 -10 -49 -20 -30 -14 -32 -24 -11 -9 -31 -13 -32 -3 -48 -8 -49Z" fill="#e2ec88"/></g>
 <path id="vf-star" d="M0 -6L1 -1 5 0 1 1 0 6 -1 1 -5 0 -1 -1Z" fill="#fff8d5"/>
 <g id="vf-balloon"><path fill="#633261" d="M-7 16L-4 26H4L7 16 4 18 3 25H-3L-4 18ZM-4 26h8v6h-8z"/><path d="M-6 18C-46 -28 46 -28 6 18Z" fill="#ed555f"/><path d="M-3 18C-24 -29 24 -29 3 18Z" fill="#ffd491"/><path d="M-6 18Q-16 7 -16 -1Q-2 12 16 1Q15 8 6 18Z" fill="#a82668" opacity=".45"/></g></defs>
 <rect width="960" height="340" fill="url(#vf-sky)"/>
 <circle cx="513" cy="155" r="206" fill="url(#vf-halo)"/><circle cx="513" cy="155" r="54" fill="#fff3c9"/>
 <circle cx="513" cy="155" r="65" fill="none" stroke="#fff9ef" opacity=".28"/>
 ${repeat(92, (i) => place("star", Math.round(r() * 950), Math.round(r() * 127), i % 9 ? 0.12 + r() * 0.16 : 0.62))}
 <g class="drift">${cloud(351, 110, 0.78, "#ffd9ca88")}${cloud(861, 94, 0.66, "#ffb8c782")}${cloud(564, 137, 0.44, "#fff2e1b5")}</g>
 <path fill="#9b6cb3" d="M0 204L240 114 315 189 406 130 463 200 528 173 667 225 827 137 863 166 929 105 960 126V340H0Z"/>
 <path fill="#61509d" d="M0 231L231 136 338 225 396 191 468 228 557 209 730 233 799 177 839 211 935 154 960 172V340H0Z"/>
 <g opacity=".8">${repeat(10, (i) => cloud(i * 110, 240 + r() * 25, 0.85 + r() * 0.7, "url(#vf-haze)"))}</g>
 <g transform="translate(484 61)"><g class="balloon">${place("balloon", 0, 0, 0.98)}</g></g>
 <g transform="translate(857 135)"><g class="balloon far">${place("balloon", 0, 0, 0.54)}</g></g>
 <path d="M538 78q6 -1 10 5q2 -7 10 -8 M559 90q6 0 8 4q2 -6 7 -6 M800 61q7 -1 10 5q2 -6 9 -6" stroke="#2d2452" stroke-width="2.2" fill="none"/>
 <g class="float">
 ${rock(910, 201, 0.44)}${place("tree", 894, 198, 0.65)}${place("tree", 917, 197, 0.45)}
 ${rock(677, 177, 1.18)}
 <path fill="url(#vf-fall)" d="M704 163L749 172 732 188 738 337H685L696 190 719 173Z"/>
 <path d="M703 191l-4 111m26 -119l3 95m-13 -89l-1 135" stroke="#e3ffff" stroke-width="2.5" opacity=".79" stroke-dasharray="27 13 3 14" class="cascade"/>
 ${place("tree", 591, 162, 1.05)}${place("tree", 622, 156, 0.72)}${place("tree", 755, 155, 1.4)}${place("tree", 784, 168, 0.83)}${place("tree", 740, 160, 0.8)}
 <g transform="translate(673 164)">
 <ellipse cy="4" rx="61" ry="13" fill="#123357" opacity=".44"/>
 <path fill="#382756" d="M-48 5V-68L-24 -95H31L53 -69V5L41 10H-32Z"/>
 <path fill="#8a6caa" d="M-48 4V-70L-26 -97H26L46 -70V7H28V-62L14 -78H-17L-31 -62V4Z"/>
 <path d="M-47 4V-70L-26 -97H27" stroke="#ffdda3" stroke-width="6" fill="none"/>
 <path fill="url(#vf-inside)" d="M-31 6V-62L-17 -78H14L28 -62V6Z"/>
 <path fill="#533e73" d="M-53 -65h27v8h-27zM25 -65h26v8H25zM-55 -13h31V7h-31zM23 -13h30V7H23z"/>
 <path fill="#ffe790" d="M-9 -104L0 -110 9 -104 0 -88ZM-43 -38l4 -8 4 8 -4 9ZM35 -38l4 -8 4 8 -4 9Z"/>
 <path stroke="#cffff1" stroke-width="3" d="M-31 6V-62L-17 -78H14L28 -62V6" fill="none"/>
 <ellipse class="portal" cy="-29" rx="71" ry="82" fill="url(#vf-portal)"/>
 <path fill="#ffe4c5" d="M-28 4H26L36 9H-40ZM-40 12H31L39 18H-53ZM-54 21H33L36 26H-64Z"/>
 </g>
 ${place("tree", 568, 176, 0.65)}
 <g transform="translate(591 187)">${bridge}</g>
 ${rock(441, 224, 0.54)}${place("tree", 413, 218, 0.7)}${place("tree", 435, 215, 0.46)}
 ${repeat(14, () => place("star", 555 + Math.round(r() * 240), 110 + Math.round(r() * 120), 0.35 + r() * 0.53))}
 </g>
 <g class="drift far">${repeat(8, (i) => cloud(220 + i * 116, 323 + r() * 20, 1.18 + r() * 0.72, "url(#vf-night)"))}</g>
 <path fill="#211e48" d="M0 340V291L311 195 402 296 499 340H737L865 289 960 254V340Z"/>
 ${[810, 837, 873, 897, 942].map((x, i) => place("tree", x, 340 - i * 11, 0.5 + i * 0.22)).join("")}
 </svg>`;
}
