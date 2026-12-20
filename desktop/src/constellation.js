// Layered vector skyline. Only the distant lights and the foreground move.
const repeat = (n, draw) =>
  Array.from({ length: n }, (_, i) => draw(i)).join("");
export function sky() {
  let seed = 127;
  const random = () =>
    (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  function tower(x, y, w, h, top, light) {
    const d = w * 0.36,
      side = w * 0.28;
    const row = repeat(
      Math.floor((h - 7) / 7),
      (i) =>
        `<path d="M3 ${5 + i * 7}h${w - 6}" stroke="${random() < 0.18 ? "#ffd2c9" : light}" stroke-width="2.2" stroke-dasharray="${random() < 0.55 ? "4 3" : "13 2"}" opacity="${(0.25 + random() * 0.7).toFixed(2)}"/>`,
    );
    return `<g transform="translate(${x} ${y - h})"><path fill="url(#vf-block)" d="M0 0H${w}V${h}H0Z"/><path fill="#13163f" d="M${w} 0l${side} -${d}v${h}l-${side} ${d}Z"/><path fill="${top}" d="M0 0l${side} -${d}h${w}l-${side} ${d}Z"/><path opacity=".9" d="M0 0H${w}l${side} -${d}" fill="none" stroke="#cecfff" stroke-width="1.25"/><g transform="skewY(0)">${row}</g></g>`;
  }
  const ridge = (start, color) =>
    `<path fill="${color}" d="M0 265 ${repeat(29, (i) => `L${i * 36} ${start - Math.round(46 * random())} `)}V280H0Z"/>`;
  const skyline = repeat(49, (i) => {
    let x = 346 + i * 13,
      h = 10 + Math.floor(random() * 62);
    return `<rect x="${x}" y="${240 - h}" width="${9 + random() * 17}" height="${h}" fill="#242667"/>`;
  });
  return `<svg class="sky" viewBox="0 0 960 340" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
 <defs>
 <linearGradient id="vf-air" x2="0" y2="1"><stop stop-color="#131943"/><stop offset=".36" stop-color="#4940ac"/><stop offset=".59" stop-color="#9272e9"/><stop offset=".73" stop-color="#ffacbe"/><stop offset="1" stop-color="#352979"/></linearGradient>
 <radialGradient id="vf-halo"><stop stop-color="#ffb5d5" stop-opacity=".85"/><stop offset="1" stop-color="#ad81ff" stop-opacity="0"/></radialGradient>
 <linearGradient id="vf-planet" x2=".28" y2="1"><stop stop-color="#fff5ff"/><stop offset=".45" stop-color="#e4d3ff"/><stop offset="1" stop-color="#c59aff" stop-opacity=".25"/></linearGradient>
 <linearGradient id="vf-block" x2=".07" y2="1"><stop stop-color="#3d47a8"/><stop offset=".65" stop-color="#1b245d"/><stop offset="1" stop-color="#0e1130"/></linearGradient>
 <linearGradient id="vf-sea" x2="0" y2="1"><stop stop-color="#927fee"/><stop offset=".24" stop-color="#4542a9"/><stop offset="1" stop-color="#101638"/></linearGradient>
 <g id="vf-built">
 ${tower(502, 248, 35, 69, "#8780ff", "#94a8ff")}
 ${tower(554, 248, 40, 123, "#b19bff", "#778dfb")}
 ${tower(562, 125, 18, 22, "#afa3ff", "#d6cbff")}
 <path d="M575 103V70" stroke="#cdd7ff"/><circle cx="575" cy="69" r="2" fill="#ffb3d5"/>
 ${tower(600, 248, 60, 92, "#a19aff", "#c9b3ff")}
 ${tower(755, 245, 48, 109, "#cdc0ff", "#b2bfff")}
 ${tower(807, 244, 51, 156, "#b9a2ff", "#80afff")}
 ${tower(821, 86, 26, 19, "#d4cfff", "#efaaff")}
 <path d="M831 63V42M837 63V27" stroke="#ffd0ed" stroke-width="1.3"/>
 ${tower(866, 248, 40, 99, "#adb6ff", "#9f8bff")}
 ${tower(904, 248, 82, 63, "#b6baff", "#8d84f9")}
 </g></defs>
 <rect width="960" height="340" fill="url(#vf-air)"/>
 <circle cx="699" cy="150" r="226" fill="url(#vf-halo)"/>
 ${repeat(82, () => `<circle cx="${Math.round(325 + 635 * random())}" cy="${Math.round(random() * 152)}" r="${random() < 0.2 ? 1.4 : 0.75}" fill="#fff" opacity="${random().toFixed(2)}"/>`)}
 <g class="luna"><circle cx="694" cy="132" r="82" fill="url(#vf-planet)"/>
 <ellipse cx="695" cy="132" rx="157" ry="27" transform="rotate(-22 695 132)" fill="none" stroke="#f8e6ff" stroke-width="1.1" opacity=".66"/>
 <circle cx="804" cy="71" r="4.3" fill="#fff3ff"/></g>
 <path class="trail" d="M472 125l95 -54" stroke="#ebe4ff" stroke-linecap="round" stroke-width="1.6"/>
 ${ridge(218, "#6556bd")}${ridge(240, "#48359b")}${skyline}
 <rect y="236" width="960" height="104" fill="url(#vf-sea)"/>
 <use href="#vf-built" transform="translate(0 434) scale(1 -.76)" opacity=".32"/>
 <g class="ripple">${repeat(77, () => `<rect x="${Math.round(335 + random() * 640)}" y="${Math.round(244 + random() * 95)}" height="${random() < 0.8 ? 1 : 2}" width="${3 + Math.round(random() * 59)}" fill="#dacaff" opacity="${(random() * 0.55).toFixed(2)}"/>`)}</g>
 <use href="#vf-built"/>
 <path d="M450 252H960" stroke="#171744" stroke-width="7"/>
 <g fill="none" stroke="#1b1c50"><path d="M458 234Q549 234 608 184Q698 247 787 184Q865 235 962 229" stroke-width="3"/><path d="M608 249V179M787 249V179" stroke-width="7"/><path d="M460 233H960" stroke-width="5"/><path d="M460 229H960" stroke="#ffd7cc" stroke-width="1.5" stroke-dasharray="5 6"/></g>
 <path fill="#111332" d="M410 354V290L575 321L625 353ZM755 345L928 287L970 295V345Z"/>
 <path stroke="#b09bff" stroke-width="2" d="M755 345L928 287L970 295" fill="none"/>
 </svg>`;
}
