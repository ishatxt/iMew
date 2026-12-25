"use strict";

(function () {
  if (window.electronAPI) return;

  const STORAGE_KEYS = {
    pattern: "comnyang_pattern_v1",
    customPresets: "comnyang_custom_presets_v1",
    settings: "comnyang_settings_v1",
  };

  const DEFAULT_BASE_COLOR = "#1A1A1A";
  const DEFAULT_EYE_COLOR = "#1A1A1A";
  const DEFAULT_EYE_BG_COLOR = "#FFFFFF";
  const SUPPORTED_LANGUAGES = ["en", "ko", "ja"];

  const DEFAULT_SETTINGS = {
    stretchIntervalMin: 30,
    reminders: [],
    language: normalizeLanguage(navigator.language || "en"),
    catName: "Comnyang",
    userName: "",
    showCatName: true,
    fixedMessage: "",
    showReminderButtonOutside: true,
    catNamePromptShown: false,
    taskCompleteSoundVolume: 0.25,
    petSize: 160,
    petPosition: null,
    pomodoroFocusMin: 25,
    pomodoroRestSec: 5 * 60,
  };

  const DEFAULT_PATTERN = {
    selectedPresetId: "black-cat",
    baseColor: DEFAULT_BASE_COLOR,
    eyeColor: DEFAULT_EYE_COLOR,
    eyeBgColor: DEFAULT_EYE_BG_COLOR,
    oddEye: false,
    eyeColorLeft: DEFAULT_EYE_COLOR,
    eyeColorRight: DEFAULT_EYE_COLOR,
    head: [],
    body: [],
    tail: [],
    legFl: [],
    legFr: [],
    legRl: [],
    legRr: [],
    earL: [],
    earR: [],
  };

  const BUILTIN_PRESET_META = [
    { id: "black-cat", label: { en: "Black cat", ko: "검은냥이", ja: "黒ねこ" }, file: "black-cat.json", image: "../workspace/assets/img/presets/black.png" },
    { id: "white-cat", label: { en: "White cat", ko: "하얀냥이", ja: "白ねこ" }, file: "white-cat.json", image: "../workspace/assets/img/presets/white.png" },
    { id: "cheese-cat", label: { en: "Cheese cat", ko: "치즈냥이", ja: "茶トラ" }, file: "cheese-cat.json", image: "../workspace/assets/img/presets/orange.png" },
    { id: "siamese-cat", label: { en: "Siamese cat", ko: "샴고양이", ja: "シャムねこ" }, file: "siamese-cat.json", image: "../workspace/assets/img/presets/siamese.png" },
    { id: "mackerel-tabby", label: { en: "Mackerel tabby", ko: "고등어냥이", ja: "サバトラ" }, file: "mackerel-tabby.json", image: "../workspace/assets/img/presets/mackerel.png" },
    { id: "calico-cat", label: { en: "Calico cat", ko: "삼색냥이", ja: "三毛ねこ" }, file: "calico-cat.json", image: "../workspace/assets/img/presets/calico.png" },
    { id: "russian-blue", label: { en: "Russian Blue", ko: "러시안블루", ja: "ロシアンブルー" }, file: "rusian-blue.json", image: "../workspace/assets/img/presets/rusian-blue.png" },
  ];

  function normalizeLanguage(language) {
    const lang = String(language || "").toLowerCase().split("-")[0];
    return SUPPORTED_LANGUAGES.includes(lang) ? lang : "en";
  }

  function readStorage(key, fallback) {
    try {
      const raw = localStorage.getItem(key);
      if (!raw) return fallback;
      const parsed = JSON.parse(raw);
      return parsed && typeof parsed === "object" ? parsed : fallback;
    } catch {
      return fallback;
    }
  }

  function writeStorage(key, value) {
    try {
      localStorage.setItem(key, JSON.stringify(value));
    } catch {
      // Ignore quota errors
    }
  }

  function sanitizePattern(data) {
    const p = data && typeof data === "object" ? data : {};
    return {
      selectedPresetId: typeof p.selectedPresetId === "string" ? p.selectedPresetId : null,
      baseColor: typeof p.baseColor === "string" ? p.baseColor : DEFAULT_BASE_COLOR,
      eyeColor: typeof p.eyeColor === "string" ? p.eyeColor : DEFAULT_EYE_COLOR,
      eyeBgColor: typeof p.eyeBgColor === "string" ? p.eyeBgColor : DEFAULT_EYE_BG_COLOR,
      oddEye: !!p.oddEye,
      eyeColorLeft: typeof p.eyeColorLeft === "string" ? p.eyeColorLeft : (p.eyeColor || DEFAULT_EYE_COLOR),
      eyeColorRight: typeof p.eyeColorRight === "string" ? p.eyeColorRight : (p.eyeColor || DEFAULT_EYE_COLOR),
      head: Array.isArray(p.head) ? p.head : [],
      body: Array.isArray(p.body) ? p.body : [],
      tail: Array.isArray(p.tail) ? p.tail : [],
      legFl: Array.isArray(p.legFl) ? p.legFl : [],
      legFr: Array.isArray(p.legFr) ? p.legFr : [],
      legRl: Array.isArray(p.legRl) ? p.legRl : [],
      legRr: Array.isArray(p.legRr) ? p.legRr : [],
      earL: Array.isArray(p.earL) ? p.earL : [],
      earR: Array.isArray(p.earR) ? p.earR : [],
    };
  }

  function getSettings() {
    const saved = readStorage(STORAGE_KEYS.settings, {});
    return { ...DEFAULT_SETTINGS, ...saved };
  }

  function updateSettings(patch) {
    const next = { ...getSettings(), ...patch };
    writeStorage(STORAGE_KEYS.settings, next);
    return next;
  }

  function getPattern() {
    const saved = readStorage(STORAGE_KEYS.pattern, null);
    return saved ? sanitizePattern(saved) : { ...DEFAULT_PATTERN };
  }

  function savePattern(pattern) {
    const sanitized = sanitizePattern(pattern);
    writeStorage(STORAGE_KEYS.pattern, sanitized);
    return sanitized;
  }

  function getCustomPresets() {
    const data = readStorage(STORAGE_KEYS.customPresets, { presets: [] });
    if (!Array.isArray(data.presets)) return [];
    return data.presets
      .filter((preset) => preset && typeof preset === "object" && typeof preset.id === "string")
      .map((preset) => ({
        id: preset.id,
        name: typeof preset.name === "string" && preset.name.trim() ? preset.name.trim().slice(0, 60) : "My preset",
        createdAt: typeof preset.createdAt === "string" ? preset.createdAt : new Date().toISOString(),
        updatedAt: typeof preset.updatedAt === "string" ? preset.updatedAt : new Date().toISOString(),
        pattern: sanitizePattern(preset.pattern),
      }));
  }

  function saveCustomPresets(presets) {
    writeStorage(STORAGE_KEYS.customPresets, { version: 1, presets });
  }

  function customPresetPayload(preset) {
    return {
      id: preset.id,
      label: { en: preset.name, ko: preset.name, ja: preset.name },
      source: "custom",
      createdAt: preset.createdAt,
      updatedAt: preset.updatedAt,
      pattern: sanitizePattern(preset.pattern),
    };
  }

  let builtinCache = null;
  async function loadBuiltinPresets() {
    if (builtinCache) return builtinCache;
    try {
      const res = await fetch("/api/presets");
      if (res.ok) {
        const list = await res.json();
        if (Array.isArray(list) && list.length > 0) {
          builtinCache = list.map((p) => ({
            ...p,
            image: p.image && p.image.startsWith("/") ? `..${p.image}` : p.image,
          }));
          return builtinCache;
        }
      }
    } catch {
      // Fallback to direct JSON fetch
    }
    const loaded = [];
    for (const meta of BUILTIN_PRESET_META) {
      try {
        const res = await fetch(`../presets/patterns/${meta.file}`);
        if (!res.ok) continue;
        const pattern = await res.json();
        loaded.push({
          id: meta.id,
          label: meta.label,
          source: "builtin",
          image: meta.image,
          pattern: sanitizePattern(pattern),
        });
      } catch {
        // Ignore individual preset errors
      }
    }
    builtinCache = loaded;
    return builtinCache;
  }

  // Inline modal confirm (no window.confirm/window.alert)
  function showInlineConfirm(message) {
    return new Promise((resolve) => {
      const overlay = document.createElement("div");
      overlay.style.cssText = [
        "position:fixed",
        "inset:0",
        "z-index:99999",
        "display:flex",
        "align-items:center",
        "justify-content:center",
        "background:rgba(0,0,0,0.55)",
        "padding:16px",
        "font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif",
      ].join(";");

      const dialog = document.createElement("div");
      dialog.style.cssText = [
        "background:#242424",
        "color:#f0f0f0",
        "border:1px solid #4a4a4a",
        "border-radius:8px",
        "padding:16px",
        "max-width:300px",
        "width:100%",
        "box-shadow:0 12px 28px rgba(0,0,0,0.45)",
      ].join(";");

      const text = document.createElement("p");
      text.textContent = String(message || "Are you sure?");
      text.style.cssText = "margin:0 0 14px;font-size:13px;line-height:1.45;";

      const actions = document.createElement("div");
      actions.style.cssText = "display:flex;justify-content:flex-end;gap:8px;";

      const cancelBtn = document.createElement("button");
      cancelBtn.type = "button";
      cancelBtn.textContent = "Cancel";
      cancelBtn.style.cssText =
        "padding:6px 12px;border:1px solid #555;border-radius:5px;background:#303030;color:#ddd;cursor:pointer;font-size:12px;font-weight:600;";

      const okBtn = document.createElement("button");
      okBtn.type = "button";
      okBtn.textContent = "OK";
      okBtn.style.cssText =
        "padding:6px 12px;border:1px solid #fff;border-radius:5px;background:#f0f0f0;color:#111;cursor:pointer;font-size:12px;font-weight:700;";

      const cleanup = (result) => {
        overlay.remove();
        resolve(result);
      };

      cancelBtn.addEventListener("click", () => cleanup(false));
      okBtn.addEventListener("click", () => cleanup(true));
      overlay.addEventListener("click", (e) => {
        if (e.target === overlay) cleanup(false);
      });

      actions.append(cancelBtn, okBtn);
      dialog.append(text, actions);
      overlay.appendChild(dialog);
      document.body.appendChild(overlay);
      okBtn.focus();
    });
  }

  function showInlineNotice(message) {
    return showInlineConfirm(message).then(() => true);
  }

  // Event bus across frames
  const listeners = new Map();
  function emitLocal(channel, payload) {
    const list = listeners.get(channel);
    if (!list) return;
    for (const cb of list) {
      try {
        cb(payload);
      } catch (err) {
        console.error(`[Comnyang web-bridge] listener error on ${channel}:`, err);
      }
    }
  }

  function on(channel, cb) {
    if (!listeners.has(channel)) listeners.set(channel, []);
    listeners.get(channel).push(cb);
  }

  let bc = null;
  try {
    bc = new BroadcastChannel("comnyang-ipc");
    bc.addEventListener("message", (event) => {
      const msg = event && event.data;
      if (!msg || typeof msg.channel !== "string") return;
      emitLocal(msg.channel, msg.payload);
    });
  } catch {
    bc = null;
  }

  function broadcast(channel, payload) {
    emitLocal(channel, payload);
    if (bc) {
      try {
        bc.postMessage({ channel, payload });
      } catch {
        // Ignore broadcast errors
      }
    }
    if (window.parent && window.parent !== window) {
      try {
        window.parent.postMessage({ source: "comnyang-ipc", channel, payload }, "*");
      } catch {
        // Ignore cross-origin errors
      }
    }
  }

  function notifyHost(type, payload) {
    if (window.parent && window.parent !== window) {
      try {
        window.parent.postMessage({ source: "comnyang-host", type, payload }, "*");
      } catch {
        // Ignore errors
      }
    }
  }

  window.addEventListener("message", (event) => {
    const data = event && event.data;
    if (!data || data.source !== "comnyang-ipc" || typeof data.channel !== "string") return;
    emitLocal(data.channel, data.payload);
  });

  // Reminder helpers
  function normalizeReminderRepeat(repeat) {
    return ["none", "daily", "weekdays", "weekends", "custom"].includes(repeat) ? repeat : "none";
  }

  function normalizeReminderDays(days) {
    if (!Array.isArray(days)) return [];
    return [...new Set(days.map((d) => Number(d)).filter((d) => Number.isInteger(d) && d >= 0 && d <= 6))].sort((a, b) => a - b);
  }

  function sanitizeReminder(reminder) {
    if (!reminder || typeof reminder !== "object") return null;
    const m = typeof reminder.time === "string" ? /^(\d{2}):(\d{2})$/.exec(reminder.time) : null;
    const hour = m ? Number(m[1]) : -1;
    const minute = m ? Number(m[2]) : -1;
    const time =
      hour >= 0 && hour <= 23 && minute >= 0 && minute <= 59
        ? `${String(hour).padStart(2, "0")}:${String(minute).padStart(2, "0")}`
        : "";
    const message = typeof reminder.message === "string" ? reminder.message.trim().slice(0, 80) : "";
    if (!time || !message) return null;
    let repeat = normalizeReminderRepeat(reminder.repeat);
    const days = normalizeReminderDays(reminder.days);
    if (repeat === "custom" && days.length === 0) repeat = "none";
    return {
      id:
        typeof reminder.id === "string" && reminder.id
          ? reminder.id
          : `reminder-${Date.now()}-${Math.random().toString(16).slice(2)}`,
      time,
      message,
      repeat,
      days,
      enabled: reminder.enabled !== false,
      lastTriggeredDate: typeof reminder.lastTriggeredDate === "string" ? reminder.lastTriggeredDate : "",
      createdAt: typeof reminder.createdAt === "string" ? reminder.createdAt : new Date().toISOString(),
    };
  }

  function reminderList() {
    const s = getSettings();
    const list = Array.isArray(s.reminders) ? s.reminders.map(sanitizeReminder).filter(Boolean) : [];
    return list.sort((a, b) => a.time.localeCompare(b.time) || a.createdAt.localeCompare(b.createdAt));
  }

  // Pomodoro state proxy (timers run in host window when embedded)
  function getPomodoroStateSnapshot() {
    const s = getSettings();
    return (
      readStorage("comnyang_pomodoro_state_v1", null) || {
        visible: false,
        running: false,
        mode: "focus",
        remainingSec: (s.pomodoroFocusMin || 25) * 60,
        focusMin: s.pomodoroFocusMin || 25,
        restSec: s.pomodoroRestSec || 300,
      }
    );
  }

  // Safe filename helper for JSON export
  function exportFilename(name) {
    const presetName = typeof name === "string" && name.trim() ? name.trim() : "custom";
    const safe = presetName.replace(/[^a-z0-9가-힣_-]+/gi, "-").replace(/^-+|-+$/g, "").slice(0, 60) || "custom";
    return `comnyang-pattern-${safe}.json`;
  }

  function uniquePresetName(name, presets) {
    const base = (typeof name === "string" && name.trim() ? name.trim() : "My preset").slice(0, 60);
    const used = new Set(presets.map((p) => p.name));
    if (!used.has(base)) return base;
    for (let i = 1; i < 1000; i++) {
      const candidate = `${base} (${i})`.slice(0, 60);
      if (!used.has(candidate)) return candidate;
    }
    return `${base}-${Date.now()}`.slice(0, 60);
  }

  // Forward local input events from inside iframe to host/pet so cursor tracking,
  // typing, and scroll reactions keep working even when hovering or typing inside editor!
  if (window.parent && window.parent !== window) {
    let lastForward = 0;
    window.addEventListener("mousemove", (e) => {
      const now = performance.now();
      if (now - lastForward < 16) return;
      lastForward = now;
      notifyHost("iframe-mousemove", {
        clientX: e.clientX,
        clientY: e.clientY,
        frameName: window.name || "",
      });
    });

    window.addEventListener("keydown", (e) => {
      const tag = e.target && e.target.tagName ? e.target.tagName.toLowerCase() : "";
      if (tag === "input" || tag === "textarea" || tag === "select" || (e.target && e.target.isContentEditable)) {
        return;
      }
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      notifyHost("iframe-keydown", { key: e.key });
    });

    window.addEventListener("wheel", (e) => {
      const tag = e.target && e.target.tagName ? e.target.tagName.toLowerCase() : "";
      if (window.name === "comnyang-editor-frame" || tag === "input" || tag === "textarea") return;
      notifyHost("iframe-wheel", { deltaY: e.deltaY });
    }, { passive: true });
  }

  // Expose exact Electron API shape
  window.electronAPI = {
    onCursorPos: (cb) => on("cursor-pos", cb),
    onKeyPressed: (cb) => on("key-pressed", cb),
    onMouseWheel: (cb) => on("mouse-wheel", cb),
    onDoStretch: (cb) => on("do-stretch", cb),
    onDoJump: (cb) => on("do-jump", cb),
    onShareRecord: (cb) => on("share-record", cb),
    onShareCaptureCancel: (cb) => on("share-capture-cancel", cb),
    onCatNameEdit: (cb) => on("cat-name-edit", cb),
    onCatNameChanged: (cb) => on("cat-name-changed", cb),
    onAiTaskComplete: (cb) => on("ai-task-complete", cb),
    onAiTaskState: (cb) => on("ai-task-state", cb),
    onAiTaskNotification: (cb) => on("ai-task-notification", cb),

    // Reminders
    remindersGet: async () => reminderList(),
    reminderAdd: async (payload) => {
      const reminder = sanitizeReminder({
        ...payload,
        id: `reminder-${Date.now()}-${Math.random().toString(16).slice(2)}`,
        enabled: true,
        createdAt: new Date().toISOString(),
      });
      if (!reminder) return { ok: false, reason: "invalid" };
      const list = reminderList();
      list.push(reminder);
      updateSettings({ reminders: list });
      broadcast("reminders-changed", reminderList());
      return { ok: true, reminder, reminders: reminderList() };
    },
    reminderUpdate: async (payload) => {
      const list = reminderList();
      const idx = list.findIndex((r) => r.id === (payload && payload.id));
      if (idx < 0) return { ok: false, reason: "not-found" };
      const current = list[idx];
      const updated = sanitizeReminder({
        ...payload,
        id: current.id,
        enabled: true,
        createdAt: current.createdAt,
      });
      if (!updated) return { ok: false, reason: "invalid" };
      updated.lastTriggeredDate = "";
      list[idx] = updated;
      updateSettings({ reminders: list });
      broadcast("reminders-changed", reminderList());
      return { ok: true, reminder: updated, reminders: reminderList() };
    },
    reminderDelete: async (id) => {
      const next = reminderList().filter((r) => r.id !== id);
      updateSettings({ reminders: next });
      broadcast("reminders-changed", reminderList());
      return { ok: true, reminders: reminderList() };
    },
    reminderEnabledSet: async (payload) => {
      const list = reminderList();
      const item = list.find((r) => r.id === (payload && payload.id));
      if (!item) return { ok: false, reason: "not-found" };
      item.enabled = !!payload.enabled;
      updateSettings({ reminders: list });
      broadcast("reminders-changed", reminderList());
      return { ok: true, reminder: item, reminders: reminderList() };
    },
    onRemindersChanged: (cb) => on("reminders-changed", cb),
    onReminderTriggered: (cb) => on("reminder-triggered", cb),
    onReminderPanelOpen: (cb) => on("reminder-panel-open", cb),
    onReminderSettingsChanged: (cb) => on("reminder-settings-changed", cb),

    // Pomodoro
    pomodoroGet: async () => getPomodoroStateSnapshot(),
    pomodoroStart: async () => {
      notifyHost("pomodoro-action", { action: "start" });
      return getPomodoroStateSnapshot();
    },
    pomodoroPause: async () => {
      notifyHost("pomodoro-action", { action: "pause" });
      return getPomodoroStateSnapshot();
    },
    pomodoroReset: async () => {
      notifyHost("pomodoro-action", { action: "reset" });
      return getPomodoroStateSnapshot();
    },
    pomodoroFocusSet: async (min) => {
      const focusMin = Math.max(1, Math.min(180, Math.round(Number(min) || 25)));
      updateSettings({ pomodoroFocusMin: focusMin });
      notifyHost("pomodoro-action", { action: "focus-set", min: focusMin });
      return { ...getPomodoroStateSnapshot(), focusMin };
    },
    onPomodoroFocusEdit: (cb) => on("pomodoro-focus-edit", cb),
    onPomodoroState: (cb) => on("pomodoro-state", cb),
    onPomodoroComplete: (cb) => on("pomodoro-complete", cb),
    onPomodoroFocusStart: (cb) => on("pomodoro-focus-start", cb),

    // Updates (no-op in web)
    onUpdateState: (cb) => on("update-state", cb),
    updateCheck: async () => ({ ok: true, state: "none" }),
    updateDownload: async () => ({ ok: false }),
    updateInstall: async () => ({ ok: false }),

    // Window / Drag / Context menu
    dragWindow: (dx, dy) => notifyHost("drag-window", { dx, dy }),
    dragWindowEnded: () => notifyHost("drag-window-ended", {}),
    setMouseEventsEnabled: () => {},
    showContextMenu: () => notifyHost("show-context-menu", {}),
    setStretchMode: (enabled) => notifyHost("set-stretch-mode", { enabled: !!enabled }),
    setHuntingMode: () => {},

    // Screen share recording (unsupported in headless/iframe web)
    shareCaptureOptions: async () => {
      throw new Error("Screen recording is only available in the desktop app.");
    },
    shareCaptureStarted: async () => {},
    shareCaptureOverlayHide: async () => {},
    shareVideoSave: async () => ({ ok: false, canceled: true }),
    shareErrorDialog: async (message) => showInlineNotice(message),

    // User / Cat names & fixed message
    userNameGet: async () => ({ name: getSettings().userName || "" }),
    userNameSet: async (name) => {
      const next = String(name || "").trim().slice(0, 24);
      updateSettings({ userName: next });
      const payload = { name: next };
      broadcast("user-name-changed", payload);
      return payload;
    },
    onUserNameEdit: (cb) => on("user-name-edit", cb),
    onUserNameChanged: (cb) => on("user-name-changed", cb),

    catNameGet: async () => {
      const s = getSettings();
      return { name: s.catName || "Comnyang", visible: s.showCatName !== false };
    },
    catNameSet: async (name) => {
      const next = String(name || "").trim().slice(0, 24) || "Comnyang";
      const s = updateSettings({ catName: next });
      const payload = { name: s.catName, visible: s.showCatName !== false };
      broadcast("cat-name-changed", payload);
      return payload;
    },
    catNameVisibleSet: async (visible) => {
      const s = updateSettings({ showCatName: !!visible });
      const payload = { name: s.catName, visible: s.showCatName !== false };
      broadcast("cat-name-changed", payload);
      return payload;
    },
    catNamePromptShown: async () => {
      updateSettings({ catNamePromptShown: true });
    },

    fixedMessageGet: async () => ({ message: getSettings().fixedMessage || "" }),
    fixedMessageSet: async (message) => {
      const next = String(message || "").trim().slice(0, 80);
      updateSettings({ fixedMessage: next });
      const payload = { message: next };
      broadcast("fixed-message-changed", payload);
      return payload;
    },
    onFixedMessageEdit: (cb) => on("fixed-message-edit", cb),
    onFixedMessageChanged: (cb) => on("fixed-message-changed", cb),

    taskCompleteSoundVolumeGet: async () => {
      const s = getSettings();
      return typeof s.taskCompleteSoundVolume === "number" ? s.taskCompleteSoundVolume : 0.25;
    },
    taskCompleteSoundVolumeSet: async (volume) => {
      const next = Math.max(0, Math.min(1, Number(volume) || 0));
      updateSettings({ taskCompleteSoundVolume: next });
      broadcast("task-complete-sound-volume", next);
      return next;
    },
    onTaskCompleteSoundVolume: (cb) => on("task-complete-sound-volume", cb),

    // Patterns & Presets
    patternGet: async () => getPattern(),
    patternSet: (pattern) => {
      const saved = savePattern(pattern);
      broadcast("pattern-changed", saved);
    },
    patternPresetsGet: async () => {
      const builtins = await loadBuiltinPresets();
      const customs = getCustomPresets().map(customPresetPayload);
      return [...builtins, ...customs];
    },
    patternCustomPresetSave: async (payload) => {
      const presets = getCustomPresets();
      const now = new Date().toISOString();
      const name = (payload && typeof payload.name === "string" && payload.name.trim()
        ? payload.name.trim().slice(0, 60)
        : "My preset");
      const pattern = sanitizePattern(payload && payload.pattern);
      let saved;
      if (payload && typeof payload.id === "string" && payload.id) {
        const idx = presets.findIndex((p) => p.id === payload.id);
        if (idx >= 0) {
          presets[idx] = { ...presets[idx], name, pattern, updatedAt: now };
          saved = presets[idx];
        }
      }
      if (!saved) {
        saved = {
          id: `custom-${Date.now()}-${Math.random().toString(16).slice(2, 8)}`,
          name: uniquePresetName(name, presets),
          createdAt: now,
          updatedAt: now,
          pattern,
        };
        presets.push(saved);
      }
      saveCustomPresets(presets);
      savePattern({ ...pattern, selectedPresetId: saved.id });
      broadcast("pattern-changed", { ...pattern, selectedPresetId: saved.id });
      return customPresetPayload(saved);
    },
    patternCustomPresetDelete: async (id) => {
      const presets = getCustomPresets().filter((p) => p.id !== id);
      saveCustomPresets(presets);
      return { ok: true };
    },
    patternCustomPresetRename: async (payload) => {
      const id = payload && payload.id;
      const nextName = payload && typeof payload.name === "string" ? payload.name.trim().slice(0, 60) : "";
      if (!id || !nextName) return { ok: false };
      const presets = getCustomPresets();
      const idx = presets.findIndex((p) => p.id === id);
      if (idx < 0) return { ok: false };
      presets[idx] = { ...presets[idx], name: nextName, updatedAt: new Date().toISOString() };
      saveCustomPresets(presets);
      return { ok: true, preset: customPresetPayload(presets[idx]) };
    },
    patternCustomPresetsExport: async (id) => {
      const all = getCustomPresets();
      const target = id ? all.filter((p) => p.id === id) : all;
      if (target.length === 0) return { ok: false, canceled: true };
      const payload =
        id && target.length === 1
          ? { version: 1, preset: target[0] }
          : { version: 1, presets: target };
      const blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = id && target[0] ? exportFilename(target[0].name) : "comnyang-custom-presets.json";
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      return { ok: true, count: target.length };
    },
    patternCustomPresetsImport: () =>
      new Promise((resolve) => {
        const input = document.createElement("input");
        input.type = "file";
        input.accept = ".json,application/json";
        input.addEventListener("change", () => {
          const file = input.files && input.files[0];
          if (!file) {
            resolve({ ok: false, canceled: true });
            return;
          }
          const reader = new FileReader();
          reader.onload = () => {
            try {
              const data = JSON.parse(String(reader.result || "{}"));
              const source = Array.isArray(data.presets) ? data.presets : data.preset ? [data.preset] : [];
              if (!source.length) {
                resolve({ ok: false });
                return;
              }
              const existing = getCustomPresets();
              let selectedId = null;
              const now = new Date().toISOString();
              for (const item of source) {
                if (!item || typeof item !== "object") continue;
                const saved = {
                  id: `custom-${Date.now()}-${Math.random().toString(16).slice(2, 8)}`,
                  name: uniquePresetName(item.name || "Imported preset", existing),
                  createdAt: now,
                  updatedAt: now,
                  pattern: sanitizePattern(item.pattern),
                };
                existing.push(saved);
                selectedId = saved.id;
              }
              saveCustomPresets(existing);
              resolve({ ok: true, selectedId, count: source.length });
            } catch {
              resolve({ ok: false });
            }
          };
          reader.onerror = () => resolve({ ok: false });
          reader.readAsText(file);
        });
        input.click();
      }),
    patternConfirmClearAll: (message) => showInlineConfirm(message),
    patternConfirmDeletePreset: (message) => showInlineConfirm(message),
    patternConfirmDiscardChanges: (message) => showInlineConfirm(message),
    onPatternChanged: (cb) => on("pattern-changed", cb),
    openPatternEditor: () => notifyHost("open-pattern-editor", {}),
    openMappingEditor: () => notifyHost("open-pattern-editor", {}),
    mappingLoad: async () => ({}),
    mappingSave: async () => ({ ok: false }),
    svgLoad: async (svgName) => {
      const res = await fetch(`../svg/${encodeURIComponent(svgName)}`);
      return res.ok ? res.text() : "";
    },

    // License bypassed in web preview
    licenseActivate: async () => ({ ok: true }),
    licenseCurrent: async () => ({ ok: true }),
    openLandingPage: () => {},
    onLicenseError: () => {},

    // Language
    languageGet: async () => getSettings().language || "en",
    languageSet: async (language) => {
      const lang = normalizeLanguage(language);
      updateSettings({ language: lang });
      broadcast("language-changed", lang);
      return lang;
    },
    onLanguageChanged: (cb) => on("language-changed", cb),
  };

  // Emit initial pattern once listeners attach
  setTimeout(() => {
    const initialPattern = getPattern();
    emitLocal("pattern-changed", initialPattern);
    const s = getSettings();
    emitLocal("reminder-settings-changed", { showButtonOutside: s.showReminderButtonOutside !== false });
  }, 60);
})();
