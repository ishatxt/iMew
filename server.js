"use strict";

const express = require("express");
const path = require("path");
const fs = require("fs");

const app = express();
const PORT = Number(process.env.PORT) || 3000;
const HOST = "0.0.0.0";

const MIME_MAP = {
  ".svg": "image/svg+xml",
  ".m4a": "audio/mp4",
  ".json": "application/json; charset=utf-8",
  ".ico": "image/x-icon",
};

app.use((req, res, next) => {
  const ext = path.extname(req.path).toLowerCase();
  if (MIME_MAP[ext]) {
    res.type(MIME_MAP[ext]);
  }
  next();
});

// Explicit endpoint to list preset pattern files
const PATTERN_PRESETS = [
  { id: "black-cat", label: { en: "Black cat", ko: "검은냥이", ja: "黒ねこ" }, file: "black-cat.json", image: "/workspace/assets/img/presets/black.png" },
  { id: "white-cat", label: { en: "White cat", ko: "하얀냥이", ja: "白ねこ" }, file: "white-cat.json", image: "/workspace/assets/img/presets/white.png" },
  { id: "cheese-cat", label: { en: "Cheese cat", ko: "치즈냥이", ja: "茶トラ" }, file: "cheese-cat.json", image: "/workspace/assets/img/presets/orange.png" },
  { id: "siamese-cat", label: { en: "Siamese cat", ko: "샴고양이", ja: "シャムねこ" }, file: "siamese-cat.json", image: "/workspace/assets/img/presets/siamese.png" },
  { id: "mackerel-tabby", label: { en: "Mackerel tabby", ko: "고등어냥이", ja: "サバトラ" }, file: "mackerel-tabby.json", image: "/workspace/assets/img/presets/mackerel.png" },
  { id: "calico-cat", label: { en: "Calico cat", ko: "삼색냥이", ja: "三毛ねこ" }, file: "calico-cat.json", image: "/workspace/assets/img/presets/calico.png" },
  { id: "russian-blue", label: { en: "Russian Blue", ko: "러시안블루", ja: "ロシアンブルー" }, file: "rusian-blue.json", image: "/workspace/assets/img/presets/rusian-blue.png" },
];

app.get("/api/presets", (_req, res) => {
  const presets = [];
  for (const preset of PATTERN_PRESETS) {
    const filePath = path.join(__dirname, "presets", "patterns", path.basename(preset.file));
    try {
      const pattern = JSON.parse(fs.readFileSync(filePath, "utf8"));
      presets.push({
        id: preset.id,
        label: preset.label,
        source: "builtin",
        image: preset.image,
        pattern,
      });
    } catch {
      // Skip unreadable preset file
    }
  }
  res.json(presets);
});

app.get("/api/health", (_req, res) => {
  res.json({ ok: true });
});

// Serve static assets from project root (excluding server/electron internals)
const ALLOWED_ROOT_DIRS = [
  "/assets",
  "/editor",
  "/license",
  "/presets",
  "/renderer",
  "/svg",
  "/workspace",
];

for (const dir of ALLOWED_ROOT_DIRS) {
  app.use(dir, express.static(path.join(__dirname, dir.slice(1))));
}

app.get("/", (_req, res) => {
  res.sendFile(path.join(__dirname, "index.html"));
});

app.get("/web-bridge.js", (_req, res) => {
  res.sendFile(path.join(__dirname, "web-bridge.js"));
});

app.get("/host.js", (_req, res) => {
  res.sendFile(path.join(__dirname, "host.js"));
});

app.get("/host.css", (_req, res) => {
  res.sendFile(path.join(__dirname, "host.css"));
});

app.get("/favicon.ico", (_req, res) => {
  res.sendFile(path.join(__dirname, "assets", "comnyang-logo.ico"));
});

app.listen(PORT, HOST, () => {
  console.log(`[Comnyang] Web server running at http://${HOST}:${PORT}`);
});
