// Darstellung: "system" folgt dem Betriebssystem, "light"/"dark" erzwingen eine Variante.
import { getCurrentWindow } from "@tauri-apps/api/window";

const KEY = "astroraw.theme";
export const THEMES = ["system", "light", "dark"];
export const THEME_LABEL = { system: "🖥 Auto", light: "☀️ Hell", dark: "🌙 Dunkel" };

export function loadTheme() {
  const saved = localStorage.getItem(KEY);
  return THEMES.includes(saved) ? saved : "system";
}

export function applyTheme(mode) {
  const root = document.documentElement;
  if (mode === "system") delete root.dataset.theme;
  else root.dataset.theme = mode;
  localStorage.setItem(KEY, mode);
  // Native Titelleiste mitziehen (null = Systemeinstellung)
  getCurrentWindow().setTheme(mode === "system" ? null : mode).catch(() => {});
}

export function nextTheme(mode) {
  return THEMES[(THEMES.indexOf(mode) + 1) % THEMES.length];
}
