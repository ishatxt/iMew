"use strict";

const form = document.getElementById("license-form");
const input = document.getElementById("license-key");
const button = document.getElementById("activate-button");
const adoptButton = document.getElementById("adopt-button");
const statusMessage = document.getElementById("status-message");
const languageButtons = document.querySelectorAll(".language-option");

const I18N = {
  en: {
    language: "Language",
    intro: "Enter the license key you received from Lemon Squeezy.",
    licenseKey: "License key",
    activate: "Activate",
    adopt: "Adopt Comnyang to start",
    missingKey: "Please enter your license key.",
    activating: "Activating...",
    activated: "Activated. Starting Comnyang.",
    genericError: "We could not activate this license key.",
  },
  ko: {
    language: "언어",
    intro: "Lemon Squeezy에서 받은 라이선스 키를 입력해 주세요.",
    licenseKey: "라이선스 키",
    activate: "인증하기",
    adopt: "콤냥이 입양하고 시작하기",
    missingKey: "라이선스 키를 입력해 주세요.",
    activating: "인증 중입니다...",
    activated: "인증되었습니다. Comnyang을 시작합니다.",
    genericError: "라이선스를 인증할 수 없습니다.",
  },
  ja: {
    language: "言語",
    intro: "Lemon Squeezy で受け取ったライセンスキーを入力してください。",
    licenseKey: "ライセンスキー",
    activate: "有効化",
    adopt: "Comnyang を迎えて始める",
    missingKey: "ライセンスキーを入力してください。",
    activating: "有効化しています...",
    activated: "有効化しました。Comnyang を起動します。",
    genericError: "ライセンスを有効化できませんでした。",
  },
};

let currentLanguage = "en";

function t(key) {
  return (I18N[currentLanguage] && I18N[currentLanguage][key]) || I18N.en[key] || key;
}

function applyLanguage(language) {
  currentLanguage = I18N[language] ? language : "en";
  document.documentElement.lang = currentLanguage;
  for (const el of document.querySelectorAll("[data-i18n]")) {
    el.textContent = t(el.dataset.i18n);
  }
  for (const el of document.querySelectorAll("[data-i18n-aria-label]")) {
    el.setAttribute("aria-label", t(el.dataset.i18nAriaLabel));
  }
  for (const btn of languageButtons) {
    btn.classList.toggle("is-active", btn.dataset.language === currentLanguage);
  }
}

function setStatus(message, ok = false) {
  statusMessage.textContent = message || "";
  statusMessage.classList.toggle("is-ok", ok);
}

function normalizeError(error) {
  if (!error) return t("genericError");
  if (typeof error === "string") return error;
  if (error.message) return error.message;
  return t("genericError");
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const licenseKey = input.value.trim();
  if (!licenseKey) {
    setStatus(t("missingKey"));
    input.focus();
    return;
  }

  button.disabled = true;
  input.disabled = true;
  setStatus(t("activating"));

  try {
    await window.electronAPI.licenseActivate(licenseKey);
    setStatus(t("activated"), true);
  } catch (error) {
    setStatus(normalizeError(error));
    button.disabled = false;
    input.disabled = false;
    input.focus();
  }
});

adoptButton.addEventListener("click", () => {
  window.electronAPI.openLandingPage();
});

window.electronAPI.onLicenseError((message) => {
  if (message) setStatus(message);
});

window.electronAPI.onLanguageChanged((language) => {
  applyLanguage(language);
});

for (const btn of languageButtons) {
  btn.addEventListener("click", async () => {
    const language = await window.electronAPI.languageSet(btn.dataset.language);
    applyLanguage(language);
    setStatus("");
  });
}

window.addEventListener("DOMContentLoaded", async () => {
  applyLanguage(await window.electronAPI.languageGet());
  input.focus();
});
