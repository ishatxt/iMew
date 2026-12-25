/* ============================================================================
   iMew Showcase — Interactive Pixel Cat Engine, Presets & Mini-Demos
   Zero dependencies, 100% vanilla JS, relative-path safe for GitHub Pages.
   ============================================================================ */

(function () {
  "use strict";

  const prefersReducedMotion =
    window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  /* --------------------------------------------------------------------------
     1. Real Coat Presets (exact hex values from presets/patterns/*.json)
     -------------------------------------------------------------------------- */
  const PRESETS = [
    {
      id: "calico",
      name: "Calico",
      dot: "#E8953D",
      baseColor: "#FFFFFF",
      eyeColor: "#1A1A1A",
      eyeBgColor: "#dfece1",
      earL: "#1A1A1A",
      earR: "#E8953D",
      blush: "#fdbfbf",
      noseColor: "#bd7170",
      swatches: ["#FFFFFF", "#E8953D", "#000000", "#B85F1F"],
      hexLabel: "#FFFFFF / #E8953D",
      spots: [
        // Orange & black forehead/cheek patches
        { x: 6, y: 7, w: 5, h: 4, c: "#000000" },
        { x: 11, y: 7, w: 3, h: 3, c: "#000000" },
        { x: 18, y: 7, w: 5, h: 4, c: "#E8953D" },
        { x: 17, y: 8, w: 2, h: 3, c: "#E8953D" },
        { x: 5, y: 12, w: 2, h: 5, c: "#000000" },
        { x: 22, y: 12, w: 2, h: 4, c: "#E8953D" },
        // Body spots
        { x: 5, y: 22, w: 5, h: 6, c: "#000000" },
        { x: 17, y: 22, w: 6, h: 5, c: "#E8953D" },
        { x: 15, y: 25, w: 5, h: 4, c: "#E8953D" },
        { x: 6, y: 27, w: 4, h: 3, c: "#B85F1F" },
        // Tail patches
        { x: 29, y: 24, w: 3, h: 4, c: "#B85F1F" },
        { x: 28, y: 29, w: 3, h: 3, c: "#000000" },
      ],
    },
    {
      id: "cheese",
      name: "Cheese Cat",
      dot: "#e69641",
      baseColor: "#b66e1b",
      eyeColor: "#1A1A1A",
      eyeBgColor: "#FFFFFF",
      earL: "#e69641",
      earR: "#e69641",
      blush: "#f0a656",
      noseColor: "#5B3E25",
      swatches: ["#b66e1b", "#e69641", "#f0a656", "#d0853f"],
      hexLabel: "#b66e1b / #e69641",
      spots: [
        // Golden belly & face glow
        { x: 6, y: 8, w: 17, h: 11, c: "#e69641" },
        { x: 10, y: 15, w: 9, h: 5, c: "#f0a656" },
        // Tabby M stripes
        { x: 12, y: 7, w: 1, h: 3, c: "#b66e1b" },
        { x: 14, y: 7, w: 1, h: 4, c: "#b66e1b" },
        { x: 16, y: 7, w: 1, h: 3, c: "#b66e1b" },
        { x: 5, y: 10, w: 2, h: 1, c: "#d0853f" },
        { x: 22, y: 10, w: 2, h: 1, c: "#d0853f" },
        // Body stripes
        { x: 5, y: 22, w: 18, h: 9, c: "#e69641" },
        { x: 9, y: 24, w: 10, h: 6, c: "#f0a656" },
        { x: 6, y: 23, w: 2, h: 4, c: "#b66e1b" },
        { x: 21, y: 23, w: 2, h: 4, c: "#b66e1b" },
        { x: 29, y: 24, w: 2, h: 2, c: "#d0853f" },
        { x: 29, y: 28, w: 2, h: 2, c: "#d0853f" },
      ],
    },
    {
      id: "mackerel",
      name: "Mackerel Tabby",
      dot: "#886943",
      baseColor: "#FFFFFF",
      eyeColor: "#1A1A1A",
      eyeBgColor: "#FFFFFF",
      earL: "#403e3b",
      earR: "#403e3b",
      blush: "#b38f65",
      noseColor: "#372b1a",
      swatches: ["#FFFFFF", "#886943", "#372b1a", "#9b805f"],
      hexLabel: "#886943 / #372b1a",
      spots: [
        // Tabby hood
        { x: 5, y: 7, w: 19, h: 7, c: "#886943" },
        { x: 6, y: 7, w: 17, h: 2, c: "#403e3b" },
        { x: 11, y: 7, w: 1, h: 4, c: "#372b1a" },
        { x: 14, y: 7, w: 1, h: 5, c: "#372b1a" },
        { x: 17, y: 7, w: 1, h: 4, c: "#372b1a" },
        { x: 10, y: 15, w: 9, h: 4, c: "#FFFFFF" },
        // Muzzle & cheek tan
        { x: 5, y: 14, w: 4, h: 3, c: "#9b805f" },
        { x: 20, y: 14, w: 4, h: 3, c: "#9b805f" },
        // Back mackerel stripes
        { x: 5, y: 22, w: 18, h: 7, c: "#886943" },
        { x: 9, y: 25, w: 10, h: 6, c: "#FFFFFF" },
        { x: 6, y: 22, w: 2, h: 5, c: "#372b1a" },
        { x: 11, y: 22, w: 2, h: 3, c: "#372b1a" },
        { x: 16, y: 22, w: 2, h: 3, c: "#372b1a" },
        { x: 21, y: 22, w: 2, h: 5, c: "#372b1a" },
        { x: 29, y: 24, w: 3, h: 3, c: "#372b1a" },
        { x: 29, y: 29, w: 2, h: 2, c: "#403e3b" },
      ],
    },
    {
      id: "siamese",
      name: "Siamese",
      dot: "#726055",
      baseColor: "#f2f2f2",
      eyeColor: "#000000",
      eyeBgColor: "#FFFFFF",
      earL: "#45352b",
      earR: "#45352b",
      blush: "#a79f9a",
      noseColor: "#45352b",
      swatches: ["#f2f2f2", "#45352b", "#726055", "#a79f9a"],
      hexLabel: "#f2f2f2 / #45352b",
      spots: [
        // Seal-point face mask
        { x: 7, y: 11, w: 15, h: 7, c: "#a79f9a" },
        { x: 8, y: 12, w: 13, h: 6, c: "#726055" },
        { x: 10, y: 14, w: 9, h: 4, c: "#45352b" },
        { x: 6, y: 7, w: 5, h: 2, c: "#8e7c71" },
        { x: 18, y: 7, w: 5, h: 2, c: "#8e7c71" },
        // Dark paws & tail tip
        { x: 5, y: 29, w: 5, h: 3, c: "#45352b" },
        { x: 19, y: 29, w: 5, h: 3, c: "#45352b" },
        { x: 28, y: 24, w: 4, h: 5, c: "#45352b" },
        { x: 27, y: 29, w: 3, h: 2, c: "#726055" },
      ],
    },
    {
      id: "russian",
      name: "Russian Blue",
      dot: "#4d4d4d",
      baseColor: "#4d4d4d",
      eyeColor: "#2f009e",
      eyeBgColor: "#a0983b",
      earL: "#4d4d4d",
      earR: "#4d4d4d",
      blush: "#6c6c78",
      noseColor: "#231F20",
      swatches: ["#4d4d4d", "#2f009e", "#a0983b"],
      hexLabel: "#4d4d4d / #a0983b",
      spots: [],
    },
    {
      id: "black",
      name: "Black Cat",
      dot: "#1A1A1A",
      baseColor: "#1A1A1A",
      eyeColor: "#1A1A1A",
      eyeBgColor: "#FFFFFF",
      earL: "#1A1A1A",
      earR: "#1A1A1A",
      blush: "#3a3034",
      noseColor: "#443a3e",
      swatches: ["#1A1A1A", "#FFFFFF"],
      hexLabel: "#1A1A1A",
      spots: [],
    },
    {
      id: "white",
      name: "White Cat",
      dot: "#FFFFFF",
      baseColor: "#FFFFFF",
      eyeColor: "#1A1A1A",
      eyeBgColor: "#FFFFFF",
      earL: "#FFFFFF",
      earR: "#FFFFFF",
      blush: "#ffd1dc",
      noseColor: "#e88da3",
      swatches: ["#FFFFFF", "#1A1A1A", "#ffd1dc"],
      hexLabel: "#FFFFFF",
      spots: [],
    },
  ];

  /* Exact 8x6 pixel heart from /workspace/assets/svg/heart.svg */
  const HEART_PIXELS = [
    [0, 1, 1, 0, 0, 1, 1, 0],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1],
    [0, 1, 1, 1, 1, 1, 1, 0],
    [0, 0, 1, 1, 1, 1, 0, 0],
    [0, 0, 0, 1, 1, 0, 0, 0],
  ];

  /* Agent hooks data matching imew-rs CLI & log monitors */
  const AGENTS = {
    claude: {
      name: "Claude Code",
      method: "HTTP Hook",
      snippet: "imew hook claude stop",
      note: "Streams tool start, thinking, coding, and completion hooks straight to 127.0.0.1:23456/agent-state.",
      messages: {
        idle: "Waiting for your next prompt…",
        thinking: "Claude is planning changes…",
        coding: "Writing Rust & tests fast!",
        done: "Claude finished! Check the diff!",
      },
    },
    cursor: {
      name: "Cursor",
      method: "Hook + Log Monitor",
      snippet: "imew hook cursor postToolUse",
      note: "Combines instant Cursor hook events with background log monitoring for smooth state transitions.",
      messages: {
        idle: "Watching Cursor workspace…",
        thinking: "Cursor is reading context…",
        coding: "Editing files across tabs…",
        done: "Edits applied cleanly!",
      },
    },
    antigravity: {
      name: "Antigravity",
      method: "HTTP Hook",
      snippet: "imew hook antigravity finish",
      note: "Zero-overhead Rust CLI forwarder fires in under 5ms whenever Antigravity changes step.",
      messages: {
        idle: "Ready for launch!",
        thinking: "Mapping out the plan…",
        coding: "Building & verifying live…",
        done: "All checks green!",
      },
    },
    codex: {
      name: "Codex",
      method: "Log Monitor",
      snippet: "~/.local/bin/imew check-hooks",
      note: "Watches local Codex session logs automatically with no manual config edits required.",
      messages: {
        idle: "Listening to Codex logs…",
        thinking: "Codex is reasoning…",
        coding: "Generating patches…",
        done: "Codex run complete!",
      },
    },
    kiro: {
      name: "Kiro",
      method: "Log Monitor",
      snippet: "~/.local/bin/imew install-hooks",
      note: "Tracks Kiro activity in the background and wakes the cat the moment a task completes.",
      messages: {
        idle: "Cozy and watching Kiro…",
        thinking: "Kiro is analyzing specs…",
        coding: "Implementing tasks…",
        done: "Kiro finished the task!",
      },
    },
  };

  /* --------------------------------------------------------------------------
     2. Shared App State
     -------------------------------------------------------------------------- */
  const state = {
    activePresetId: "calico",
    soundEnabled: true,
    cursorNormX: 0,
    cursorNormY: 0,
    heroAction: "idle",
    heroActionUntil: 0,
    nextBlinkAt: performance.now() + 2600,
    isBlinking: false,
    agentId: "claude",
    agentStep: "idle",
    agentCycleTimer: null,
    typingPaw: null, // "left" | "right" | null
    typingUntil: 0,
    tapCount: 0,
    paintColor: "#FF8E5E",
    customSpots: Array.from({ length: 6 }, () => Array(8).fill(null)),
  };

  function getActivePreset() {
    return PRESETS.find((p) => p.id === state.activePresetId) || PRESETS[0];
  }

  function isDarkTheme() {
    return document.documentElement.getAttribute("data-theme") === "dark";
  }

  /* --------------------------------------------------------------------------
     3. Synthesized Web Audio API Cute Meow Chime
     -------------------------------------------------------------------------- */
  let audioCtx = null;

  function playMeowChime(pitchShift) {
    if (!state.soundEnabled) return;
    try {
      const AudioContextCtor = window.AudioContext || window.webkitAudioContext;
      if (!AudioContextCtor) return;
      if (!audioCtx) audioCtx = new AudioContextCtor();
      if (audioCtx.state === "suspended") {
        audioCtx.resume().catch(() => {});
      }

      const now = audioCtx.currentTime;
      const mult = pitchShift || 1;
      const osc = audioCtx.createOscillator();
      const gain = audioCtx.createGain();
      const filter = audioCtx.createBiquadFilter();

      osc.type = "triangle";
      osc.frequency.setValueAtTime(520 * mult, now);
      osc.frequency.exponentialRampToValueAtTime(860 * mult, now + 0.085);
      osc.frequency.exponentialRampToValueAtTime(600 * mult, now + 0.24);
      osc.frequency.exponentialRampToValueAtTime(480 * mult, now + 0.32);

      filter.type = "lowpass";
      filter.frequency.setValueAtTime(2200, now);

      gain.gain.setValueAtTime(0.001, now);
      gain.gain.linearRampToValueAtTime(0.11, now + 0.04);
      gain.gain.exponentialRampToValueAtTime(0.06, now + 0.16);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.34);

      osc.connect(filter);
      filter.connect(gain);
      gain.connect(audioCtx.destination);
      osc.start(now);
      osc.stop(now + 0.36);
    } catch (_) {
      // Silently ignore audio errors on locked browsers
    }
  }

  function playTapTick() {
    if (!state.soundEnabled) return;
    try {
      const AudioContextCtor = window.AudioContext || window.webkitAudioContext;
      if (!AudioContextCtor) return;
      if (!audioCtx) audioCtx = new AudioContextCtor();
      if (audioCtx.state === "suspended") return;

      const now = audioCtx.currentTime;
      const osc = audioCtx.createOscillator();
      const gain = audioCtx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(480 + Math.random() * 140, now);
      gain.gain.setValueAtTime(0.035, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.055);
      osc.connect(gain);
      gain.connect(audioCtx.destination);
      osc.start(now);
      osc.stop(now + 0.06);
    } catch (_) {}
  }

  /* --------------------------------------------------------------------------
     4. Crisp Pixel-Art Cat Renderer (Authentic 36×36 silhouette + 1px outline)
     -------------------------------------------------------------------------- */
  function createGrid(w, h) {
    return Array.from({ length: h }, () => Array(w).fill(null));
  }

  function fillRectGrid(grid, x, y, w, h, color) {
    const gh = grid.length;
    const gw = grid[0].length;
    for (let py = y; py < y + h; py++) {
      if (py < 0 || py >= gh) continue;
      for (let px = x; px < x + w; px++) {
        if (px < 0 || px >= gw) continue;
        grid[py][px] = color;
      }
    }
  }

  function setPixel(grid, x, y, color) {
    if (y >= 0 && y < grid.length && x >= 0 && x < grid[0].length) {
      grid[y][x] = color;
    }
  }

  function buildCatGrid(preset, opts) {
    const {
      pose = "idle",
      time = 0,
      lookX = 0,
      lookY = 0,
      blink = false,
      applyCustomSpots = false,
      typingPaw = null,
    } = opts || {};

    const W = 38;
    const H = 38;
    const grid = createGrid(W, H);

    // Subtle dark-mode outline contrast so Black Cat pops on Midnight Cat bg
    const outlineColor =
      isDarkTheme() && preset.id === "black" ? "#7b727d" : "#181416";

    const offX = 3;
    const bob =
      pose === "jump"
        ? -4
        : pose === "coding"
          ? Math.round(Math.sin(time * 0.018) * 1)
          : Math.round(Math.sin(time * 0.0032) > 0.65 ? -1 : 0);
    const offY = 2 + bob;

    if (pose === "sleeping") {
      // Curled cozy sleeping loaf (38x26 centered lower)
      const sy = 14 + (Math.sin(time * 0.0022) > 0.4 ? 1 : 0);
      const bodyColor = preset.baseColor;
      // Body dome
      fillRectGrid(grid, 7, sy + 7, 22, 10, bodyColor);
      fillRectGrid(grid, 9, sy + 5, 18, 12, bodyColor);
      fillRectGrid(grid, 12, sy + 4, 12, 2, bodyColor);
      // Tail tucked in front
      fillRectGrid(grid, 22, sy + 12, 7, 4, preset.earR || bodyColor);
      fillRectGrid(grid, 27, sy + 10, 4, 5, preset.earR || bodyColor);
      // Head resting left
      fillRectGrid(grid, 6, sy + 6, 12, 10, bodyColor);
      fillRectGrid(grid, 7, sy + 4, 10, 2, bodyColor);
      // Ears
      fillRectGrid(grid, 7, sy + 1, 3, 4, preset.earL);
      fillRectGrid(grid, 8, sy + 2, 1, 2, preset.blush);
      fillRectGrid(grid, 13, sy + 1, 3, 4, preset.earR);
      fillRectGrid(grid, 14, sy + 2, 1, 2, preset.blush);
      // Coat patches on sleeping cat
      if (preset.id === "calico") {
        fillRectGrid(grid, 16, sy + 5, 7, 6, "#E8953D");
        fillRectGrid(grid, 21, sy + 8, 5, 5, "#000000");
        fillRectGrid(grid, 7, sy + 5, 4, 4, "#000000");
      } else if (preset.id === "cheese") {
        fillRectGrid(grid, 8, sy + 6, 18, 8, "#e69641");
        fillRectGrid(grid, 15, sy + 6, 2, 5, "#b66e1b");
        fillRectGrid(grid, 20, sy + 6, 2, 5, "#b66e1b");
      } else if (preset.id === "mackerel") {
        fillRectGrid(grid, 15, sy + 5, 11, 6, "#886943");
        fillRectGrid(grid, 17, sy + 5, 2, 5, "#372b1a");
        fillRectGrid(grid, 21, sy + 5, 2, 5, "#372b1a");
      } else if (preset.id === "siamese") {
        fillRectGrid(grid, 7, sy + 9, 10, 5, "#726055");
        fillRectGrid(grid, 27, sy + 10, 4, 4, "#45352b");
      }
      // Closed peaceful eyes & tiny blush
      const eyeInk =
        preset.id === "black" || preset.id === "russian" ? "#fff5ec" : "#181416";
      fillRectGrid(grid, 8, sy + 10, 3, 1, eyeInk);
      fillRectGrid(grid, 13, sy + 10, 3, 1, eyeInk);
      setPixel(grid, 7, sy + 12, preset.blush);
      setPixel(grid, 16, sy + 12, preset.blush);

      return applyOutlineDilation(grid, outlineColor);
    }

    const stretchX = pose === "stretch" ? 3 : 0;
    const bodyBase = preset.baseColor;

    // 1. Tail (wagging gently!)
    const tailWag = Math.round(Math.sin(time * (pose === "done" ? 0.016 : 0.0045)) * 1);
    const tailX = offX + 25 + stretchX;
    fillRectGrid(grid, tailX - 2, offY + 29, 4, 2, bodyBase);
    fillRectGrid(grid, tailX + 1, offY + 26 + tailWag, 2, 5, bodyBase);
    fillRectGrid(grid, tailX + 2, offY + 23 + tailWag, 2, 5, bodyBase);

    // 2. Body (inspired directly by cat.svg)
    const bodyX = offX + 4 - (pose === "stretch" ? 1 : 0);
    const bodyW = 19 + stretchX * 2;
    const bodyY = offY + (pose === "stretch" ? 23 : 21);
    const bodyH = pose === "stretch" ? 8 : 10;
    fillRectGrid(grid, bodyX, bodyY, bodyW, bodyH, bodyBase);
    fillRectGrid(grid, bodyX + 1, bodyY - 1, bodyW - 2, bodyH + 2, bodyBase);
    // Cute paws at bottom
    const leftPawLift = typingPaw === "left" ? -2 : 0;
    const rightPawLift = typingPaw === "right" ? -2 : 0;
    if (pose !== "jump") {
      fillRectGrid(grid, bodyX + 2, offY + 30 + leftPawLift, 5, 3, bodyBase);
      fillRectGrid(grid, bodyX + bodyW - 7, offY + 30 + rightPawLift, 5, 3, bodyBase);
    } else {
      // Outstretched jump paws
      fillRectGrid(grid, bodyX - 1, offY + 29, 4, 4, bodyBase);
      fillRectGrid(grid, bodyX + bodyW - 3, offY + 29, 4, 4, bodyBase);
    }

    // 3. Head (rounded pixel cat silhouette matching cat.svg)
    const hx = offX + 5;
    const hy = offY + (pose === "stretch" ? 9 : 6);
    fillRectGrid(grid, hx, hy + 1, 18, 12, bodyBase);
    fillRectGrid(grid, hx - 1, hy + 3, 20, 9, bodyBase);
    fillRectGrid(grid, hx + 1, hy, 16, 14, bodyBase);
    fillRectGrid(grid, hx + 3, hy + 14, 12, 1, bodyBase);

    // 4. Ears (left & right with inner pastel tint)
    // Left ear
    fillRectGrid(grid, hx + 1, hy - 3, 4, 4, preset.earL);
    fillRectGrid(grid, hx + 2, hy - 5, 2, 3, preset.earL);
    setPixel(grid, hx + 2, hy - 2, preset.blush);
    setPixel(grid, hx + 3, hy - 1, preset.blush);
    // Right ear
    fillRectGrid(grid, hx + 13, hy - 3, 4, 4, preset.earR);
    fillRectGrid(grid, hx + 14, hy - 5, 2, 3, preset.earR);
    setPixel(grid, hx + 15, hy - 2, preset.blush);
    setPixel(grid, hx + 14, hy - 1, preset.blush);

    // 5. Coat spots from exact preset palette
    preset.spots.forEach((s) => {
      fillRectGrid(grid, offX + s.x, offY + s.y + (s.y < 20 ? (pose === "stretch" ? 3 : 0) : 0), s.w, s.h, s.c);
    });

    // Re-apply tail tip color for presets with marked tails
    if (preset.id === "siamese") {
      fillRectGrid(grid, tailX + 1, offY + 23 + tailWag, 3, 5, "#45352b");
    } else if (preset.id === "calico") {
      fillRectGrid(grid, tailX + 1, offY + 23 + tailWag, 3, 4, "#B85F1F");
    }

    // 6. Custom forehead spots painted in the mini Pattern Editor!
    if (applyCustomSpots) {
      for (let ry = 0; ry < 6; ry++) {
        for (let cx = 0; cx < 8; cx++) {
          const color = state.customSpots[ry][cx];
          if (color) {
            fillRectGrid(grid, hx + 1 + cx * 2, hy + ry, 2, 1, color);
          }
        }
      }
    }

    // 7. Eyes (cursor tracking, natural blink, or happy pose eyes)
    const eyeY = hy + 5;
    const lx = hx + 3;
    const rx = hx + 11;

    const happyEyes = pose === "pet" || pose === "jump" || pose === "stretch" || pose === "done";
    const eyeInk = preset.eyeColor;
    const sclera = preset.eyeBgColor;

    if (happyEyes) {
      // Cute ^ ^ chevron happy eyes
      const chevColor =
        preset.id === "black" || preset.id === "russian" ? "#FFFFFF" : "#181416";
      // Left ^
      setPixel(grid, lx, eyeY + 2, chevColor);
      setPixel(grid, lx + 1, eyeY + 1, chevColor);
      setPixel(grid, lx + 2, eyeY + 1, chevColor);
      setPixel(grid, lx + 3, eyeY + 2, chevColor);
      // Right ^
      setPixel(grid, rx, eyeY + 2, chevColor);
      setPixel(grid, rx + 1, eyeY + 1, chevColor);
      setPixel(grid, rx + 2, eyeY + 1, chevColor);
      setPixel(grid, rx + 3, eyeY + 2, chevColor);
    } else if (blink) {
      const blinkColor =
        preset.id === "black" || preset.id === "russian" ? "#FFFFFF" : "#181416";
      fillRectGrid(grid, lx, eyeY + 2, 4, 1, blinkColor);
      fillRectGrid(grid, rx, eyeY + 2, 4, 1, blinkColor);
    } else {
      // Big expressive iMew sclera eyes
      fillRectGrid(grid, lx, eyeY, 4, 4, sclera);
      fillRectGrid(grid, rx, eyeY, 4, 4, sclera);
      // Pupil offset following cursor (or looking up-right when thinking)
      const pxOff = pose === "thinking" ? 1 : Math.round(lookX);
      const pyOff = pose === "thinking" ? 0 : Math.round(lookY);
      const pLx = Math.max(lx, Math.min(lx + 2, lx + 1 + pxOff));
      const pRx = Math.max(rx, Math.min(rx + 2, rx + 1 + pxOff));
      const pY = Math.max(eyeY, Math.min(eyeY + 2, eyeY + 1 + pyOff));
      fillRectGrid(grid, pLx, pY, 2, 2, eyeInk);
      fillRectGrid(grid, pRx, pY, 2, 2, eyeInk);
      // Tiny sparkle glint
      setPixel(grid, pLx, pY, "#FFFFFF");
      setPixel(grid, pRx, pY, "#FFFFFF");
    }

    // 8. Cute nose + blush cheeks
    fillRectGrid(grid, hx + 8, hy + 9, 2, 1, preset.noseColor);
    setPixel(grid, hx + 1, hy + 9, preset.blush);
    setPixel(grid, hx + 2, hy + 9, preset.blush);
    setPixel(grid, hx + 15, hy + 9, preset.blush);
    setPixel(grid, hx + 16, hy + 9, preset.blush);

    // 9. Pixel outline dilation pass around silhouette
    const outlined = applyOutlineDilation(grid, outlineColor);

    // 10. Crisp whiskers outside face (matching cat.svg lines!)
    const whiskerColor =
      isDarkTheme() && preset.id === "black" ? "#b6abb7" : "#181416";
    fillRectGrid(outlined, hx - 5, hy + 7, 4, 1, whiskerColor);
    fillRectGrid(outlined, hx - 5, hy + 10, 4, 1, whiskerColor);
    fillRectGrid(outlined, hx + 19, hy + 7, 4, 1, whiskerColor);
    fillRectGrid(outlined, hx + 19, hy + 10, 4, 1, whiskerColor);

    // 11. Floating state accents (thought dots / celebratory sparkle)
    if (pose === "thinking") {
      const bounce = Math.round(Math.sin(time * 0.008) * 1);
      fillRectGrid(outlined, 28, 3 + bounce, 2, 2, "#8470e6");
      fillRectGrid(outlined, 31, 1 - bounce, 2, 2, "#a392ff");
    } else if (pose === "done") {
      const twinkle = Math.sin(time * 0.012) > 0;
      const starC = twinkle ? "#ffb84d" : "#42b88f";
      setPixel(outlined, 31, 4, starC);
      setPixel(outlined, 30, 5, starC);
      setPixel(outlined, 31, 5, "#FFFFFF");
      setPixel(outlined, 32, 5, starC);
      setPixel(outlined, 31, 6, starC);
    }

    return outlined;
  }

  function applyOutlineDilation(grid, outlineColor) {
    const H = grid.length;
    const W = grid[0].length;
    const out = grid.map((row) => row.slice());
    const dirs = [
      [-1, 0],
      [1, 0],
      [0, -1],
      [0, 1],
    ];
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        if (grid[y][x] !== null) continue;
        for (let d = 0; d < dirs.length; d++) {
          const nx = x + dirs[d][0];
          const ny = y + dirs[d][1];
          if (ny >= 0 && ny < H && nx >= 0 && nx < W && grid[ny][nx] !== null) {
            out[y][x] = outlineColor;
            break;
          }
        }
      }
    }
    return out;
  }

  function drawGridToCanvas(canvas, grid, scale, yOffset) {
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.imageSmoothingEnabled = false;

    const gw = grid[0].length;
    const gh = grid.length;
    const s = scale || Math.floor(Math.min(canvas.width / gw, canvas.height / gh));
    const startX = Math.floor((canvas.width - gw * s) / 2);
    const startY = Math.floor((canvas.height - gh * s) / 2) + (yOffset || 0);

    for (let y = 0; y < gh; y++) {
      for (let x = 0; x < gw; x++) {
        const c = grid[y][x];
        if (!c) continue;
        ctx.fillStyle = c;
        ctx.fillRect(startX + x * s, startY + y * s, s, s);
      }
    }
  }

  /* Dedicated mini paw-tapper canvas for Global Typing Reactions card */
  function drawTypingCanvas(canvas, preset, activePaw) {
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.imageSmoothingEnabled = false;

    const s = 4;
    const ox = 20;
    const oy = 14;
    const ink = isDarkTheme() && preset.id === "black" ? "#8d8490" : "#181416";
    const fur = preset.baseColor;

    // Tiny desk edge
    ctx.fillStyle = isDarkTheme() ? "#3d3345" : "#e8d9cb";
    ctx.fillRect(10, 96, 160, 12);
    ctx.fillStyle = ink;
    ctx.fillRect(10, 96, 160, 3);

    // Mini keyboard strip on desk
    ctx.fillStyle = isDarkTheme() ? "#251f2b" : "#fffaf4";
    ctx.fillRect(36, 90, 108, 12);
    ctx.strokeStyle = ink;
    ctx.lineWidth = 3;
    ctx.strokeRect(36, 90, 108, 12);

    // Peeking cat head behind desk
    const g = createGrid(36, 20);
    fillRectGrid(g, 8, 4, 18, 12, fur);
    fillRectGrid(g, 9, 2, 16, 14, fur);
    fillRectGrid(g, 9, 0, 4, 4, preset.earL);
    fillRectGrid(g, 21, 0, 4, 4, preset.earR);
    setPixel(g, 10, 1, preset.blush);
    setPixel(g, 23, 1, preset.blush);
    // Eyes
    fillRectGrid(g, 11, 8, 3, 3, preset.eyeBgColor);
    fillRectGrid(g, 20, 8, 3, 3, preset.eyeBgColor);
    fillRectGrid(g, 12, 9, 2, 2, preset.eyeColor);
    fillRectGrid(g, 21, 9, 2, 2, preset.eyeColor);
    setPixel(g, 16, 12, preset.noseColor);
    setPixel(g, 17, 12, preset.noseColor);
    const out = applyOutlineDilation(g, ink);
    for (let y = 0; y < out.length; y++) {
      for (let x = 0; x < out[0].length; x++) {
        if (!out[y][x]) continue;
        ctx.fillStyle = out[y][x];
        ctx.fillRect(ox + x * s, oy + y * s, s, s);
      }
    }

    // Left & right tapping paws!
    const drawPaw = (px, py, down) => {
      const y = down ? py + 8 : py - 4;
      ctx.fillStyle = ink;
      ctx.fillRect(px - 3, y - 3, 28, 22);
      ctx.fillStyle = fur;
      ctx.fillRect(px, y, 22, 16);
      // Toe beans!
      ctx.fillStyle = preset.blush;
      ctx.fillRect(px + 4, y + 6, 4, 4);
      ctx.fillRect(px + 10, y + 4, 4, 4);
      ctx.fillRect(px + 16, y + 6, 4, 4);
    };

    drawPaw(50, 74, activePaw === "left");
    drawPaw(108, 74, activePaw === "right");
  }

  /* --------------------------------------------------------------------------
     5. Floating Pixel Heart Spawner (uses exact HEART_PIXELS)
     -------------------------------------------------------------------------- */
  function spawnHearts(count) {
    const layer = document.getElementById("hero-hearts");
    if (!layer) return;
    for (let i = 0; i < count; i++) {
      const c = document.createElement("canvas");
      c.width = 24;
      c.height = 18;
      c.className = "floating-heart";
      const ctx = c.getContext("2d");
      const color = i % 2 === 0 ? "#FF5C8A" : "#FF1010";
      ctx.fillStyle = color;
      for (let y = 0; y < HEART_PIXELS.length; y++) {
        for (let x = 0; x < HEART_PIXELS[0].length; x++) {
          if (HEART_PIXELS[y][x]) {
            ctx.fillRect(x * 3, y * 3, 3, 3);
          }
        }
      }
      const leftPct = 36 + Math.random() * 28;
      const topPct = 24 + Math.random() * 18;
      const drift = (Math.random() - 0.5) * 44;
      c.style.left = leftPct + "%";
      c.style.top = topPct + "%";
      c.style.setProperty("--drift", drift + "px");
      c.style.animationDelay = i * 90 + "ms";
      layer.appendChild(c);
      window.setTimeout(() => c.remove(), 1250);
    }
  }

  /* --------------------------------------------------------------------------
     6. Hero Speech Bubble & Actions
     -------------------------------------------------------------------------- */
  const SPEECH_LINES = {
    pet: ["Purrr… so cozy!", "More headpats please!", "Happy little cat!"],
    jump: ["Boing! Build passed!", "Wheee! Zero lag!", "Up and away!"],
    stretch: ["Biiig stretch!", "Don't forget posture!", "Ah, that feels nice!"],
    meow: ["Meow! Ready to code!", "Mrrp! Need coffee?", "Nya~ <25 MB RAM!"],
  };

  function setHeroSpeech(text) {
    const el = document.getElementById("hero-speech");
    if (!el) return;
    el.textContent = text;
    el.classList.remove("is-popping");
    void el.offsetWidth;
    el.classList.add("is-popping");
  }

  function triggerHeroAction(action) {
    const lines = SPEECH_LINES[action] || SPEECH_LINES.meow;
    const msg = lines[Math.floor(Math.random() * lines.length)];
    state.heroAction = action === "meow" ? "pet" : action;
    state.heroActionUntil = performance.now() + (action === "stretch" ? 1300 : 950);
    setHeroSpeech(msg);

    if (action === "pet") {
      spawnHearts(3);
      playMeowChime(1.12);
    } else if (action === "jump") {
      playMeowChime(1.28);
      if (window.gsap && !prefersReducedMotion) {
        gsap.fromTo(
          "#hero-cat-canvas",
          { y: 0, scaleY: 0.9, scaleX: 1.08 },
          { y: -22, scaleY: 1.06, scaleX: 0.95, duration: 0.22, ease: "power2.out", yoyo: true, repeat: 1 }
        );
      }
    } else if (action === "stretch") {
      playMeowChime(0.92);
      if (window.gsap && !prefersReducedMotion) {
        gsap.fromTo(
          "#hero-cat-canvas",
          { scaleX: 1, scaleY: 1 },
          { scaleX: 1.12, scaleY: 0.92, duration: 0.35, ease: "back.out(1.6)", yoyo: true, repeat: 1 }
        );
      }
    } else if (action === "meow") {
      spawnHearts(2);
      playMeowChime(1.0);
    }
    if (window.__imewRedraw) window.__imewRedraw();
  }

  /* --------------------------------------------------------------------------
     7. Coat Preset Switcher Rendering
     -------------------------------------------------------------------------- */
  function renderCoatCards() {
    const grid = document.getElementById("coat-grid");
    if (!grid) return;
    grid.innerHTML = "";

    PRESETS.forEach((preset) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "coat-card" + (preset.id === state.activePresetId ? " is-active" : "");
      btn.setAttribute("role", "listitem");
      btn.setAttribute("aria-pressed", preset.id === state.activePresetId ? "true" : "false");
      btn.dataset.presetId = preset.id;

      const wrap = document.createElement("div");
      wrap.className = "coat-preview-wrap";
      const canvas = document.createElement("canvas");
      canvas.width = 114;
      canvas.height = 114;
      canvas.setAttribute("aria-hidden", "true");
      drawGridToCanvas(canvas, buildCatGrid(preset, { pose: "idle", time: 0 }), 3);
      wrap.appendChild(canvas);

      const name = document.createElement("span");
      name.className = "coat-name";
      name.textContent = preset.name;

      const swatches = document.createElement("div");
      swatches.className = "coat-swatches";
      preset.swatches.forEach((hex) => {
        const dot = document.createElement("span");
        dot.className = "swatch-dot";
        dot.style.backgroundColor = hex;
        dot.title = hex;
        swatches.appendChild(dot);
      });

      const hexLabel = document.createElement("span");
      hexLabel.className = "coat-hex";
      hexLabel.textContent = preset.hexLabel;

      btn.append(wrap, name, swatches, hexLabel);
      btn.addEventListener("click", () => selectPreset(preset.id));
      grid.appendChild(btn);
    });
  }

  function refreshCoatCardPreviews() {
    document.querySelectorAll(".coat-card").forEach((card) => {
      const id = card.dataset.presetId;
      const preset = PRESETS.find((p) => p.id === id);
      const canvas = card.querySelector("canvas");
      if (preset && canvas) {
        drawGridToCanvas(canvas, buildCatGrid(preset, { pose: "idle", time: 0 }), 3);
      }
    });
  }

  function selectPreset(presetId) {
    const preset = PRESETS.find((p) => p.id === presetId);
    if (!preset) return;
    state.activePresetId = preset.id;

    document.querySelectorAll(".coat-card").forEach((card) => {
      const active = card.dataset.presetId === presetId;
      card.classList.toggle("is-active", active);
      card.setAttribute("aria-pressed", active ? "true" : "false");
    });

    const dot = document.getElementById("hero-coat-dot");
    const name = document.getElementById("hero-coat-name");
    if (dot) dot.style.backgroundColor = preset.dot;
    if (name) name.textContent = preset.name;

    setHeroSpeech(`${preset.name} coat equipped!`);
    spawnHearts(1);
    playMeowChime(1.06);

    if (window.gsap && !prefersReducedMotion) {
      gsap.fromTo(
        "#hero-cat-canvas",
        { scale: 0.84, rotate: -3 },
        { scale: 1, rotate: 0, duration: 0.45, ease: "back.out(1.7)" }
      );
    }

    drawTypingCanvas(
      document.getElementById("typing-cat-canvas"),
      preset,
      state.typingPaw
    );
    if (window.__imewRedraw) window.__imewRedraw();
  }

  /* --------------------------------------------------------------------------
     8. AI Agent Hooks Interactive Demo
     -------------------------------------------------------------------------- */
  const AGENT_STEPS = ["idle", "thinking", "coding", "done"];

  function updateAgentUI() {
    const agent = AGENTS[state.agentId] || AGENTS.claude;
    const step = state.agentStep;

    document.querySelectorAll(".agent-tab").forEach((tab) => {
      const active = tab.dataset.agent === state.agentId;
      tab.classList.toggle("is-active", active);
      tab.setAttribute("aria-selected", active ? "true" : "false");
    });

    document.querySelectorAll(".timeline-step").forEach((btn) => {
      btn.classList.toggle("is-active", btn.dataset.step === step);
    });

    const badge = document.getElementById("agent-state-badge");
    const badgeText = document.getElementById("agent-state-text");
    const note = document.getElementById("agent-note");
    const snippet = document.getElementById("agent-snippet");
    const method = document.getElementById("agent-method");

    const labelMap = {
      idle: "Idle",
      thinking: "Thinking…",
      coding: "Coding…",
      done: "Done!",
    };

    if (badge) badge.setAttribute("data-state", step);
    if (badgeText) badgeText.textContent = labelMap[step] || "Idle";
    if (note) note.textContent = agent.messages[step] + " — " + agent.note;
    if (snippet) snippet.textContent = agent.snippet;
    if (method) method.textContent = agent.method;
    if (window.__imewRedraw) window.__imewRedraw();
  }

  function startAgentCycle() {
    if (state.agentCycleTimer) {
      window.clearInterval(state.agentCycleTimer);
    }
    let idx = 0;
    state.agentStep = AGENT_STEPS[idx];
    updateAgentUI();

    state.agentCycleTimer = window.setInterval(() => {
      idx = (idx + 1) % AGENT_STEPS.length;
      state.agentStep = AGENT_STEPS[idx];
      updateAgentUI();
      if (idx === 3) {
        // Stop cleanly at Done! so visitors can replay or click any step
        window.clearInterval(state.agentCycleTimer);
        state.agentCycleTimer = null;
      }
    }, 1450);
  }

  function bindAgentDemo() {
    document.querySelectorAll(".agent-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        state.agentId = tab.dataset.agent;
        startAgentCycle();
      });
    });

    document.querySelectorAll(".timeline-step").forEach((btn) => {
      btn.addEventListener("click", () => {
        if (state.agentCycleTimer) {
          window.clearInterval(state.agentCycleTimer);
          state.agentCycleTimer = null;
        }
        state.agentStep = btn.dataset.step;
        updateAgentUI();
      });
    });

    const replayBtn = document.getElementById("agent-replay-btn");
    if (replayBtn) {
      replayBtn.addEventListener("click", () => {
        playMeowChime(1.08);
        startAgentCycle();
      });
    }

    updateAgentUI();
  }

  /* --------------------------------------------------------------------------
     9. Global Typing Reactions Mini-Keyboard
     -------------------------------------------------------------------------- */
  function registerKeyTap(keyLabel) {
    const normalized = keyLabel === " " ? " " : keyLabel.toLowerCase();
    state.tapCount += 1;
    const countEl = document.getElementById("tap-count");
    if (countEl) countEl.textContent = String(state.tapCount);

    // Alternate paws nicely (or map left/right keyboard halves)
    const leftKeys = new Set(["a", "s", "d", "f"]);
    if (leftKeys.has(normalized)) {
      state.typingPaw = "left";
    } else if (["j", "k", "l"].includes(normalized)) {
      state.typingPaw = "right";
    } else {
      state.typingPaw = state.tapCount % 2 === 0 ? "right" : "left";
    }
    state.typingUntil = performance.now() + 180;

    // Highlight matching keycap button
    document.querySelectorAll(".keycap").forEach((cap) => {
      if (cap.dataset.key === normalized) {
        cap.classList.add("is-pressed");
        window.setTimeout(() => cap.classList.remove("is-pressed"), 140);
      }
    });

    drawTypingCanvas(
      document.getElementById("typing-cat-canvas"),
      getActivePreset(),
      state.typingPaw
    );
    playTapTick();
  }

  function bindTypingDemo() {
    document.querySelectorAll(".keycap").forEach((cap) => {
      cap.addEventListener("click", () => {
        registerKeyTap(cap.dataset.key || "a");
      });
    });

    window.addEventListener("keydown", (e) => {
      // Avoid intercepting shortcuts or text input
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      const tag = (e.target && e.target.tagName) || "";
      if (tag === "INPUT" || tag === "TEXTAREA") return;

      const k = e.key.toLowerCase();
      if (["a", "s", "d", "f", "j", "k", "l", " "].includes(k)) {
        if (k === " ") {
          // Only trigger visual paw tap on Space without hijacking page scroll
          registerKeyTap(k);
          return;
        }
        registerKeyTap(k);
      }
    });

    drawTypingCanvas(document.getElementById("typing-cat-canvas"), getActivePreset(), null);
  }

  /* --------------------------------------------------------------------------
     10. Interactive Mini Pattern Editor (Paints live onto Hero Cat!)
     -------------------------------------------------------------------------- */
  const PAINT_COLORS = [
    { color: "#FF8E5E", label: "Peach" },
    { color: "#FF7FA3", label: "Blush" },
    { color: "#45352b", label: "Seal Brown" },
    { color: "#1A1A1A", label: "Charcoal" },
    { color: "#8470e6", label: "Lavender" },
    { color: "#42b88f", label: "Mint" },
    { color: null, label: "Eraser" },
  ];

  function bindPatternEditor() {
    const paletteEl = document.getElementById("editor-palette");
    const gridEl = document.getElementById("editor-grid");
    const resetBtn = document.getElementById("editor-reset-btn");
    if (!paletteEl || !gridEl) return;

    PAINT_COLORS.forEach((item) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className =
        "paint-swatch" +
        (item.color === null ? " is-eraser" : "") +
        (item.color === state.paintColor ? " is-selected" : "");
      btn.title = item.label;
      btn.setAttribute("aria-label", item.label);
      if (item.color) {
        btn.style.backgroundColor = item.color;
      } else {
        btn.textContent = "×";
      }
      btn.addEventListener("click", () => {
        state.paintColor = item.color;
        paletteEl.querySelectorAll(".paint-swatch").forEach((b) => b.classList.remove("is-selected"));
        btn.classList.add("is-selected");
      });
      paletteEl.appendChild(btn);
    });

    for (let r = 0; r < 6; r++) {
      for (let c = 0; c < 8; c++) {
        const cell = document.createElement("button");
        cell.type = "button";
        cell.className = "pixel-cell";
        cell.setAttribute("aria-label", `Pixel row ${r + 1}, column ${c + 1}`);
        cell.dataset.row = String(r);
        cell.dataset.col = String(c);
        cell.addEventListener("click", () => {
          state.customSpots[r][c] = state.paintColor;
          cell.style.backgroundColor = state.paintColor || "";
          cell.style.borderColor = state.paintColor ? "rgba(35,31,32,0.22)" : "";
          setHeroSpeech("Custom spot painted!");
          if (window.__imewRedraw) window.__imewRedraw();
        });
        gridEl.appendChild(cell);
      }
    }

    if (resetBtn) {
      resetBtn.addEventListener("click", () => {
        state.customSpots = Array.from({ length: 6 }, () => Array(8).fill(null));
        gridEl.querySelectorAll(".pixel-cell").forEach((cell) => {
          cell.style.backgroundColor = "";
          cell.style.borderColor = "";
        });
        setHeroSpeech("Spots wiped clean!");
        if (window.__imewRedraw) window.__imewRedraw();
      });
    }
  }

  /* --------------------------------------------------------------------------
     11. Install OS Tabs & Clipboard Copy + Toast
     -------------------------------------------------------------------------- */
  let toastTimer = null;

  function showToast(message) {
    const toast = document.getElementById("toast");
    if (!toast) return;
    toast.textContent = message;
    toast.hidden = false;
    if (toastTimer) window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      toast.hidden = true;
    }, 1800);
  }

  async function copyText(text) {
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(text);
        return true;
      }
    } catch (_) {}
    // Fallback for restricted contexts
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    let ok = false;
    try {
      ok = document.execCommand("copy");
    } catch (_) {}
    ta.remove();
    return ok;
  }

  function bindInstallTabs() {
    document.querySelectorAll(".os-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        const os = tab.dataset.os;
        document.querySelectorAll(".os-tab").forEach((t) => {
          const active = t.dataset.os === os;
          t.classList.toggle("is-active", active);
          t.setAttribute("aria-selected", active ? "true" : "false");
        });
        document.querySelectorAll(".os-panel").forEach((panel) => {
          const active = panel.dataset.osPanel === os;
          panel.classList.toggle("is-active", active);
          panel.hidden = !active;
        });
      });
    });

    const copyBtn = document.getElementById("copy-linux-btn");
    const cmdEl = document.getElementById("linux-commands");
    if (copyBtn && cmdEl) {
      copyBtn.addEventListener("click", async () => {
        await copyText(cmdEl.textContent.trim());
        copyBtn.classList.add("is-copied");
        const label = copyBtn.querySelector(".copy-label");
        if (label) label.textContent = "Copied!";
        showToast("Install commands copied!");
        window.setTimeout(() => {
          copyBtn.classList.remove("is-copied");
          if (label) label.textContent = "Copy";
        }, 1800);
      });
    }

    document.querySelectorAll(".mini-copy").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const text = btn.dataset.copy || "";
        if (!text) return;
        await copyText(text);
        showToast(`Copied: ${text}`);
      });
    });
  }

  /* --------------------------------------------------------------------------
     12. Navbar Controls: Theme Toggle, Sound Toggle & Mobile Drawer
     -------------------------------------------------------------------------- */
  function bindHeaderControls() {
    const themeToggle = document.getElementById("theme-toggle");
    if (themeToggle) {
      const updateThemeLabel = () => {
        const dark = isDarkTheme();
        themeToggle.setAttribute(
          "aria-label",
          dark ? "Switch to light mode" : "Switch to dark mode"
        );
        const meta = document.querySelector('meta[name="theme-color"]');
        if (meta) meta.setAttribute("content", dark ? "#17141A" : "#FFFBF5");
      };
      updateThemeLabel();

      themeToggle.addEventListener("click", () => {
        const next = isDarkTheme() ? "light" : "dark";
        document.documentElement.setAttribute("data-theme", next);
        try {
          localStorage.setItem("imew-theme", next);
        } catch (_) {}
        updateThemeLabel();
        refreshCoatCardPreviews();
        drawTypingCanvas(
          document.getElementById("typing-cat-canvas"),
          getActivePreset(),
          state.typingPaw
        );
        if (window.__imewRedraw) window.__imewRedraw();
      });
    }

    const soundToggle = document.getElementById("sound-toggle");
    if (soundToggle) {
      soundToggle.addEventListener("click", () => {
        state.soundEnabled = !state.soundEnabled;
        soundToggle.setAttribute("aria-pressed", state.soundEnabled ? "true" : "false");
        soundToggle.setAttribute("title", state.soundEnabled ? "Sound on" : "Sound muted");
        if (state.soundEnabled) playMeowChime(1.05);
      });
    }

    const menuBtn = document.getElementById("mobile-menu-btn");
    const drawer = document.getElementById("mobile-drawer");
    if (menuBtn && drawer) {
      menuBtn.addEventListener("click", () => {
        const open = drawer.hidden;
        drawer.hidden = !open;
        menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
      });
      drawer.querySelectorAll("a").forEach((link) => {
        link.addEventListener("click", () => {
          drawer.hidden = true;
          menuBtn.setAttribute("aria-expanded", "false");
        });
      });
    }
  }

  /* --------------------------------------------------------------------------
     13. Main Render Loop (Smooth eye tracking, blinking, poses & footer cat)
     -------------------------------------------------------------------------- */
  function startRenderLoop() {
    const heroCanvas = document.getElementById("hero-cat-canvas");
    const agentCanvas = document.getElementById("agent-cat-canvas");
    const footerCanvas = document.getElementById("footer-cat-canvas");
    const typingCanvas = document.getElementById("typing-cat-canvas");

    const tick = (now) => {
      // Natural blinking timer
      if (now >= state.nextBlinkAt) {
        state.isBlinking = true;
        if (now >= state.nextBlinkAt + 140) {
          state.isBlinking = false;
          state.nextBlinkAt = now + 2600 + Math.random() * 2800;
        }
      }

      // Expire temporary hero actions
      if (state.heroAction !== "idle" && now >= state.heroActionUntil) {
        state.heroAction = "idle";
      }

      // Release typing paw back to rest
      if (state.typingPaw && now >= state.typingUntil) {
        state.typingPaw = null;
        drawTypingCanvas(typingCanvas, getActivePreset(), null);
      }

      const preset = getActivePreset();

      // Render hero interactive cat
      drawGridToCanvas(
        heroCanvas,
        buildCatGrid(preset, {
          pose: state.heroAction,
          time: now,
          lookX: state.cursorNormX,
          lookY: state.cursorNormY,
          blink: state.isBlinking,
          applyCustomSpots: true,
        }),
        8
      );

      // Render AI Agent Hooks cat
      const agentPose =
        state.agentStep === "coding"
          ? "coding"
          : state.agentStep === "thinking"
            ? "thinking"
            : state.agentStep === "done"
              ? "done"
              : "idle";
      drawGridToCanvas(
        agentCanvas,
        buildCatGrid(preset, {
          pose: agentPose,
          time: now,
          blink: state.isBlinking && agentPose === "idle",
          typingPaw:
            agentPose === "coding"
              ? Math.floor(now / 150) % 2 === 0
                ? "left"
                : "right"
              : null,
        }),
        4
      );

      // Render sleeping footer cat
      drawGridToCanvas(
        footerCanvas,
        buildCatGrid(preset, {
          pose: "sleeping",
          time: now,
        }),
        3,
        0
      );

      if (!prefersReducedMotion) {
        window.requestAnimationFrame(tick);
      }
    };

    window.__imewRedraw = () => {
      if (prefersReducedMotion) {
        tick(performance.now());
      }
    };

    tick(performance.now());
  }

  /* --------------------------------------------------------------------------
     14. Bind Hero Cat Cursor Tracking & Clicks
     -------------------------------------------------------------------------- */
  function bindHeroCat() {
    window.addEventListener("pointermove", (e) => {
      const heroCanvas = document.getElementById("hero-cat-canvas");
      if (!heroCanvas) return;
      const rect = heroCanvas.getBoundingClientRect();
      const cx = rect.left + rect.width / 2;
      const cy = rect.top + rect.height / 2;
      const dx = (e.clientX - cx) / 260;
      const dy = (e.clientY - cy) / 260;
      state.cursorNormX = Math.max(-1, Math.min(1, dx));
      state.cursorNormY = Math.max(-1, Math.min(1, dy));
    });

    const trigger = document.getElementById("hero-cat-trigger");
    if (trigger) {
      trigger.addEventListener("click", () => triggerHeroAction("pet"));
      trigger.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          triggerHeroAction("pet");
        }
      });
    }

    document.querySelectorAll("[data-cat-action]").forEach((btn) => {
      btn.addEventListener("click", () => {
        triggerHeroAction(btn.dataset.catAction);
      });
    });
  }

  /* --------------------------------------------------------------------------
     15. Boot
     -------------------------------------------------------------------------- */
  document.addEventListener("DOMContentLoaded", () => {
    bindHeaderControls();
    renderCoatCards();
    bindHeroCat();
    bindAgentDemo();
    bindTypingDemo();
    bindPatternEditor();
    bindInstallTabs();
    startRenderLoop();
  });
})();
