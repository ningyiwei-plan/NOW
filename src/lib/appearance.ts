// Shared appearance application: theme colours, UI font, font scale and the
// custom wallpaper. Every window routes its settings through this module so a
// change made in Settings is reflected consistently in the workspace, the
// settings/stats pages and the floating timer.

import { convertFileSrc } from '@tauri-apps/api/core';
import type { Settings, Theme } from '$lib/types';
import { applyTheme } from '$lib/stores/theme';
import { resolveThemeName } from '$lib/utils/theme';
import { getBackgroundPath, getOverlayIconPath, getThemes } from '$lib/ipc';

/** Selectable UI font families. `system` keeps the platform UI stack. */
export const FONT_OPTIONS = [
  { value: 'system', labelKey: 'appearance_font_system' },
  { value: 'yahei', labelKey: 'appearance_font_yahei' },
  { value: 'dengxian', labelKey: 'appearance_font_dengxian' },
  { value: 'simsun', labelKey: 'appearance_font_simsun' },
  { value: 'kaiti', labelKey: 'appearance_font_kaiti' },
  { value: 'georgia', labelKey: 'appearance_font_georgia' },
  { value: 'mono', labelKey: 'appearance_font_mono' },
] as const;

export type FontOption = (typeof FONT_OPTIONS)[number]['value'];

const FONT_STACKS: Record<string, string> = {
  system:
    "'InterVariable', 'Inter', 'Segoe UI Variable Text', 'Segoe UI', 'Microsoft YaHei UI', system-ui, sans-serif",
  yahei: "'Microsoft YaHei UI', 'Microsoft YaHei', 'Segoe UI', system-ui, sans-serif",
  dengxian: "'DengXian', 'Segoe UI', 'Microsoft YaHei UI', system-ui, sans-serif",
  simsun: "'SimSun', 'Songti SC', 'Segoe UI', serif",
  kaiti: "'KaiTi', 'Kaiti SC', 'Segoe UI', serif",
  georgia: "Georgia, 'Times New Roman', 'Microsoft YaHei UI', serif",
  mono: "'Cascadia Mono', 'JetBrains Mono', 'Consolas', 'SF Mono', ui-monospace, monospace",
};

/** Font stacks keyed by setting value, for the settings-page preview. */
export function fontStack(key: string): string {
  return FONT_STACKS[key] ?? FONT_STACKS.system;
}

function clamp(value: unknown, min: number, max: number, fallback: number): number {
  const n = Number(value);
  if (!Number.isFinite(n)) return fallback;
  return Math.min(max, Math.max(min, n));
}

/** Apply the UI font family and the global font scale (85–125 %). */
export function applyTypography(settings: Settings): void {
  const root = document.documentElement;
  root.style.setProperty('--font-ui', fontStack(settings.ui_font));
  root.style.setProperty(
    '--ui-font-scale',
    String(clamp(settings.ui_font_scale, 85, 125, 100) / 100)
  );
}

/** Panel opacity over a wallpaper: user-adjustable in Settings → Appearance. */
export function applyGlassOpacity(percent: number): void {
  const root = document.documentElement;
  // 0 % removes the tint and the frosted backdrop entirely, letting the
  // wallpaper read sharp through the panels.
  const strong = clamp(percent, 0, 100, 72);
  root.style.setProperty('--glass-tint', `${Math.max(0, strong - 12)}%`);
  root.style.setProperty('--glass-strong-tint', `${strong}%`);
  root.classList.toggle('glass-clear', strong === 0);
}

/** Approximate the perceived brightness of a hex colour (0 = black, 1 = white). */
function hexLuminance(hex: string | undefined): number {
  if (!hex) return 0;
  let value = hex.trim().replace('#', '');
  if (value.length === 3) {
    value = value
      .split('')
      .map((c) => c + c)
      .join('');
  }
  if (value.length < 6 || !/^[0-9a-f]{6}/i.test(value)) return 0;
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(value.slice(i, i + 2), 16) / 255);
  const linear = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
}

// Wallpaper and custom overlay icons are stored on disk and served through the
// Tauri asset protocol. Nothing multi-megabyte ever travels through IPC and the
// CSS only holds a short URL, which keeps large photos reliable.
let backgroundCache: { key: string; url: string | null } | null = null;
let overlayIconCache: { key: string; url: string | null } | null = null;

/** Drop cached asset URLs (used after importing/removing an image). */
export function invalidateBackgroundCache(): void {
  backgroundCache = null;
  overlayIconCache = null;
}

/** Asset URL for the configured wallpaper, or null when none/failed. */
export async function backgroundAssetUrl(): Promise<string | null> {
  try {
    const path = await getBackgroundPath();
    return path ? convertFileSrc(path) : null;
  } catch (error) {
    console.warn('[appearance] failed to resolve background image', error);
    return null;
  }
}

/** Asset URL for the configured custom floating-timer icon, or null. */
export async function overlayIconAssetUrl(): Promise<string | null> {
  try {
    const path = await getOverlayIconPath();
    return path ? convertFileSrc(path) : null;
  } catch (error) {
    console.warn('[appearance] failed to resolve overlay icon', error);
    return null;
  }
}

async function applyBackground(settings: Settings): Promise<void> {
  const root = document.documentElement;
  root.style.setProperty('--app-bg-dim', `${clamp(settings.background_dim, 0, 80, 45)}%`);

  const file = settings.background_image?.trim() ?? '';
  if (!file) {
    root.classList.remove('has-bg-image');
    root.style.removeProperty('--app-bg-image');
    return;
  }

  if (backgroundCache?.key !== file) {
    backgroundCache = { key: file, url: await backgroundAssetUrl() };
  }

  const url = backgroundCache.url;
  if (!url) {
    root.classList.remove('has-bg-image');
    root.style.removeProperty('--app-bg-image');
    return;
  }
  root.style.setProperty('--app-bg-image', `url("${url}")`);
  root.classList.add('has-bg-image');
}

/**
 * Make sure the cached theme list contains the theme the settings resolve to.
 * A freshly saved custom theme can become active before the `themes:changed`
 * broadcast has been processed; in that case the list is refreshed once.
 */
export async function ensureActiveTheme(
  settings: Settings,
  themes: Theme[],
  osDark: boolean
): Promise<Theme[]> {
  const name = resolveThemeName(settings, osDark);
  if (themes.length === 0 || themes.some((theme) => theme.name === name)) return themes;
  try {
    return await getThemes();
  } catch {
    return themes;
  }
}

/**
 * Apply the resolved theme plus all appearance settings.
 * Returns the theme that ended up active (or `null` when no themes exist).
 */
export async function applyAppearance(
  settings: Settings,
  themes: Theme[],
  osDark: boolean
): Promise<Theme | null> {
  const theme = themes.find((t) => t.name === resolveThemeName(settings, osDark)) ?? themes[0] ?? null;
  if (theme) applyTheme(theme);

  // Glass surfaces need stronger tinting over bright wallpapers. Expose the
  // resolved theme's tone so CSS can pick the right glass recipe.
  document.documentElement.dataset.tone =
    hexLuminance(theme?.colors['--color-background']) > 0.45 ? 'light' : 'dark';

  applyTypography(settings);
  applyGlassOpacity(settings.glass_opacity);
  await applyBackground(settings);
  return theme;
}

/** Apply only the wallpaper (used by the background settings preview). */
export { applyBackground };
