<script lang="ts">
  import sceneUrl from '../../assets/scene.jpg';
  import { coverPoint } from '../format';

  let { active = true }: { active?: boolean } = $props();

  let wrap: HTMLDivElement | undefined = $state();
  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);

  const lampPos = $derived(coverPoint(1253 / 2688, 125 / 1512, width, height));
  const smokePos = $derived(coverPoint(1611 / 2688, 490 / 1512, width, height));

  $effect(() => {
    if (!wrap) return;
    const update = () => {
      const rect = wrap!.getBoundingClientRect();
      width = rect.width;
      height = rect.height;
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(wrap);
    window.addEventListener('resize', update);
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', update);
    };
  });

  function makeSmokeSprite(): HTMLCanvasElement {
    const sprite = document.createElement('canvas');
    sprite.width = 160;
    sprite.height = 160;
    const s = sprite.getContext('2d')!;
    const clouds = [
      [80, 83, 64, 0.32],
      [61, 68, 42, 0.28],
      [100, 73, 42, 0.22],
      [81, 105, 46, 0.2],
      [66, 105, 34, 0.2],
      [100, 111, 32, 0.18],
      [80, 49, 35, 0.22],
    ];
    for (const [cx, cy, radius, alpha] of clouds) {
      const g = s.createRadialGradient(cx, cy, 0, cx, cy, radius);
      g.addColorStop(0, `rgba(225, 229, 228, ${alpha})`);
      g.addColorStop(0.45, `rgba(200, 206, 206, ${alpha * 0.55})`);
      g.addColorStop(1, 'rgba(180, 188, 190, 0)');
      s.fillStyle = g;
      s.fillRect(0, 0, 160, 160);
    }
    return sprite;
  }

  $effect(() => {
    const el = canvas;
    const w = width;
    const h = height;
    const on = active;
    if (!el || w <= 0 || h <= 0 || !on) {
      if (el) el.getContext('2d')?.clearRect(0, 0, el.width, el.height);
      return;
    }
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;

    const ctx = el.getContext('2d');
    if (!ctx) return;
    const dpr = Math.min(window.devicePixelRatio || 1, w < 700 ? 1.5 : 2);
    el.width = Math.round(w * dpr);
    el.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const sprite = makeSmokeSprite();
    const [sx, sy] = coverPoint(1611 / 2688, 490 / 1512, w, h);
    const [lx, ly] = coverPoint(1253 / 2688, 125 / 1512, w, h);
    const k = Math.max(0.48, Math.min(1.55, h / 900));
    const maxPuffs = Math.round(62 + 38 * Math.min(1, h / 900));

    interface Puff {
      originX: number;
      originY: number;
      age: number;
      life: number;
      swirl: number;
      amp: number;
      seed: number;
      drift: number;
      vy: number;
      sizeEnd: number;
      alpha: number;
      rot: number;
      rotSpeed: number;
    }
    interface Mote {
      nx: number;
      ny: number;
      phase: number;
      speed: number;
      size: number;
      alpha: number;
    }

    const puffs: Puff[] = [];
    const motes: Mote[] = [];
    for (let i = 0; i < 22; i++) {
      motes.push({
        nx: (Math.random() - 0.5) * 0.22,
        ny: (Math.random() - 0.5) * 0.22,
        phase: Math.random() * Math.PI * 2,
        speed: 0.25 + Math.random() * 0.55,
        size: 0.7 + Math.random() * 1.7,
        alpha: 0.06 + Math.random() * 0.16,
      });
    }

    const spawn = () => {
      const life = 4.6 + Math.random() * 3.1;
      puffs.push({
        originX: sx + (Math.random() - 0.5) * 5 * k,
        originY: sy + (Math.random() - 0.5) * 3 * k,
        age: 0,
        life,
        swirl: 1.05 + Math.random() * 1.2,
        amp: (7 + Math.random() * 24) * k,
        seed: Math.random() * Math.PI * 2,
        drift: (2 + Math.random() * 12) * k,
        vy: -(14 + Math.random() * 16) * k,
        sizeEnd: (24 + Math.random() * 38) * k,
        alpha: 0.09 + Math.random() * 0.11,
        rot: Math.random() * Math.PI * 2,
        rotSpeed: (Math.random() - 0.5) * 0.25,
      });
      if (puffs.length > maxPuffs) puffs.shift();
    };

    // Pre-warm a few wisps so the smoke is already alive on the first frame.
    for (let i = 0; i < 18; i++) {
      spawn();
      const p = puffs[puffs.length - 1];
      p.age = Math.random() * p.life * 0.92;
    }

    let raf = 0;
    let last = performance.now();
    let spawnAcc = 0.9;

    const draw = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      ctx.clearRect(0, 0, w, h);

      // Subtle warm dust in the cone under the lamp.
      ctx.save();
      ctx.globalCompositeOperation = 'screen';
      for (const m of motes) {
        const px = lx + m.nx * w + Math.sin(now * 0.00013 * m.speed + m.phase) * 25 * k;
        const py = ly + 90 * k + ((m.ny * h + now * 0.0007 * m.speed * 16 * k + 2000) % (h * 0.5)) - 80 * k;
        const twinkle = 0.35 + 0.65 * (0.5 + 0.5 * Math.sin(now * 0.0007 * m.speed + m.phase * 2.3));
        ctx.globalAlpha = m.alpha * twinkle;
        ctx.fillStyle = '#ffe0a8';
        ctx.beginPath();
        ctx.arc(px, py, m.size * k, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();

      // Cigarette smoke: slow, soft puffs growing and dissolving as they rise.
      spawnAcc += dt * 10.2;
      while (spawnAcc >= 1) {
        spawnAcc -= 1;
        spawn();
      }
      ctx.save();
      ctx.globalCompositeOperation = 'screen';
      for (const p of puffs) {
        p.age += dt;
        const t = Math.min(1, p.age / p.life);
        if (t >= 1) continue;
        const px = p.originX + Math.sin(p.age * p.swirl + p.seed) * p.amp * (0.15 + 0.85 * t) + p.drift * p.age;
        const py = p.originY + p.vy * p.age;
        const size = (4.5 + (p.sizeEnd - 4.5) * Math.pow(t, 0.72)) * k;
        const fadeIn = Math.min(1, t / 0.14);
        const fadeOut = Math.pow(1 - t, 1.3);
        const wobble = 0.86 + 0.14 * Math.sin(p.seed + p.age * 0.9);
        ctx.globalAlpha = p.alpha * fadeIn * fadeOut * wobble;
        ctx.save();
        ctx.translate(px, py);
        ctx.rotate(p.rot + p.age * p.rotSpeed);
        ctx.drawImage(sprite, -size, -size, size * 2, size * 2);
        ctx.restore();
      }
      ctx.restore();

      for (let i = puffs.length - 1; i >= 0; i--) {
        if (puffs[i].age >= puffs[i].life) puffs.splice(i, 1);
      }
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);

    const onVisibility = () => {
      if (document.hidden) {
        cancelAnimationFrame(raf);
      } else {
        last = performance.now();
        cancelAnimationFrame(raf);
        raf = requestAnimationFrame(draw);
      }
    };
    document.addEventListener('visibilitychange', onVisibility);

    return () => {
      cancelAnimationFrame(raf);
      document.removeEventListener('visibilitychange', onVisibility);
    };
  });
</script>

<div class="scene-wrap" bind:this={wrap} aria-hidden="true">
  <img class="scene" src={sceneUrl} alt="" draggable="false" />
  <div
    class="lamp-glow"
    style:left={`${lampPos[0]}px`}
    style:top={`${lampPos[1]}px`}
  ></div>
  <div
    class="lamp-core"
    style:left={`${lampPos[0]}px`}
    style:top={`${lampPos[1]}px`}
  ></div>
  <div
    class="scene-flicker"
    style={`--lx:${lampPos[0]}px; --ly:${lampPos[1]}px;`}
  ></div>
  <canvas class="fx" bind:this={canvas}></canvas>
  <div class="ember" style:left={`${smokePos[0]}px`} style:top={`${smokePos[1]}px`}></div>
  <div class="vignette"></div>
  <div class="grain"></div>
  <div class="readability"></div>
</div>

<style>
  .scene-wrap {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #0c0d0c;
    pointer-events: none;
  }
  .scene {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center center;
    user-select: none;
    filter: saturate(0.94) contrast(1.03);
  }
  .lamp-glow {
    position: absolute;
    width: min(92vh, 1080px);
    height: min(92vh, 1080px);
    transform: translate(-50%, -50%);
    border-radius: 50%;
    background: radial-gradient(
      circle,
      rgba(255, 214, 135, 0.38) 0%,
      rgba(255, 191, 105, 0.2) 18%,
      rgba(255, 162, 71, 0.08) 42%,
      transparent 69%
    );
    mix-blend-mode: screen;
    opacity: 0.9;
    filter: blur(8px);
    animation: lamp-flicker 9.2s steps(1, end) infinite;
    will-change: opacity;
  }
  .lamp-core {
    position: absolute;
    width: clamp(96px, 19vh, 200px);
    height: clamp(96px, 19vh, 200px);
    transform: translate(-50%, -50%);
    margin: 0;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(255, 246, 211, 0.66) 0%, rgba(255, 211, 137, 0.3) 32%, transparent 72%);
    mix-blend-mode: screen;
    filter: blur(5px);
    animation: core-flicker 9.2s steps(1, end) infinite;
    will-change: opacity;
  }
  .scene-flicker {
    position: absolute;
    inset: 0;
    background: radial-gradient(
      circle at var(--lx) var(--ly),
      transparent 0%,
      transparent 8%,
      rgba(2, 4, 4, 0.26) 48%,
      rgba(1, 3, 3, 0.62) 110%
    );
    opacity: 0.3;
    animation: shadow-flicker 9.2s steps(1, end) infinite;
    will-change: opacity;
  }
  .fx {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .ember {
    position: absolute;
    width: 9px;
    height: 9px;
    margin: -4px 0 0 -4px;
    border-radius: 50%;
    background: radial-gradient(circle, #ffd6a0 0%, #ff7d38 32%, rgba(221, 69, 24, 0) 70%);
    box-shadow: 0 0 13px 4px rgba(255, 107, 44, 0.38);
    mix-blend-mode: screen;
    animation: ember-pulse 4.8s ease-in-out infinite;
    opacity: 0.85;
  }
  .vignette {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at 57% 42%, transparent 32%, rgba(3, 5, 5, 0.22) 68%, rgba(2, 3, 4, 0.6) 100%),
      linear-gradient(90deg, rgba(3, 6, 6, 0.68) 0%, rgba(3, 6, 6, 0.33) 27%, rgba(3, 6, 6, 0.02) 53%, transparent 74%);
  }
  .readability {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(180deg, rgba(4, 6, 6, 0.55) 0%, transparent 17%, transparent 66%, rgba(3, 5, 5, 0.62) 100%);
  }
  .grain {
    position: absolute;
    inset: -20%;
    opacity: 0.12;
    mix-blend-mode: overlay;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.86' numOctaves='3' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)' opacity='.62'/%3E%3C/svg%3E");
    background-size: 180px 180px;
    animation: grain-drift 0.55s steps(2, end) infinite;
  }

  @keyframes lamp-flicker {
    0%, 61%, 63%, 67.8%, 68.5%, 72%, 76.8%, 80%, 88%, 100% { opacity: 0.92; }
    61.2% { opacity: 0.34; }
    61.8% { opacity: 0.8; }
    62.3% { opacity: 0.2; }
    62.8% { opacity: 0.94; }
    67.9% { opacity: 0.46; }
    68.1% { opacity: 0.22; }
    68.9% { opacity: 0.9; }
    72.4% { opacity: 0.58; }
    73% { opacity: 0.86; }
    76.9% { opacity: 0.5; }
    77.3% { opacity: 0.94; }
    80.3% { opacity: 0.6; }
    80.8% { opacity: 0.94; }
    88.2% { opacity: 0.55; }
    88.6% { opacity: 0.92; }
  }
  @keyframes core-flicker {
    0%, 61%, 63%, 67.8%, 68.5%, 72%, 76.8%, 80%, 88%, 100% { opacity: 0.94; }
    61.2% { opacity: 0.28; }
    61.8% { opacity: 0.72; }
    62.3% { opacity: 0.16; }
    62.8% { opacity: 0.96; }
    67.9% { opacity: 0.36; }
    68.1% { opacity: 0.18; }
    68.9% { opacity: 0.9; }
    72.4% { opacity: 0.5; }
    76.9% { opacity: 0.4; }
    80.3% { opacity: 0.52; }
    88.2% { opacity: 0.46; }
  }
  @keyframes shadow-flicker {
    0%, 61%, 63%, 67.8%, 68.5%, 72%, 76.8%, 80%, 88%, 100% { opacity: 0.3; }
    61.2% { opacity: 0.56; }
    62.3% { opacity: 0.66; }
    62.8% { opacity: 0.3; }
    67.9% { opacity: 0.54; }
    68.1% { opacity: 0.63; }
    68.9% { opacity: 0.3; }
    72.4% { opacity: 0.45; }
    76.9% { opacity: 0.58; }
    80.3% { opacity: 0.5; }
    88.2% { opacity: 0.48; }
  }
  @keyframes ember-pulse {
    0%, 100% { opacity: 0.62; transform: scale(0.9); }
    18% { opacity: 0.95; transform: scale(1.12); }
    34% { opacity: 0.68; transform: scale(0.94); }
    47% { opacity: 1; transform: scale(1.16); }
    64% { opacity: 0.7; transform: scale(0.92); }
  }
  @keyframes grain-drift {
    0% { transform: translate(0, 0); }
    25% { transform: translate(-2%, 1%); }
    50% { transform: translate(1%, -2%); }
    75% { transform: translate(2%, 2%); }
    100% { transform: translate(-1%, -1%); }
  }

  @media (max-width: 720px) {
    .vignette {
      background:
        radial-gradient(ellipse at 55% 30%, transparent 28%, rgba(3, 5, 5, 0.25) 68%, rgba(2, 3, 4, 0.65) 100%),
        linear-gradient(180deg, rgba(3, 6, 6, 0.4) 0%, transparent 24%, rgba(3, 5, 5, 0.35) 48%, rgba(3, 5, 5, 0.92) 74%, #050707 100%);
    }
    .grain { opacity: 0.1; }
  }

  @media (prefers-reduced-motion: reduce) {
    .lamp-glow, .lamp-core, .scene-flicker, .grain, .ember {
      animation: none !important;
    }
    .lamp-glow { opacity: 0.85; }
    .scene-flicker { opacity: 0.3; }
  }
</style>
