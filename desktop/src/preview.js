import { poseAt } from "./catalog.js";
const node = (host, tag, cls) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  host.append(n);
  return n;
};
const percent = (x) => 100 * x + "%";
function screen(host, p) {
  const frame = node(host, "div", "screen");
  const byName = new Map();
  for (const item of p.elements) {
    const n = node(frame, "div"),
      color = /^#[\da-f]{6}$/i.test(item.color) ? item.color : "#ffffff";
    const { x, y, w, h, type } = item;
    Object.assign(n.style, {
      transform: "rotate(" + Number(item.rotation || 0) + "deg)",
      justifyItems:
        item.align === "left"
          ? "start"
          : item.align === "right"
            ? "end"
            : "center",
      left: percent(x),
      top: percent(y),
      width: percent(w),
      height: percent(h),
      fontSize: (100 * (item.fontSize || 16)) / p.width + "cqw",
      borderRadius:
        (100 * (item.radius ?? (type === "button" ? 8 : 0))) / p.width + "cqw",
    });
    if (type === "label") n.style.color = color;
    else if (type === "bar")
      n.style.background =
        "linear-gradient(to right," +
        color +
        " " +
        percent(item.value) +
        ",#2d3f45 " +
        percent(item.value) +
        ")";
    else {
      n.style.backgroundColor = color;
      if (parseInt(color.slice(3, 5), 16) > 153) n.style.color = "#111d19";
    }
    n.textContent = item.text || "";
    byName.set(item.name, n);
    n.hidden = !!item.hidden;
    if (item.type === "button" && item.toggle) {
      n.role = "button";
      n.tabIndex = 0;
      n.style.cursor = "pointer";
      n.onclick = () => {
        const t = byName.get(item.toggle);
        if (t) t.hidden = !t.hidden;
      };
      n.onkeydown = (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          n.click();
        }
      };
    }
  }
  const ro = new ResizeObserver(() => {
    const s =
      0.9 * Math.min(host.clientWidth / p.width, host.clientHeight / p.height);
    frame.style.width = p.width * s + "px";
    frame.style.height = p.height * s + "px";
  });
  ro.observe(host);
  return () => ro.disconnect();
}
function sound(host, bytes) {
  const box = node(host, "div", "wave"),
    canvas = node(box, "canvas"),
    ctx = canvas.getContext("2d");
  canvas.width = 1024;
  canvas.height = 240;
  const samples = new Int16Array(
    bytes.buffer,
    44,
    Math.floor((bytes.length - 44) / 2),
  );
  ctx.fillStyle = "#87e4c2";
  for (let i = 0; i < 256; i++) {
    let peak = 0;
    for (
      let j = Math.floor((samples.length * i) / 256);
      j < (samples.length * (i + 1)) / 256;
      j++
    )
      peak = Math.max(peak, Math.abs(samples[j]));
    let h = Math.max(1, (peak * 118) / 32768);
    ctx.fillRect(4 * i, 120 - h, 3, h * 2);
  }
  const player = node(box, "audio"),
    url = URL.createObjectURL(new Blob([bytes], { type: "audio/wav" }));
  player.src = url;
  player.controls = true;
  return () => {
    player.pause();
    URL.revokeObjectURL(url);
  };
}
function particles(host, p) {
  const canvas = node(host, "canvas"),
    ctx = canvas.getContext("2d");
  const ro = new ResizeObserver(() => {
    canvas.width = host.clientWidth;
    canvas.height = host.clientHeight;
  });
  ro.observe(host);
  let raf,
    last = performance.now(),
    origin = last;
  const layers = (p.emitters || [p])
    .slice(0, 6)
    .map((layer) => ({ p: layer, carry: 0, cloud: [] }));
  const extent = Math.max(3, ...layers.map(({ p }) => p.speed * p.lifetime));
  function draw(now) {
    const dt = Math.max(0, Math.min(0.075, (now - last) / 1000));
    last = now;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    for (const layer of layers) {
      const { p, cloud } = layer,
        magic = p.preset === "magic",
        smoke = p.preset === "smoke";
      const spread =
        ((p.spread ?? (magic ? 180 : smoke ? 17 : 45)) * Math.PI) / 180;
      const acc = p.acceleration || [
        0,
        magic || smoke ? 0 : -p.speed / p.lifetime,
        0,
      ];
      const cycle = (now - origin) / 1000 - (p.offset || 0);
      if (cycle < 0) continue;
      if (p.burst) {
        const turn = Math.floor(cycle / Math.max(1, p.lifetime + 0.5));
        if (layer.turn !== turn) {
          layer.turn = turn;
          layer.carry = Math.floor(p.burst);
        }
      } else layer.carry = Math.min(100, layer.carry + dt * p.rate);
      while (layer.carry >= 1 && cloud.length < 510) {
        const angle = (Math.random() * 2 - 1) * spread,
          speed = p.speed * (0.75 + 0.25 * Math.random());
        cloud.push({
          age: 0,
          x: 0,
          y: 0,
          dx: speed * Math.sin(angle),
          dy: speed * Math.cos(angle),
        });
        layer.carry--;
      }
      const scale =
        (Math.min(canvas.width, canvas.height) * (spread > 1.8 ? 0.38 : 0.51)) /
        extent;
      ctx.globalCompositeOperation =
        (p.light ?? (smoke ? 0 : 1)) > 0.5 ? "lighter" : "source-over";
      for (let i = cloud.length - 1; i >= 0; i--) {
        const s = cloud[i];
        s.age += dt;
        const f = s.age / p.lifetime;
        if (f >= 1) {
          cloud.splice(i, 1);
          continue;
        }
        const drag = Math.exp(-dt * (p.drag || 0));
        s.dx = (s.dx + dt * acc[0]) * drag;
        s.dy = (s.dy + dt * acc[1]) * drag;
        s.x += dt * s.dx;
        s.y += dt * s.dy;
        const color = p.color.map((v, k) =>
          Math.round(255 * (v * (1 - f) + (p.endColor || p.color)[k] * f)),
        );
        ctx.fillStyle = "rgb(" + color.join(",") + ")";
        const fade = p.fadeIn || 0;
        ctx.globalAlpha =
          (f < fade ? f / fade : (1 - f) / (1 - fade)) *
          (p.opacity ?? (smoke ? 0.4 : 1));
        const radius =
          p.size == null
            ? smoke
              ? 10 + f * 46
              : 1.2 + 2 * (1 - f)
            : Math.max(0.5, scale * 0.5 * (p.size * (1 - f) + p.endSize * f));
        ctx.beginPath();
        ctx.ellipse(
          canvas.width / 2 + s.x * scale,
          canvas.height * (spread > 1.8 ? 0.5 : 0.7) - s.y * scale,
          radius,
          radius * (1 + (p.stretch || 0)),
          (s.age * (p.spin || 0) * Math.PI) / 180,
          0,
          Math.PI * 2,
        );
        ctx.fill();
      }
    }
    raf = requestAnimationFrame(draw);
  }
  raf = requestAnimationFrame(draw);
  return () => {
    cancelAnimationFrame(raf);
    ro.disconnect();
  };
}
function mannequin(T, rig) {
  const root = new T.Group(),
    joints = new Map(),
    modern = rig === "R15";
  function part(parent, name, offset, size, y, color) {
    const pivot = new T.Group();
    pivot.position.set(...offset);
    parent.add(pivot);
    const box = new T.Mesh(
      new T.BoxGeometry(...size),
      new T.MeshStandardMaterial({ color, roughness: 0.72 }),
    );
    box.position.y = y;
    pivot.add(box);
    if (name) joints.set(name, { pivot, offset });
    return pivot;
  }
  const hips = part(
    root,
    modern ? "LowerTorso" : "Torso",
    [0, 2, 0],
    [1.9, modern ? 0.54 : 1.94, 0.97],
    modern ? 0.27 : 1,
    0x68d4ae,
  );
  const torso = modern
    ? part(hips, "UpperTorso", [0, 0.56, 0], [1.92, 1.39, 1], 0.695, 0x68d4ae)
    : hips;
  const top = modern ? 1.435 : 2;
  const head = part(
    torso,
    "Head",
    [0, top, 0],
    [1.16, 1.16, 1.16],
    0.62,
    0xede9df,
  );
  for (const d of [-1, 1]) {
    const key = d === 1 ? "Left" : "Right";
    const arm = part(
      torso,
      key + (modern ? "UpperArm" : " Arm"),
      [1.46 * d, top - 0.32, 0],
      [0.9, modern ? 0.96 : 1.94, 0.93],
      modern ? -0.16 : -0.65,
      0xd4e3e7,
    );
    const leg = part(
      hips,
      key + (modern ? "UpperLeg" : " Leg"),
      [0.49 * d, 0, 0],
      [0.92, modern ? 0.96 : 1.96, 0.97],
      modern ? -0.48 : -1,
      0x475873,
    );
    if (modern) {
      const elbow = part(
        arm,
        key + "LowerArm",
        [0, -0.66, 0],
        [0.86, 0.68, 0.9],
        -0.34,
        0xbfd3d8,
      );
      part(
        elbow,
        key + "Hand",
        [0, -0.71, 0],
        [0.78, 0.31, 0.8],
        -0.155,
        0xede9df,
      );
      const knee = part(
        leg,
        key + "LowerLeg",
        [0, -0.99, 0],
        [0.91, 0.7, 0.95],
        -0.35,
        0x526581,
      );
      part(
        knee,
        key + "Foot",
        [0, -0.73, -0.08],
        [0.92, 0.28, 1.09],
        -0.14,
        0x293848,
      );
    }
    part(head, null, [d * 0.23, 0.66, -0.59], [0.09, 0.15, 0.035], 0, 0x172b32);
  }
  return {
    root,
    pose(poses) {
      for (const p of poses) {
        const j = joints.get(p.name);
        if (!j) continue;
        j.pivot.rotation.set(...p.rotation.map(T.MathUtils.degToRad));
        j.pivot.position.set(
          ...j.offset.map((v, i) => v + (p.position?.[i] || 0)),
        );
      }
    },
  };
}
async function scene(host, a, bytes) {
  const [T, { OrbitControls }] = await Promise.all([
    import("three"),
    import("three/addons/controls/OrbitControls.js"),
  ]);
  const anim = a.kind === "animation",
    rig = anim ? mannequin(T, a.payload.rig) : null;
  let model = rig?.root;
  if (!anim) {
    const { GLTFLoader } = await import("three/addons/loaders/GLTFLoader.js");
    const manager = new T.LoadingManager();
    manager.setURLModifier(() => {
      throw Error("Ressource externe refusée");
    });
    model = (await new GLTFLoader(manager).parseAsync(bytes.buffer, "")).scene;
  }
  const world = new T.Scene(),
    camera = new T.PerspectiveCamera(39, 1, 0.01, 2000);
  const renderer = new T.WebGLRenderer({
    antialias: true,
    alpha: true,
    powerPreference: "low-power",
  });
  renderer.setPixelRatio(Math.min(1.5, devicePixelRatio));
  host.append(renderer.domElement);
  const controls = new OrbitControls(camera, renderer.domElement);
  const box = new T.Box3().setFromObject(model),
    center = box.getCenter(new T.Vector3()),
    size = box.getSize(new T.Vector3()),
    span = Math.max(...size.toArray(), 1);
  camera.far = Math.max(2000, span * 18);
  camera.near = Math.max(0.005, span / 5000);
  const light = new T.DirectionalLight(0xfff8ec, 2.1);
  light.position.set(6, 10, -7);
  if (!anim) {
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = T.PCFShadowMap;
    light.position
      .copy(center)
      .addScaledVector(new T.Vector3(0.65, 1, -0.58), span);
    light.target.position.copy(center);
    world.add(light.target);
    Object.assign(light.shadow.camera, {
      left: -span,
      right: span,
      top: span,
      bottom: -span,
      near: 0.01,
      far: 4 * span,
    });
    light.shadow.normalBias = span * 0.00065;
    light.shadow.bias = -0.0002;
    light.shadow.mapSize.set(1024, 1024);
    light.castShadow = true;
    model.traverse((o) => {
      if (o.isMesh) {
        o.castShadow = !o.material.transparent;
        o.receiveShadow = true;
      }
    });
  }
  const grid = new T.GridHelper(span * 5, 50, 0x577872, 0x30414d);
  grid.position.y = box.min.y - 0.015;
  world.add(model, light, new T.HemisphereLight(0xdce9ff, 0xa9bbc0, 1.6), grid);
  controls.target.copy(center);
  camera.position
    .copy(center)
    .addScaledVector(
      anim ? new T.Vector3(0, 0.15, -2.14) : new T.Vector3(1.15, 0.84, -1.45),
      span,
    );
  controls.update();
  const paint = () => renderer.render(world, camera);
  controls.addEventListener("change", paint);
  const ro = new ResizeObserver(() => {
    let { clientWidth: w, clientHeight: h } = host;
    if (!w || !h) return;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h, false);
    paint();
  });
  ro.observe(host);
  let raf;
  if (rig) {
    const bar = node(host, "div", "timeline"),
      toggle = node(bar, "button", "secondary"),
      slider = node(bar, "input"),
      time = node(bar, "small");
    let playing = true,
      start = performance.now(),
      pos = 0;
    const p = a.payload;
    let rate = 1;
    const slow = node(bar, "button", "secondary");
    slow.textContent = "1×";
    slow.onclick = () => {
      rate = rate === 1 ? 0.25 : rate === 0.25 ? 0.1 : 1;
      slow.textContent = rate + "×";
      start = performance.now() - (1000 * pos) / rate;
    };
    slider.type = "range";
    slider.setAttribute("aria-label", "Position de lecture");
    slider.min = 0;
    slider.max = p.duration;
    slider.step = "0.001";
    function update() {
      rig.pose(poseAt(p.frames, pos));
      slider.value = pos;
      time.textContent =
        pos.toFixed(2) +
        " / " +
        p.duration +
        " s " +
        (p.frames
          .find(
            (f) => f.markers?.length && pos >= f.time && pos - f.time < 0.24,
          )
          ?.markers?.join(" · ") || "");
      toggle.textContent = playing ? "Pause" : "Lecture";
      paint();
    }
    function tick(now) {
      if (!playing) return;
      pos = (((now - start) * rate) / 1000) % p.duration;
      update();
      raf = requestAnimationFrame(tick);
    }
    toggle.onclick = () => {
      playing = !playing;
      cancelAnimationFrame(raf);
      start = performance.now() - (1000 * pos) / rate;
      update();
      if (playing) raf = requestAnimationFrame(tick);
    };
    slider.oninput = () => {
      playing = false;
      cancelAnimationFrame(raf);
      pos = Number(slider.value);
      update();
    };
    raf = requestAnimationFrame(tick);
  }
  return () => {
    cancelAnimationFrame(raf);
    ro.disconnect();
    controls.dispose();
    world.traverse((o) => {
      o.geometry?.dispose();
      for (const m of [o.material].flat()) m?.dispose();
    });
    light.shadow.dispose();
    renderer.dispose();
    renderer.forceContextLoss();
  };
}
export async function render(el, a, bytes) {
  const host = node(el, "div");
  Object.assign(host.style, {
    position: "absolute",
    inset: "0",
    display: "grid",
    placeItems: "center",
  });
  try {
    const clean = await (a.kind === "2d"
      ? screen(host, a.payload)
      : a.kind === "vfx"
        ? particles(host, a.payload)
        : ["sfx", "music"].includes(a.kind)
          ? sound(host, bytes)
          : scene(host, a, bytes));
    return () => {
      clean();
      host.remove();
    };
  } catch (e) {
    host.textContent =
      "Aperçu indisponible. Le fichier reste accessible dans Assets.";
    throw e;
  }
}
