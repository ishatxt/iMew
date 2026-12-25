(() => {
  "use strict";

  const PRESETS = [
    {
      id: "black-cat",
      name: "Black cat",
      file: "black-cat.json",
      base: "#1A1A1A",
      spotA: "#1A1A1A",
      spotB: "#1A1A1A",
      eyeBg: "#FFFFFF",
      eye: "#1A1A1A",
      earInner: "#4A3A3A",
      mouth: "#8C837A",
    },
    {
      id: "white-cat",
      name: "White cat",
      file: "white-cat.json",
      base: "#FFFFFF",
      spotA: "#FFFFFF",
      spotB: "#FFFFFF",
      eyeBg: "#F3EFE9",
      eye: "#1A1A1A",
      earInner: "#F5C4CE",
      mouth: "#5C544B",
    },
    {
      id: "cheese-cat",
      name: "Cheese cat",
      file: "cheese-cat.json",
      base: "#B66E1B",
      spotA: "#D0853F",
      spotB: "#E69741",
      eyeBg: "#FFFFFF",
      eye: "#1A1A1A",
      earInner: "#EBC098",
      mouth: "#4A2C12",
    },
    {
      id: "siamese-cat",
      name: "Siamese cat",
      file: "siamese-cat.json",
      base: "#F2F2F2",
      spotA: "#8E7C71",
      spotB: "#45352B",
      eyeBg: "#DCEAF6",
      eye: "#000000",
      earInner: "#45352B",
      mouth: "#45352B",
    },
    {
      id: "mackerel-tabby",
      name: "Mackerel tabby",
      file: "mackerel-tabby.json",
      base: "#FFFFFF",
      spotA: "#9B805F",
      spotB: "#2B2926",
      eyeBg: "#FFFFFF",
      eye: "#1A1A1A",
      earInner: "#D9B99B",
      mouth: "#4A433B",
    },
    {
      id: "calico-cat",
      name: "Calico cat",
      file: "calico-cat.json",
      base: "#FFFFFF",
      spotA: "#E8953D",
      spotB: "#000000",
      eyeBg: "#DFECE1",
      eye: "#1A1A1A",
      earInner: "#BD7170",
      mouth: "#5C544B",
    },
    {
      id: "russian-blue",
      name: "Russian Blue",
      file: "rusian-blue.json",
      base: "#4D4D4D",
      spotA: "#5A5A5A",
      spotB: "#404040",
      eyeBg: "#A0983B",
      eye: "#2F009E",
      earInner: "#7D6A6A",
      mouth: "#CFCAC2",
    },
  ];

  const MOODS = {
    idle: {
      caption: "Idle · Click the cat to pet",
      bubble: "Purring quietly…",
    },
    thinking: {
      caption: "Thinking · Agent is planning",
      bubble: "Hmm… thinking through your prompt.",
    },
    working: {
      caption: "Working · Typing paws active",
      bubble: "Tap tap tap… editing files.",
    },
    complete: {
      caption: "Complete · Task finished",
      bubble: "All done! Ready for the next prompt.",
    },
    notification: {
      caption: "Alert · Waiting for approval",
      bubble: "Meow! A command needs your approval.",
    },
  };

  let activePreset = PRESETS[0];
  let activeMood = "idle";
  let petCount = 0;

  const catSvg = document.getElementById("cat-svg");
  const catBubble = document.getElementById("cat-bubble");
  const catStateCaption = document.getElementById("cat-state-caption");
  const catPresetLabel = document.getElementById("cat-preset-label");
  const presetGrid = document.getElementById("preset-grid");
  const catButton = document.getElementById("interactive-cat");
  const heartBurst = document.getElementById("heart-burst");
  const pupilLeft = document.getElementById("pupil-left");
  const pupilRight = document.getElementById("pupil-right");

  function applyPreset(preset) {
    activePreset = preset;
    if (!catSvg) return;

    catSvg.querySelectorAll(".cat-fill-base").forEach((el) => {
      el.setAttribute("fill", preset.base);
      el.setAttribute("stroke", preset.base === "#FFFFFF" || preset.base === "#F2F2F2" ? "#CFC6B8" : "none");
      el.setAttribute("stroke-width", preset.base === "#FFFFFF" || preset.base === "#F2F2F2" ? "1.5" : "0");
    });
    catSvg.querySelectorAll(".cat-fill-spot-a").forEach((el) => el.setAttribute("fill", preset.spotA));
    catSvg.querySelectorAll(".cat-fill-spot-b").forEach((el) => el.setAttribute("fill", preset.spotB));
    catSvg.querySelectorAll(".cat-fill-eye-bg").forEach((el) => el.setAttribute("fill", preset.eyeBg));
    catSvg.querySelectorAll(".cat-fill-eye").forEach((el) => el.setAttribute("fill", preset.eye));
    catSvg.querySelectorAll(".cat-fill-ear-inner").forEach((el) => el.setAttribute("fill", preset.earInner));
    catSvg.querySelectorAll(".cat-mouth").forEach((el) => el.setAttribute("stroke", preset.mouth));

    if (catPresetLabel) catPresetLabel.textContent = preset.name;

    if (presetGrid) {
      presetGrid.querySelectorAll(".preset-card").forEach((btn) => {
        const isSelected = btn.dataset.presetId === preset.id;
        btn.classList.toggle("is-active", isSelected);
        btn.setAttribute("aria-pressed", String(isSelected));
      });
    }
  }

  function renderPresetGrid() {
    if (!presetGrid) return;
    presetGrid.innerHTML = "";
    PRESETS.forEach((preset) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "preset-card";
      btn.dataset.presetId = preset.id;
      btn.setAttribute("aria-pressed", String(preset.id === activePreset.id));

      const swatches = document.createElement("div");
      swatches.className = "swatch-row";
      [preset.base, preset.spotA, preset.spotB, preset.eyeBg].forEach((hex) => {
        const sw = document.createElement("span");
        sw.className = "swatch";
        sw.style.backgroundColor = hex;
        swatches.appendChild(sw);
      });

      const name = document.createElement("span");
      name.className = "preset-name";
      name.textContent = preset.name;

      const file = document.createElement("span");
      file.className = "preset-file";
      file.textContent = preset.file;

      btn.appendChild(swatches);
      btn.appendChild(name);
      btn.appendChild(file);
      btn.addEventListener("click", () => applyPreset(preset));
      presetGrid.appendChild(btn);
    });
  }

  function applyMood(moodKey) {
    const mood = MOODS[moodKey];
    if (!mood) return;
    activeMood = moodKey;
    if (catStateCaption) catStateCaption.textContent = mood.caption;
    if (catBubble) catBubble.textContent = mood.bubble;
    document.querySelectorAll(".mood-btn").forEach((btn) => {
      btn.classList.toggle("is-active", btn.dataset.mood === moodKey);
    });
    if (typeof window.iMewSetMoodMotion === "function") {
      window.iMewSetMoodMotion(moodKey);
    }
  }

  function bindMoodButtons() {
    document.querySelectorAll(".mood-btn").forEach((btn) => {
      btn.addEventListener("click", () => applyMood(btn.dataset.mood));
    });
  }

  function bindPetting() {
    if (!catButton) return;
    const replies = [
      "Prrrrr… that feels nice.",
      "Meow! Happy paws.",
      "Purring louder now…",
      "Ready to pair-program!",
    ];
    catButton.addEventListener("click", () => {
      petCount += 1;
      const msg = replies[(petCount - 1) % replies.length];
      if (catBubble) catBubble.textContent = msg;
      if (catStateCaption) catStateCaption.textContent = `Petted · ${petCount}x today`;
      if (window.gsap && heartBurst) {
        window.gsap.fromTo(
          heartBurst,
          { opacity: 0, y: 12, scale: 0.85 },
          { opacity: 1, y: -14, scale: 1.08, duration: 0.5, ease: "power2.out", onComplete: () => {
            window.gsap.to(heartBurst, { opacity: 0, duration: 0.35 });
          }}
        );
        window.gsap.fromTo(
          catSvg,
          { scale: 1 },
          { scale: 1.045, duration: 0.14, yoyo: true, repeat: 1, ease: "power2.out" }
        );
      }
      window.setTimeout(() => {
        if (catBubble && activeMood) {
          catBubble.textContent = MOODS[activeMood].bubble;
        }
      }, 2200);
    });
  }

  function bindEyeTracking() {
    if (!pupilLeft || !pupilRight || !catSvg) return;
    const prefersReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (prefersReduced) return;

    window.addEventListener("pointermove", (event) => {
      const rect = catSvg.getBoundingClientRect();
      const cx = rect.left + rect.width / 2;
      const cy = rect.top + rect.height / 2;
      const dx = Math.max(-3.2, Math.min(3.2, (event.clientX - cx) / 90));
      const dy = Math.max(-2.6, Math.min(2.6, (event.clientY - cy) / 90));
      pupilLeft.setAttribute("transform", `translate(${dx.toFixed(2)}, ${dy.toFixed(2)})`);
      pupilRight.setAttribute("transform", `translate(${dx.toFixed(2)}, ${dy.toFixed(2)})`);
    }, { passive: true });
  }

  function bindOsTabs() {
    const tabs = document.querySelectorAll(".os-tab");
    const panels = document.querySelectorAll(".os-panel");
    tabs.forEach((tab) => {
      tab.addEventListener("click", () => {
        const os = tab.dataset.os;
        tabs.forEach((t) => {
          const active = t.dataset.os === os;
          t.classList.toggle("is-active", active);
          t.setAttribute("aria-selected", String(active));
        });
        panels.forEach((panel) => {
          const active = panel.dataset.panel === os;
          panel.classList.toggle("is-active", active);
          panel.hidden = !active;
        });
      });
    });
  }

  function bindCopyButtons() {
    document.querySelectorAll(".copy-btn").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const text = btn.dataset.copy || "";
        try {
          await navigator.clipboard.writeText(text);
          const prev = btn.textContent;
          btn.textContent = "Copied";
          window.setTimeout(() => {
            btn.textContent = prev || "Copy";
          }, 1600);
        } catch {
          btn.textContent = "Copy manually";
          window.setTimeout(() => {
            btn.textContent = "Copy";
          }, 1800);
        }
      });
    });
  }

  renderPresetGrid();
  applyPreset(activePreset);
  bindMoodButtons();
  bindPetting();
  bindEyeTracking();
  bindOsTabs();
  bindCopyButtons();
})();
