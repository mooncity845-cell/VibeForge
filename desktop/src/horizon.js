// Static, seeded landscape. Render only on resize, animate the reveal in CSS.
export function landscape(canvas) {
  const { clientWidth: w, clientHeight: h } = canvas;
  if (!w || !h) return;
  const scale = Math.min(1.6, Math.max(1.25, devicePixelRatio));
  canvas.width = w * scale;
  canvas.height = h * scale;
  const c = canvas.getContext("2d");
  c.scale(scale, scale);
  let seed = 54751;
  const rand = () =>
    (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  const grad = (g, colors) => {
    colors.forEach(([i, k]) => g.addColorStop(i, k));
    return g;
  };
  const wash = (fill) => {
    c.fillStyle = fill;
    c.fillRect(0, 0, w, h);
  };
  const dot = (x, y, r, fill) => {
    c.beginPath();
    c.arc(x, y, r, 0, Math.PI * 2);
    c.fillStyle = fill;
    c.fill();
  };
  const path = (p, fill) => {
    c.beginPath();
    for (const [x, y] of p) c.lineTo(x, y);
    c.closePath();
    c.fillStyle = fill;
    c.fill();
  };
  const x = w * 0.5,
    y = h * 0.435,
    r = Math.min(h * 0.102, w * 0.047);
  wash(
    grad(c.createLinearGradient(0, 0, 0, h), [
      [0, "#0c141e"],
      [0.47, "#245260"],
      [0.65, "#91ceba"],
      [1, "#0b1016"],
    ]),
  );
  wash(
    grad(c.createRadialGradient(x, y, 0, x, y, w * 0.55), [
      [0, "#c7ffe6cd"],
      [0.21, "#7ae6cc40"],
      [1, "#050b175f"],
    ]),
  );
  for (let i = 0; i < Math.floor((w * h) / 1040); i++) {
    const sx = rand() * w,
      sy = rand() * h * 0.56;
    if (Math.hypot(sx - x, sy - y) < r * 1.12) continue;
    const radius = rand() ** 5 + 0.25;
    c.globalAlpha = rand() * 0.65 + 0.16;
    dot(sx, sy, radius, "#dafff5");
    if (radius > 1.17) {
      c.fillRect(sx - 3, sy - 0.3, 6, 0.6);
      c.fillRect(sx - 0.3, sy - 3, 0.6, 6);
    }
  }
  c.globalAlpha = 1;
  for (let i = 4; i > 0; i--) dot(x, y, r * (1 + 0.16 * i), "#b2ffdd08");
  c.shadowColor = "#bcffe2";
  c.shadowBlur = 30;
  dot(x, y, r, "#dcfff0");
  c.shadowBlur = 0;
  for (let i = 0; i < 85; i++) {
    let px = rand() * w,
      py = (0.39 + rand() * 0.24) * h;
    let size = rand() * w * 0.18;
    path(
      [
        [px - size, py],
        [px - size * 0.13, py - rand() * 3],
        [px + size * 0.22, py - 1],
        [px + size, py],
      ],
      "#d9fff114",
    );
  }
  const ridge = (pts, color, rough = 1) => {
    const out = [];
    function section(ax, ay, bx, by) {
      if (bx - ax < 3) {
        out.push([ax, ay]);
        return;
      }
      let t = 0.42 + rand() * 0.16,
        mx = ax + (bx - ax) * t,
        my =
          ay +
          (by - ay) * t +
          rough * (rand() - 0.5) * Math.min(18, (bx - ax) * 0.32);
      section(ax, ay, mx, my);
      section(mx, my, bx, by);
    }
    for (let i = 1; i < pts.length; i++) {
      const [a, b] = pts[i - 1],
        [d, e] = pts[i];
      section(a * w, b * h, d * w, e * h);
    }
    out.push([w, pts.at(-1)[1] * h]);
    path([...out, [w, h], [0, h]], color);
    return out;
  };
  ridge(
    [
      [0, 0.3],
      [0.08, 0.46],
      [0.16, 0.33],
      [0.245, 0.52],
      [0.31, 0.43],
      [0.38, 0.54],
      [0.43, 0.49],
      [0.51, 0.59],
      [0.57, 0.51],
      [0.64, 0.55],
      [0.74, 0.37],
      [0.8, 0.46],
      [0.91, 0.31],
      [1, 0.47],
    ],
    "#589395",
    0.85,
  );
  const peaks = ridge(
    [
      [0, 0.45],
      [0.085, 0.54],
      [0.18, 0.39],
      [0.27, 0.55],
      [0.324, 0.46],
      [0.44, 0.63],
      [0.53, 0.61],
      [0.63, 0.53],
      [0.68, 0.56],
      [0.78, 0.41],
      [0.84, 0.5],
      [0.93, 0.38],
      [1, 0.5],
    ],
    "#32616d",
    0.94,
  );
  for (let i = 1; i < peaks.length; i++) {
    let [u, v] = peaks[i - 1],
      [a, b] = peaks[i];
    if ((b - v) * (x - a) < 0) continue;
    path(
      [
        [u, v],
        [a, b],
        [u + (u - x) * 0.12, v + rand() * h * 0.16],
      ],
      "#81bab61e",
    );
  }
  const pine = (u, v, size, color) => {
    const f = (t) => size * (0.04 + t * 0.155);
    const line = [[u, v - size]];
    for (const sign of [1, -1]) {
      let side = [];
      for (let i = 1; i <= 13; i++) {
        const t = i / 14,
          d = sign * f(t) * (0.7 + rand() * 0.45);
        side.push(
          [u + d * 0.39, v - size * (1 - t + 0.036)],
          [u + d, v - size * (1 - t - 0.027)],
          [u + d * 0.35, v - size * (1 - t - 0.013)],
        );
      }
      if (sign === 1)
        line.push(
          ...side,
          [u + size * 0.022, v + 1],
          [u - size * 0.022, v + 1],
        );
      else line.push(...side.reverse());
    }
    path(line, color);
  };
  const forest = (profile, color, sz) => {
    const points = ridge(profile, color, 0.44);
    for (let i = 0; i < points.length; i++) {
      let [u, v] = points[i];
      pine(
        u,
        v + 2,
        sz * (0.24 + rand() * 0.83) * (0.35 + Math.abs(u - x) / x),
        color,
      );
    }
  };
  forest(
    [
      [0, 0.45],
      [0.15, 0.59],
      [0.26, 0.55],
      [0.4, 0.65],
      [0.55, 0.69],
      [0.69, 0.61],
      [0.74, 0.64],
      [0.9, 0.51],
      [1, 0.48],
    ],
    "#1b414c",
    h * 0.065,
  );
  forest(
    [
      [0, 0.5],
      [0.09, 0.54],
      [0.23, 0.67],
      [0.29, 0.659],
      [0.44, 0.72],
      [0.58, 0.71],
      [0.73, 0.65],
      [0.88, 0.59],
      [1, 0.45],
    ],
    "#122e39",
    h * 0.114,
  );
  forest(
    [
      [0, 0.54],
      [0.12, 0.62],
      [0.24, 0.7],
      [0.45, 0.8],
      [0.58, 0.8],
      [0.83, 0.675],
      [1, 0.53],
    ],
    "#0c1a23",
    h * 0.19,
  );
  for (let i = 0; i < 55; i++) {
    let side = rand() > 0.5 ? 1 : -1;
    let u = rand() ** 1.5 * 0.235;
    pine(
      side === 1 ? u * w : (1 - u) * w,
      h * (0.78 + u * 0.36),
      h * (0.14 + rand() * 0.37) * (1 - u * 2.7),
      "#09141c",
    );
  }
  wash(
    grad(c.createLinearGradient(0, 0, 0, h), [
      [0, "#0b101600"],
      [0.52, "#0b101600"],
      [0.78, "#0b1016b8"],
      [0.97, "#0b1016"],
    ]),
  );
}
