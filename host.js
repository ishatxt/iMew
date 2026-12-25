"use strict";

(function () {
  const STORAGE_KEYS = {
    settings: "comnyang_settings_v1",
    pomodoro: "comnyang_pomodoro_state_v1",
  };

  const PET_SIZE_OPTIONS = [60, 80, 100, 120, 160, 200, 240];
  const SOUND_OPTIONS = [
    { label: "Off", value: 0 },
    { label: "Low", value: 0.1 },
    { label: "Normal", value: 0.6 },
    { label: "High", value: 0.9 },
  ];

  const petWindow = document.getElementById("pet-window");
  const petFrame = document.getElementById("pet-frame");
  const editorDrawer = document.getElementById("editor-drawer");
  const editorFrame = document.getElementById("editor-frame");
  const contextMenu = document.getElementById("context-menu");
  const stage = document.getElementById("desktop-stage");

  const btnToggleEditor = document.getElementById("btn-toggle-editor");
  const btnCloseEditor = document.getElementById("btn-close-editor");
  const btnStretch = document.getElementById("btn-stretch");
  const btnJump = document.getElementById("btn-jump");
  const btnReminders = document.getElementById("btn-reminders");
  const btnPomodoro = document.getElementById("btn-pomodoro");
  const btnMenu = document.getElementById("btn-menu");

  function readJson(key, fallback) {
    try {
      const raw = localStorage.getItem(key);
      if (!raw) return fallback;
      const parsed = JSON.parse(raw);
      return parsed && typeof parsed === "object" ? parsed : fallback;
    } catch {
      return fallback;
    }
  }

  function writeJson(key, value) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
    } catch {
      // Ignore quota errors
    }
  }

  function getSettings() {
    const saved = readJson(STORAGE_KEYS.settings, {});
    return {
      stretchIntervalMin: 30,
      reminders: [],
      language: "en",
      catName: "Comnyang",
      userName: "",
      showCatName: true,
      fixedMessage: "",
      showReminderButtonOutside: true,
      taskCompleteSoundVolume: 0.25,
      petSize: 160,
      petPosition: null,
      pomodoroFocusMin: 25,
      pomodoroRestSec: 300,
      ...saved,
    };
  }

  function updateSettings(patch) {
    const next = { ...getSettings(), ...patch };
    writeJson(STORAGE_KEYS.settings, next);
    return next;
  }

  function emitToFrames(channel, payload) {
    const msg = { source: "comnyang-ipc", channel, payload };
    for (const frame of [petFrame, editorFrame]) {
      if (frame && frame.contentWindow) {
        try {
          frame.contentWindow.postMessage(msg, "*");
        } catch {
          // Ignore cross-origin frame errors
        }
      }
    }
  }

  // Pet window positioning & drag handling
  let petPos = null;
  function applyPetSize(size) {
    const clamped = Math.max(60, Math.min(240, Number(size) || 160));
    const winW = Math.max(320, clamped + 260);
    const winH = Math.max(320, clamped + 280);
    petWindow.style.width = `${winW}px`;
    petWindow.style.height = `${winH}px`;
  }

  function initPetPosition() {
    const s = getSettings();
    applyPetSize(s.petSize);
    if (s.petPosition && Number.isFinite(s.petPosition.x) && Number.isFinite(s.petPosition.y)) {
      petPos = { x: s.petPosition.x, y: s.petPosition.y };
      petWindow.style.transform = "none";
      petWindow.style.left = `${petPos.x}px`;
      petWindow.style.top = `${petPos.y}px`;
    }
  }

  function ensurePetPos() {
    if (petPos) return petPos;
    const stageRect = stage.getBoundingClientRect();
    const petRect = petWindow.getBoundingClientRect();
    petPos = {
      x: petRect.left - stageRect.left,
      y: petRect.top - stageRect.top,
    };
    petWindow.style.transform = "none";
    petWindow.style.left = `${petPos.x}px`;
    petWindow.style.top = `${petPos.y}px`;
    return petPos;
  }

  function clampPetPos(x, y) {
    const stageRect = stage.getBoundingClientRect();
    const w = petWindow.offsetWidth;
    const h = petWindow.offsetHeight;
    return {
      x: Math.max(-w * 0.35, Math.min(stageRect.width - w * 0.65, x)),
      y: Math.max(-h * 0.25, Math.min(stageRect.height - h * 0.65, y)),
    };
  }

  function forwardCursor(clientX, clientY) {
    const petRect = petWindow.getBoundingClientRect();
    const cx = petRect.left + petRect.width * 0.5;
    const cy = petRect.top + petRect.height * 0.5;
    emitToFrames("cursor-pos", {
      dx: clientX - cx,
      dy: clientY - cy,
    });
  }

  // Forward global mouse, keyboard, and wheel events into the pet iframe
  let lastMove = 0;
  window.addEventListener("mousemove", (e) => {
    const now = performance.now();
    if (now - lastMove < 16) return;
    lastMove = now;
    forwardCursor(e.clientX, e.clientY);
  });

  window.addEventListener("keydown", (e) => {
    const tag = e.target && e.target.tagName ? e.target.tagName.toLowerCase() : "";
    if (tag === "input" || tag === "textarea" || tag === "select" || (e.target && e.target.isContentEditable)) {
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    emitToFrames("key-pressed", { key: e.key });
  });

  window.addEventListener("wheel", () => {
    emitToFrames("mouse-wheel", {});
  }, { passive: true });

  // Editor drawer toggle
  function setEditorOpen(open) {
    editorDrawer.hidden = !open;
    btnToggleEditor.classList.toggle("is-active", open);
    if (open) {
      closeContextMenu();
    }
  }

  btnToggleEditor.addEventListener("click", () => setEditorOpen(editorDrawer.hidden));
  btnCloseEditor.addEventListener("click", () => setEditorOpen(false));
  btnStretch.addEventListener("click", () => emitToFrames("do-stretch", {}));
  btnJump.addEventListener("click", () => emitToFrames("do-jump", {}));
  btnReminders.addEventListener("click", () => emitToFrames("reminder-panel-open", {}));
  btnPomodoro.addEventListener("click", () => {
    if (pomodoro.running) {
      pausePomodoro();
    } else {
      startPomodoro();
    }
  });

  // Pomodoro state engine
  const s0 = getSettings();
  const pomodoro = {
    visible: false,
    running: false,
    mode: "focus",
    remainingSec: (s0.pomodoroFocusMin || 25) * 60,
    focusMin: s0.pomodoroFocusMin || 25,
    restSec: s0.pomodoroRestSec || 300,
  };
  let pomodoroTimer = null;

  function syncPomodoro() {
    writeJson(STORAGE_KEYS.pomodoro, pomodoro);
    emitToFrames("pomodoro-state", { ...pomodoro });
    btnPomodoro.classList.toggle("is-active", pomodoro.running);
  }

  function startPomodoro() {
    pomodoro.visible = true;
    if (pomodoro.remainingSec <= 0) {
      pomodoro.remainingSec = pomodoro.mode === "focus" ? pomodoro.focusMin * 60 : pomodoro.restSec;
    }
    pomodoro.running = true;
    if (!pomodoroTimer) {
      pomodoroTimer = setInterval(tickPomodoro, 1000);
    }
    syncPomodoro();
  }

  function pausePomodoro() {
    pomodoro.running = false;
    if (pomodoroTimer) {
      clearInterval(pomodoroTimer);
      pomodoroTimer = null;
    }
    syncPomodoro();
  }

  function resetPomodoro() {
    pomodoro.running = false;
    pomodoro.visible = false;
    pomodoro.mode = "focus";
    pomodoro.remainingSec = pomodoro.focusMin * 60;
    if (pomodoroTimer) {
      clearInterval(pomodoroTimer);
      pomodoroTimer = null;
    }
    syncPomodoro();
  }

  function tickPomodoro() {
    if (!pomodoro.running) return;
    if (pomodoro.remainingSec > 0) {
      pomodoro.remainingSec -= 1;
    }
    if (pomodoro.remainingSec === 0) {
      const finished = pomodoro.mode;
      pomodoro.mode = finished === "focus" ? "rest" : "focus";
      pomodoro.remainingSec = pomodoro.mode === "focus" ? pomodoro.focusMin * 60 : pomodoro.restSec;
      if (finished === "focus") {
        emitToFrames("pomodoro-complete", {});
        emitToFrames("do-stretch", {});
      } else {
        emitToFrames("pomodoro-focus-start", {});
        emitToFrames("do-jump", {});
      }
    }
    syncPomodoro();
  }

  // Reminder checker (every 15 seconds)
  setInterval(() => {
    const settings = getSettings();
    const list = Array.isArray(settings.reminders) ? settings.reminders : [];
    if (list.length === 0) return;
    const now = new Date();
    const today = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
    const hhmm = `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
    const day = now.getDay();
    let changed = false;
    let triggered = null;

    for (const r of list) {
      if (!r || r.enabled === false || r.time !== hhmm || r.lastTriggeredDate === today) continue;
      if (r.repeat === "custom" && Array.isArray(r.days) && !r.days.includes(day)) continue;
      r.lastTriggeredDate = today;
      if (r.repeat === "none") r.enabled = false;
      changed = true;
      triggered = r;
      break;
    }

    if (changed) {
      updateSettings({ reminders: list });
    }
    if (triggered) {
      emitToFrames("reminder-triggered", triggered);
      emitToFrames("do-jump", {});
    }
  }, 15000);

  // Auto stretch timer
  let lastStretchAt = Date.now();
  setInterval(() => {
    const intervalMin = Number(getSettings().stretchIntervalMin) || 0;
    if (intervalMin <= 0) return;
    if (Date.now() - lastStretchAt >= intervalMin * 60 * 1000) {
      lastStretchAt = Date.now();
      emitToFrames("do-stretch", {});
    }
  }, 30000);

  // Context menu builder
  function closeContextMenu() {
    contextMenu.hidden = true;
  }

  function addItem(label, onClick) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "context-menu-item";
    btn.textContent = label;
    btn.addEventListener("click", () => {
      onClick();
      closeContextMenu();
    });
    contextMenu.appendChild(btn);
  }

  function addSep() {
    const sep = document.createElement("div");
    sep.className = "context-menu-sep";
    contextMenu.appendChild(sep);
  }

  function addSection(title) {
    const el = document.createElement("div");
    el.className = "context-menu-section";
    el.textContent = title;
    contextMenu.appendChild(el);
  }

  function openContextMenu(clientX, clientY) {
    const s = getSettings();
    contextMenu.innerHTML = "";

    addItem("Fixed message", () => emitToFrames("fixed-message-edit", s.fixedMessage || ""));
    addItem("Reminders", () => emitToFrames("reminder-panel-open", {}));
    addItem(pomodoro.running ? "Pause Pomodoro" : "Start Pomodoro", () => {
      if (pomodoro.running) pausePomodoro();
      else startPomodoro();
    });
    addItem("Reset Pomodoro", resetPomodoro);
    addItem("Break Stretch now", () => emitToFrames("do-stretch", {}));
    addItem("Jump now", () => emitToFrames("do-jump", {}));

    addSep();
    addItem("Tell my name", () => emitToFrames("user-name-edit", s.userName || ""));
    addItem("Set Comnyang name", () => emitToFrames("cat-name-edit", s.catName || "Comnyang"));
    addItem(s.showCatName !== false ? "Hide Comnyang name" : "Show Comnyang name", () => {
      const next = updateSettings({ showCatName: s.showCatName === false });
      emitToFrames("cat-name-changed", { name: next.catName, visible: next.showCatName !== false });
    });

    addSep();
    addItem("Open Pattern Editor", () => setEditorOpen(true));

    addSep();
    addSection("Sound");
    const soundRow = document.createElement("div");
    soundRow.className = "context-menu-row";
    for (const opt of SOUND_OPTIONS) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "context-menu-chip";
      if (Math.abs((s.taskCompleteSoundVolume ?? 0.25) - opt.value) < 0.02) {
        chip.classList.add("is-active");
      }
      chip.textContent = opt.label;
      chip.addEventListener("click", () => {
        updateSettings({ taskCompleteSoundVolume: opt.value });
        emitToFrames("task-complete-sound-volume", opt.value);
        closeContextMenu();
      });
      soundRow.appendChild(chip);
    }
    contextMenu.appendChild(soundRow);

    addSection("Size");
    const sizeRow = document.createElement("div");
    sizeRow.className = "context-menu-row";
    for (const sz of PET_SIZE_OPTIONS) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "context-menu-chip";
      if (Math.abs((s.petSize || 160) - sz) < 1) {
        chip.classList.add("is-active");
      }
      chip.textContent = `${sz}`;
      chip.addEventListener("click", () => {
        updateSettings({ petSize: sz });
        applyPetSize(sz);
        closeContextMenu();
      });
      sizeRow.appendChild(chip);
    }
    contextMenu.appendChild(sizeRow);

    addSection("Language");
    const langRow = document.createElement("div");
    langRow.className = "context-menu-row";
    for (const [code, label] of [["en", "EN"], ["ko", "KO"], ["ja", "JA"]]) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "context-menu-chip";
      if ((s.language || "en") === code) chip.classList.add("is-active");
      chip.textContent = label;
      chip.addEventListener("click", () => {
        updateSettings({ language: code });
        emitToFrames("language-changed", code);
        closeContextMenu();
      });
      langRow.appendChild(chip);
    }
    contextMenu.appendChild(langRow);

    contextMenu.hidden = false;
    const menuRect = contextMenu.getBoundingClientRect();
    const x = Math.max(8, Math.min(window.innerWidth - menuRect.width - 8, clientX));
    const y = Math.max(8, Math.min(window.innerHeight - menuRect.height - 8, clientY));
    contextMenu.style.left = `${x}px`;
    contextMenu.style.top = `${y}px`;
  }

  btnMenu.addEventListener("click", (e) => {
    e.stopPropagation();
    const r = btnMenu.getBoundingClientRect();
    openContextMenu(r.left, r.bottom + 6);
  });

  window.addEventListener("click", (e) => {
    if (!contextMenu.hidden && !contextMenu.contains(e.target) && e.target !== btnMenu) {
      closeContextMenu();
    }
  });

  // Handle messages forwarded from pet/editor iframes via web-bridge.js
  window.addEventListener("message", (event) => {
    const data = event && event.data;
    if (!data || data.source !== "comnyang-host") return;
    const { type, payload } = data;

    switch (type) {
      case "iframe-mousemove": {
        const sourceFrame = payload && payload.frameName === "comnyang-editor-frame" ? editorFrame : petFrame;
        if (!sourceFrame) break;
        const rect = sourceFrame.getBoundingClientRect();
        forwardCursor(rect.left + (payload.clientX || 0), rect.top + (payload.clientY || 0));
        break;
      }
      case "iframe-keydown":
        emitToFrames("key-pressed", payload || {});
        break;
      case "iframe-wheel":
        emitToFrames("mouse-wheel", payload || {});
        break;
      case "drag-window": {
        const cur = ensurePetPos();
        const next = clampPetPos(cur.x + (payload.dx || 0), cur.y + (payload.dy || 0));
        petPos = next;
        petWindow.style.left = `${next.x}px`;
        petWindow.style.top = `${next.y}px`;
        break;
      }
      case "drag-window-ended":
        if (petPos) updateSettings({ petPosition: petPos });
        break;
      case "show-context-menu": {
        const r = petWindow.getBoundingClientRect();
        openContextMenu(r.left + r.width * 0.5, r.top + r.height * 0.5);
        break;
      }
      case "open-pattern-editor":
        setEditorOpen(true);
        break;
      case "pomodoro-action": {
        const action = payload && payload.action;
        if (action === "start") startPomodoro();
        else if (action === "pause") pausePomodoro();
        else if (action === "reset") resetPomodoro();
        else if (action === "focus-set") {
          pomodoro.focusMin = Math.max(1, Math.min(180, Math.round(Number(payload.min) || 25)));
          if (!pomodoro.running && pomodoro.mode === "focus") {
            pomodoro.remainingSec = pomodoro.focusMin * 60;
          }
          syncPomodoro();
        }
        break;
      }
      default:
        break;
    }
  });

  // Boot
  initPetPosition();
  petFrame.addEventListener("load", () => {
    const s = getSettings();
    emitToFrames("language-changed", s.language || "en");
    emitToFrames("task-complete-sound-volume", s.taskCompleteSoundVolume ?? 0.25);
    emitToFrames("cat-name-changed", { name: s.catName || "Comnyang", visible: s.showCatName !== false });
    syncPomodoro();
  });
})();
