import { measureView } from "./vision.js";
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
    if (type === "stroke")
      n.style.transform="translate(-50%, -50%) rotate("+item.rotation+"deg)";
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
    if (type === "button" && item.textColor) n.style.color = item.textColor;
    if (item.textStroke)
      n.style.textShadow = "0 0 2px rgba(0,0,0," + item.textStroke + ")";
    if (item.outline)
      n.style.outline = (item.outline * 100) / p.width + "cqw solid #ffffff73";
    if (item.gradient && ["frame", "button"].includes(type)) {
      const rgb = item.gradient.map((v, i) =>
        Math.round(v * parseInt(color.slice(1 + i * 2, 3 + i * 2), 16)),
      );
      n.style.backgroundImage =
        "linear-gradient(" +
        (90 + (item.gradientAngle ?? 90)) +
        "deg," +
        color +
        ",rgb(" +
        rgb.join(",") +
        "))";
    }
    if (item.autoFit) {
      n.style.whiteSpace = "normal";
      n.style.overflowWrap = "anywhere";
    }
    if(item.font==="bold")n.style.fontWeight="750";
    if(item.font==="mono")n.style.fontFamily="monospace";
    n.textContent = item.text || "";
    byName.set(item.name, n);
    n.hidden = !!item.hidden;
    if (item.type === "button" && item.toggle) {
      n.role = "button";
      n.tabIndex = 0;
      n.style.cursor = "pointer";
      n.onclick = () => {
        const t = byName.get(item.toggle);
        if (t) {
          t.hidden=!t.hidden;
          if (!t.hidden && item.transition && !matchMedia("(prefers-reduced-motion: reduce)").matches)
            t.animate([{opacity:0,translate:"0 -6%"},{opacity:1,translate:"0 0"}],{duration:1000*item.transition,easing:"ease-out"});
        }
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
  const field = p.field;
  const dots = field ? Array.from({length: field.count},(_,i)=>({age:-i*field.life/field.count})) : [];
  const layers = (p.emitters || (field ? [] : [p]))
    .slice(0, 6)
    .map((layer) => ({ p: layer, carry: 0, cloud: [] }));
  const pArea = Number(p.area) || 0;
  const rain = pArea > 0 && layers.some(({ p }) => p.direction === "down");
  const extent = Math.max(
    3,
    ...layers.map(
      ({ p }) =>
        p.speed *
        p.lifetime *
        (1 + (p.speedVariance || 0)) *
        (1 + (p.lifetimeVariance || 0)),
    ),
  );
  function draw(now) {
    const dt = Math.max(0, Math.min(0.075, (now - last) / 1000));
    last = now;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    // Local collision preview approximates the nearest surface with a plane.
    // In Studio the client casts against the actual scene.
    if (field) {
      ctx.save();
      const f=field, floor=canvas.height*0.87;
      const scale=Math.min(canvas.width,canvas.height)/Math.max(14,Math.abs(f.velocity[0])*f.life*1.6,
        Math.abs(f.velocity[1])*Math.min(f.life,Math.abs(f.velocity[1])/Math.max(1,f.gravity))+6);
      ctx.fillStyle="rgb("+f.color.map(x=>Math.round(x*255)).join(",")+")";
      ctx.shadowColor=ctx.fillStyle;
      ctx.shadowBlur=f.pulse*(3+2*Math.sin((now-origin)*0.005));
      dots.forEach((s,i)=>{
        s.age+=dt;
        if(s.age<0)return;
        if(s.x==null||s.age>=f.life){
          const angle=(i+f.seed)*2.39996;
          Object.assign(s,{x:0,y:2,age:0,vx:f.velocity[0]+Math.cos(angle)*f.jitter,
            vy:f.velocity[1]+Math.sin(angle)*f.jitter});
        }
        s.vx+=dt*f.turbulence*Math.sin(i+now/640)*0.5;
        s.vy-=dt*f.gravity;
        s.x+=dt*s.vx;s.y+=dt*s.vy;
        if(s.y<f.radius){s.y=f.radius;s.vy=Math.abs(s.vy)*f.bounce;}
        ctx.globalAlpha=1-(s.age/f.life)**2;
        ctx.beginPath();
        ctx.arc(canvas.width*0.5+s.x*scale,floor-s.y*scale,Math.max(1,scale*f.radius),0,Math.PI*2);
        ctx.fill();
      });
      ctx.restore();
    }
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
        const axis =
          { up: 0, down: Math.PI, left: -Math.PI / 2, right: Math.PI / 2 }[
            p.direction
          ] ?? 0;
        const angle = axis + (Math.random() * 2 - 1) * spread,
          speed =
            p.speed * (1 + (p.speedVariance || 0) * (2 * Math.random() - 1));
        cloud.push({
          age: 0,
          lifetime:
            p.lifetime *
            (1 + (p.lifetimeVariance || 0) * (2 * Math.random() - 1)),
          x: pArea * (Math.random() - 0.5),
          y: 0,
          dx: speed * Math.sin(angle),
          dy: speed * Math.cos(angle),
        });
        layer.carry--;
      }
      const scale = rain ? Math.min(canvas.width / pArea, canvas.height / (extent * 0.82)) :
        (Math.min(canvas.width, canvas.height) * (spread > 1.8 ? 0.38 : 0.51)) /
        extent;
      ctx.globalCompositeOperation =
        (p.light ?? (smoke ? 0 : 1)) > 0.5 ? "lighter" : "source-over";
      for (let i = cloud.length - 1; i >= 0; i--) {
        const s = cloud[i];
        s.age += dt;
        const f = s.age / s.lifetime;
        if (f >= 1) {
          cloud.splice(i, 1);
          continue;
        }
        const drag = Math.exp(-dt * (p.drag || 0));
        s.dx = (s.dx + dt * acc[0]) * drag;
        s.dy = (s.dy + dt * acc[1]) * drag;
        s.x += dt * s.dx;
        s.y += dt * s.dy;
        const ix = p.curve?.findIndex((k) => k.time > f);
        const first = ix > 0 ? p.curve[ix - 1] : p,
          last = ix > 0 ? p.curve[ix] : null;
        const u = last ? (f - first.time) / (last.time - first.time) : f;
        const color = first.color.map((v, k) =>
          Math.round(
            255 * (v * (1 - u) + (last?.color || p.endColor || p.color)[k] * u),
          ),
        );
        ctx.fillStyle = "rgb(" + color.join(",") + ")";
        const fade = p.fadeIn || 0;
        ctx.globalAlpha = last
          ? first.opacity * (1 - u) + last.opacity * u
          : (f < fade ? f / fade : (1 - f) / (1 - fade)) *
            (p.opacity ?? (smoke ? 0.4 : 1));
        const radius =
          p.size == null
            ? smoke
              ? 10 + f * 46
              : 1.2 + 2 * (1 - f)
            : Math.max(
                0.5,
                scale *
                  0.5 *
                  (first.size * (1 - u) + (last?.size ?? p.endSize) * u),
              );
        if(smoke && radius>1){
          const x=canvas.width/2+s.x*scale;
          const y=canvas.height*(rain?0:spread>1.8?0.5:0.7)-s.y*scale;
          const gradient=ctx.createRadialGradient(x,y,0,x,y,radius);
          gradient.addColorStop(0,ctx.fillStyle);
          gradient.addColorStop(0.52,"rgba("+color.join(",")+",0.55)");
          gradient.addColorStop(1,"rgba("+color.join(",")+",0)");
          ctx.fillStyle=gradient;
        }
        ctx.beginPath();
        ctx.ellipse(
          canvas.width / 2 + s.x * scale,
          canvas.height * (rain ? 0 : spread > 1.8 ? 0.5 : 0.7) - s.y * scale,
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
async function scene(host, a, bytes, views) {
  const [T, { OrbitControls }] = await Promise.all([
    import("three"),
    import("three/addons/controls/OrbitControls.js"),
  ]);
  const anim = a.kind === "animation",
    rig = anim ? mannequin(T, a.payload.rig) : null;
  let model = rig?.root,
    mixer,
    clip;
  if (!anim) {
    const { GLTFLoader } = await import("three/addons/loaders/GLTFLoader.js");
    const manager = new T.LoadingManager();
    manager.setURLModifier((url) => {
      if (url.startsWith("blob:")) return url;
      throw Error("Ressource externe refusée");
    });
    const loaded = await new GLTFLoader(manager).parseAsync(bytes.buffer, "");
    model = loaded.scene;
    clip = loaded.animations[0];
    if (clip) {
      mixer = new T.AnimationMixer(model);
      mixer.clipAction(clip).play();
    }
  }
  const world = new T.Scene(),
    camera = new T.PerspectiveCamera(39, 1, 0.01, 2000);
  const renderer = new T.WebGLRenderer({
    antialias: true,
    alpha: true,
    powerPreference: "low-power",
  });
  renderer.setPixelRatio(Math.min(1.5, devicePixelRatio));
  Object.assign(renderer.domElement.style, { position: "absolute", inset: "0", width: "100%", height: "100%" });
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
  if (views) {
    grid.visible = false;
    world.background = null;
    const capture=document.createElement("canvas");
    capture.width=640;
    capture.height=448;
    const pixels=capture.getContext("2d",{willReadFrequently:true});
    const read=()=>{
      pixels.clearRect(0,0,640,448);
      pixels.drawImage(renderer.domElement,0,0);
      return measureView(pixels.getImageData(0,0,640,448).data,640,448);
    };
    renderer.setPixelRatio(1);
    renderer.setSize(640, 448, false);
    camera.aspect = 640 / 448;
    camera.updateProjectionMatrix();
    for (const [label, x, y, z, t] of [
      ["Front", 0, 0.12, -2.15, 0],
      ["Rear three-quarter", -1.38, 0.86, 1.52, 0],
      ["Elevated side", 1.58, 1.18, -0.75, 0.5],
    ]) {
      if (mixer) mixer.setTime(clip.duration * t);
      const bounds = new T.Box3().setFromObject(model, true);
      const focus = bounds.getCenter(new T.Vector3());
      const axis = new T.Vector3(x, y, z).normalize();
      const right = new T.Vector3().crossVectors(camera.up, axis).normalize();
      const up = new T.Vector3().crossVectors(axis, right);
      const half = bounds.getSize(new T.Vector3()).multiplyScalar(0.5);
      const tan = Math.tan(T.MathUtils.degToRad(camera.fov / 2));
      let distance = 0;
      for (const i of [-1, 1])
        for (const j of [-1, 1])
          for (const k of [-1, 1]) {
            const v = new T.Vector3(half.x * i, half.y * j, half.z * k);
            distance = Math.max(
              distance,
              v.dot(axis) +
                (1.15 *
                  Math.max(
                    Math.abs(v.dot(up)),
                    Math.abs(v.dot(right)) / camera.aspect,
                  )) /
                  tan,
            );
          }
      camera.position
        .copy(focus)
        .addScaledVector(axis, Math.max(0.05, distance));
      camera.lookAt(focus);
      camera.far = Math.max(camera.far, distance + half.length() + 10);
      camera.updateProjectionMatrix();
      paint();
      let stats=read();
      // One corrective framing pass. Never modify the model to hide an issue.
      if(stats.flags.includes("touches frame")){
        camera.position.copy(focus).addScaledVector(axis,Math.max(0.1,distance*1.25));
        camera.far=Math.max(camera.far,distance*1.25+half.length()+10);
        camera.updateProjectionMatrix();
        paint();
        stats={...read(),reframed:true};
      }
      pixels.globalCompositeOperation="destination-over";
      pixels.fillStyle="#252a34";
      pixels.fillRect(0,0,640,448);
      pixels.globalCompositeOperation="source-over";
      const png = capture.toDataURL("image/png");
      if (!png.startsWith("data:image/png;base64,"))
        throw Error("Capture WebGL indisponible");
      views.push(
        { type: "text", text: label + (mixer && t ? " · mid-animation" : "") + " • " + JSON.stringify(stats) },
        { type: "image", mimeType: "image/png", data: png.split(",")[1] },
      );
    }
  } else if (rig || mixer) {
    const bar = node(host, "div", "timeline"),
      toggle = node(bar, "button", "secondary"),
      slider = node(bar, "input"),
      time = node(bar, "small");
    let playing = true,
      start = performance.now(),
      pos = 0;
    const p = mixer ? { duration: clip.duration, frames: [] } : a.payload;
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
    const q1 = new T.Quaternion(),
      q2 = new T.Quaternion(),
      xyz = new T.Euler();
    const arc = (a, b, t) => {
      q1.setFromEuler(xyz.set(...a.map(T.MathUtils.degToRad)));
      q2.setFromEuler(xyz.set(...b.map(T.MathUtils.degToRad)));
      xyz.setFromQuaternion(q1.slerp(q2, t));
      return [xyz.x, xyz.y, xyz.z].map(T.MathUtils.radToDeg);
    };
    function update() {
      if (mixer) mixer.setTime(pos);
      else
        rig.pose(poseAt(p.frames, pos, p.easing === "slerp" ? arc : undefined));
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
      for (const m of [o.material].flat()) {
        m?.map?.dispose();
        m?.dispose();
      }
    });
    light.shadow.dispose();
    renderer.dispose();
    renderer.forceContextLoss();
  };
}
export async function modelViews(kind, bytes) {
  const host = document.createElement("div");
  const content = [
    {
      type: "text",
      text: "Local Three.js render. Check silhouette, proportions, floating parts and material seams. Roblox lighting and collisions still need Studio verification.",
    },
  ];
  const cleanup = await scene(host, { kind }, bytes, content);
  cleanup();
  return { content, isError: false };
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
