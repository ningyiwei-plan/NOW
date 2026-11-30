<script lang="ts">
  // In-app theme colour editor. Edits are previewed live and persisted as a
  // custom theme file (see src-tauri/src/themes/mod.rs).
  import { onDestroy, onMount } from 'svelte';
  import type { UnlistenFn } from '@tauri-apps/api/event';
  import type { Settings, Theme } from '$lib/types';
  import { settings } from '$lib/stores/settings';
  import { applyTheme } from '$lib/stores/theme';
  import { deleteTheme, getThemes, onThemesChanged, saveTheme, setSetting } from '$lib/ipc';
  import * as m from '$paraglide/messages.js';

  /** Editors are keyed by CSS custom property; labels are resolved lazily so
      they follow the active locale. */
  const COLOR_ROWS: { key: string; label: () => string }[] = [
    { key: '--color-background', label: () => m.appearance_color_background() },
    { key: '--color-background-light', label: () => m.appearance_color_background_light() },
    { key: '--color-background-lightest', label: () => m.appearance_color_background_lightest() },
    { key: '--color-foreground', label: () => m.appearance_color_foreground() },
    { key: '--color-foreground-darker', label: () => m.appearance_color_foreground_darker() },
    { key: '--color-foreground-darkest', label: () => m.appearance_color_foreground_darkest() },
    { key: '--color-accent', label: () => m.appearance_color_accent() },
    { key: '--color-focus-round', label: () => m.appearance_color_focus_round() },
    { key: '--color-short-round', label: () => m.appearance_color_short_round() },
    { key: '--color-long-round', label: () => m.appearance_color_long_round() },
  ];

  let themes = $state<Theme[]>([]);
  let osDark = $state(false);
  let open = $state(false);
  let draft = $state<Record<string, string>>({});
  let themeName = $state('');
  let editingKey = $state('');
  let busy = $state(false);
  let error = $state('');
  let notice = $state('');
  let confirmDelete = $state(false);

  /** Which theme slot the editor is currently targeting. */
  const slot = $derived(
    $settings.theme_mode === 'dark' || ($settings.theme_mode === 'auto' && osDark) ? 'dark' : 'light'
  );
  const activeName = $derived(slot === 'light' ? $settings.theme_light : $settings.theme_dark);
  const activeTheme = $derived(themes.find((theme) => theme.name === activeName));

  function defaultName(theme: Theme): string {
    return theme.is_custom
      ? theme.name
      : `${theme.name} ${m.appearance_theme_custom_suffix()}`;
  }

  /** Normalise `#rgb` / `#rrggbb` / `#rrggbbaa` into a lower-case hex string. */
  function normalizeHex(value: string): string | null {
    const trimmed = value.trim();
    if (/^#[0-9a-f]{3}$/i.test(trimmed)) {
      return (
        '#' +
        trimmed
          .slice(1)
          .split('')
          .map((c) => c + c)
          .join('')
      ).toLowerCase();
    }
    if (/^#[0-9a-f]{6}$/i.test(trimmed) || /^#[0-9a-f]{8}$/i.test(trimmed)) {
      return trimmed.toLowerCase();
    }
    return null;
  }

  /** Value acceptable for `<input type="color">` (6-digit hex). */
  function colorInputValue(value: string): string {
    const normalized = normalizeHex(value ?? '');
    return normalized && normalized.length === 9 ? normalized.slice(0, 7) : (normalized ?? '#000000');
  }

  function setColor(key: string, raw: string) {
    const hex = normalizeHex(raw);
    if (!hex) return;
    draft = { ...draft, [key]: hex };
  }

  function resetDraft() {
    if (!activeTheme) return;
    draft = { ...activeTheme.colors };
    themeName = defaultName(activeTheme);
    editingKey = `${slot}:${activeTheme.name}`;
  }

  function toggleEditor() {
    if (!activeTheme) return;
    error = '';
    notice = '';
    confirmDelete = false;
    if (open) {
      open = false;
      applyTheme(activeTheme);
    } else {
      resetDraft();
      open = true;
    }
  }

  function revert() {
    if (!activeTheme) return;
    resetDraft();
    confirmDelete = false;
    applyTheme(activeTheme);
  }

  async function save() {
    if (!activeTheme || busy) return;
    error = '';
    notice = '';
    const trimmed = themeName.trim();
    if (!trimmed) {
      error = m.appearance_theme_name_required();
      return;
    }
    // Editing a custom theme in place is fine; colliding with a different
    // bundled theme name is not.
    const conflict = themes.some(
      (theme) =>
        !theme.is_custom &&
        theme.name.toLowerCase() === trimmed.toLowerCase() &&
        theme.name.toLowerCase() !== activeTheme.name.toLowerCase()
    );
    if (conflict) {
      error = m.appearance_theme_name_conflict();
      return;
    }

    busy = true;
    try {
      const list = await saveTheme(trimmed, draft);
      themes = list;
      open = false;
      confirmDelete = false;
      notice = m.appearance_theme_saved();

      const currentName = slot === 'light' ? $settings.theme_light : $settings.theme_dark;
      if (currentName !== trimmed) {
        const updated = await setSetting(slot === 'light' ? 'theme_light' : 'theme_dark', trimmed);
        settings.set(updated);
      }
      const saved = list.find((theme) => theme.name === trimmed);
      if (saved) applyTheme(saved);
    } catch (reason) {
      console.error('[appearance] failed to save theme', reason);
      error = m.appearance_action_failed();
    } finally {
      busy = false;
    }
  }

  async function remove() {
    if (!activeTheme?.is_custom || busy) return;
    if (!confirmDelete) {
      confirmDelete = true;
      return;
    }

    busy = true;
    error = '';
    notice = '';
    try {
      const target = activeTheme.name;
      // Point every slot that references this theme at the built-in default
      // before deleting the file, so no window is left with a missing theme.
      let lastSettings: Settings | null = null;
      if ($settings.theme_light === target) {
        lastSettings = await setSetting('theme_light', 'Now Light');
      }
      if ($settings.theme_dark === target) {
        lastSettings = await setSetting('theme_dark', 'Now Dark');
      }
      if (lastSettings) settings.set(lastSettings);

      themes = await deleteTheme(target);
      open = false;
      confirmDelete = false;
      notice = m.appearance_theme_deleted();
    } catch (reason) {
      console.error('[appearance] failed to delete theme', reason);
      error = m.appearance_action_failed();
    } finally {
      busy = false;
    }
  }

  // Keep the draft in sync when the resolved theme or slot changes while the
  // editor is closed (or when the user switches light/dark mode).
  $effect(() => {
    const theme = activeTheme;
    if (!theme) return;
    const key = `${slot}:${theme.name}`;
    if (!open) {
      draft = { ...theme.colors };
      themeName = defaultName(theme);
      editingKey = key;
      return;
    }
    if (key !== editingKey) {
      draft = { ...theme.colors };
      themeName = defaultName(theme);
      editingKey = key;
      confirmDelete = false;
    }
  });

  // Live preview while editing.
  $effect(() => {
    if (!open || !activeTheme) return;
    const colors: Record<string, string> = {};
    for (const [key, value] of Object.entries(draft)) {
      if (typeof value === 'string' && value.trim()) colors[key] = value;
    }
    applyTheme({ name: activeTheme.name, colors, is_custom: activeTheme.is_custom });
  });

  onMount(() => {
    const cleanups: UnlistenFn[] = [];
    let disposed = false;
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    osDark = media.matches;
    const onScheme = (event: MediaQueryListEvent) => {
      osDark = event.matches;
    };
    media.addEventListener('change', onScheme);

    void (async () => {
      try {
        const list = await getThemes();
        if (!disposed) themes = list;
      } catch (reason) {
        console.error('[appearance] failed to load themes', reason);
      }
      const unlisten = await onThemesChanged((list) => {
        themes = list;
      });
      if (disposed) unlisten();
      else cleanups.push(unlisten);
    })();

    return () => {
      disposed = true;
      media.removeEventListener('change', onScheme);
      for (const fn of cleanups) fn();
    };
  });

  // Never leave an unsaved preview applied when the section unmounts.
  onDestroy(() => {
    if (open && activeTheme) applyTheme(activeTheme);
  });
</script>

<div class="group-label">{m.appearance_group_colors()}</div>

<div class="editor-block">
  <button class="editor-toggle" class:open onclick={toggleEditor} disabled={!activeTheme}>
    <span class="toggle-meta">
      <span class="toggle-title">{m.appearance_colors_customize()}</span>
      <span class="toggle-desc">{m.appearance_colors_desc()}</span>
    </span>
    <span class="toggle-right">
      <span class="current-theme">
        {activeTheme?.name ?? '—'}
        {#if activeTheme?.is_custom}
          <span class="custom-badge">{m.appearance_badge_custom()}</span>
        {/if}
      </span>
      <svg
        class="chevron"
        class:rotated={open}
        width="14"
        height="14"
        viewBox="0 0 24 24"
        fill="currentColor"
        aria-hidden="true"
      >
        <path d="M7 10l5 5 5-5z" />
      </svg>
    </span>
  </button>

  {#if open && activeTheme}
    <div class="editor-body">
      <div class="swatch-grid">
        {#each COLOR_ROWS as row (row.key)}
          {@const value = draft[row.key] ?? ''}
          <div class="color-row">
            <input
              class="color-input"
              type="color"
              value={colorInputValue(value)}
              oninput={(event) => setColor(row.key, event.currentTarget.value)}
              aria-label={row.label()}
            />
            <span class="color-label">{row.label()}</span>
            <input
              class="hex-input"
              type="text"
              spellcheck="false"
              autocomplete="off"
              maxlength="9"
              value={value}
              oninput={(event) => setColor(row.key, event.currentTarget.value)}
              onblur={(event) => {
                const normalized = normalizeHex(event.currentTarget.value);
                event.currentTarget.value =
                  normalized ?? activeTheme?.colors[row.key] ?? colorInputValue(value);
              }}
              aria-label={row.label()}
            />
          </div>
        {/each}
      </div>

      <div class="name-row">
        <label class="name-label" for="theme-name-input">{m.appearance_theme_name()}</label>
        <input
          id="theme-name-input"
          class="name-input"
          type="text"
          maxlength="64"
          bind:value={themeName}
          placeholder={m.appearance_theme_name_placeholder()}
        />
      </div>

      <p class="hint">{m.appearance_custom_hint()}</p>

      <div class="actions">
        {#if activeTheme.is_custom}
          <button class="btn danger" class:confirming={confirmDelete} onclick={remove} disabled={busy}>
            {confirmDelete ? m.appearance_theme_delete_confirm() : m.appearance_theme_delete()}
          </button>
        {/if}
        <span class="spacer"></span>
        <button class="btn" onclick={revert} disabled={busy}>{m.appearance_theme_revert()}</button>
        <button class="btn primary" onclick={save} disabled={busy}>
          {m.appearance_theme_save()}
        </button>
      </div>
    </div>
  {/if}

  {#if error}<p class="feedback error">{error}</p>{/if}
  {#if notice}<p class="feedback notice">{notice}</p>{/if}
</div>

<style>
  .group-label {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.68rem;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.6;
    margin: 0;
    padding: 16px 20px 6px;
  }

  .editor-block {
    margin: 0 20px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-md);
    overflow: hidden;
    background: color-mix(in oklch, var(--color-background-light) 22%, transparent);
  }

  .editor-toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    width: 100%;
    padding: 11px 14px;
    background: none;
    border: none;
    cursor: pointer;
    text-align: left;
  }

  .editor-toggle:hover {
    background: color-mix(in oklch, var(--color-background) 88%, var(--color-foreground) 12%);
  }

  .editor-toggle.open {
    border-bottom: 1px solid var(--color-separator);
  }

  .toggle-meta {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .toggle-title {
    font-size: 0.8125rem;
    color: var(--color-foreground);
  }

  .toggle-desc {
    font-size: 0.7rem;
    line-height: 1.4;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.72;
  }

  .toggle-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
    font-size: 0.75rem;
    color: var(--color-foreground-darker, var(--color-foreground));
  }

  .current-theme {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 190px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .custom-badge {
    font-size: 0.6rem;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    padding: 1px 5px;
    border-radius: 3px;
    background: color-mix(in oklch, var(--color-accent) 20%, transparent);
    color: var(--color-accent);
  }

  .chevron {
    flex-shrink: 0;
    opacity: 0.55;
    transition: transform var(--dur-base) var(--ease-spring);
  }

  .chevron.rotated {
    transform: rotate(180deg);
  }

  .editor-body {
    padding: 12px 14px 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    animation: reveal 200ms var(--ease-out) both;
  }

  @keyframes reveal {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .swatch-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  @media (max-width: 620px) {
    .swatch-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  .color-row {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    padding: 6px 8px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-sm);
    background: color-mix(in oklch, var(--color-background) 70%, transparent);
  }

  .color-input {
    width: 26px;
    height: 26px;
    flex-shrink: 0;
    padding: 0;
    border: 1px solid color-mix(in oklch, var(--color-foreground) 22%, transparent);
    border-radius: 7px;
    background: none;
    cursor: pointer;
  }

  .color-input::-webkit-color-swatch-wrapper {
    padding: 2px;
  }

  .color-input::-webkit-color-swatch {
    border: none;
    border-radius: 5px;
  }

  .color-label {
    flex: 1;
    min-width: 0;
    font-size: 0.75rem;
    color: var(--color-foreground);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hex-input {
    width: 86px;
    flex-shrink: 0;
    padding: 4px 6px;
    border: 1px solid var(--color-separator);
    border-radius: 5px;
    background: var(--surface-inset);
    color: var(--color-foreground-darker, var(--color-foreground));
    font-family: var(--font-mono);
    font-size: 0.68rem;
    letter-spacing: 0.02em;
    text-align: center;
    outline: none;
  }

  .hex-input:focus {
    border-color: var(--color-accent);
    color: var(--color-foreground);
  }

  .name-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .name-label {
    flex-shrink: 0;
    font-size: 0.75rem;
    color: var(--color-foreground-darker, var(--color-foreground));
  }

  .name-input {
    flex: 1;
    min-width: 0;
    padding: 6px 9px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-sm);
    background: var(--surface-inset);
    color: var(--color-foreground);
    font: inherit;
    font-size: 0.8rem;
    outline: none;
  }

  .name-input:focus {
    border-color: var(--color-accent);
  }

  .hint {
    font-size: 0.68rem;
    line-height: 1.45;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.65;
  }

  .feedback {
    padding: 8px 14px 10px;
    font-size: 0.72rem;
    line-height: 1.4;
    border-top: 1px solid var(--color-separator);
  }

  .feedback.error {
    color: color-mix(in oklch, var(--color-focus-round) 82%, var(--color-foreground));
  }

  .feedback.notice {
    color: var(--color-accent);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .spacer {
    flex: 1;
  }

  .btn {
    padding: 6px 13px;
    border: 1px solid color-mix(in oklch, var(--color-foreground) 18%, transparent);
    border-radius: var(--radius-pill);
    background: none;
    color: var(--color-foreground-darker, var(--color-foreground));
    font-size: 0.75rem;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .btn:hover:enabled {
    color: var(--color-foreground);
    border-color: color-mix(in oklch, var(--color-foreground) 38%, transparent);
  }

  .btn.primary {
    border-color: color-mix(in oklch, var(--color-accent) 55%, transparent);
    color: color-mix(in oklch, var(--color-accent) 85%, var(--color-foreground));
    background: color-mix(in oklch, var(--color-accent) 12%, transparent);
  }

  .btn.primary:hover:enabled {
    background: color-mix(in oklch, var(--color-accent) 20%, transparent);
  }

  .btn.danger {
    border-color: color-mix(in oklch, var(--color-focus-round) 32%, transparent);
    color: color-mix(in oklch, var(--color-focus-round) 80%, var(--color-foreground));
  }

  .btn.danger:hover:enabled {
    background: color-mix(in oklch, var(--color-focus-round) 12%, transparent);
    border-color: color-mix(in oklch, var(--color-focus-round) 60%, transparent);
  }

  .btn.confirming {
    border-color: var(--color-focus-round);
    background: color-mix(in oklch, var(--color-focus-round) 16%, transparent);
  }

  .btn:disabled {
    opacity: 0.45;
    cursor: default;
  }

  @media (prefers-reduced-motion: reduce) {
    .editor-body {
      animation: none;
    }
    .chevron {
      transition: none;
    }
  }
</style>
