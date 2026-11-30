<script lang="ts">
  // Custom wallpaper: pick a local image, dim it, or remove it.
  import { settings } from '$lib/stores/settings';
  import {
    importBackground,
    openImageFilePicker,
    removeBackground,
    setSetting,
  } from '$lib/ipc';
  import { applyBackground, backgroundAssetUrl, invalidateBackgroundCache, applyGlassOpacity } from '$lib/appearance';
  import * as m from '$paraglide/messages.js';

  let preview = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');

  // React to the setting once settings have loaded (and after import/remove).
  let previewKey = '';
  $effect(() => {
    const file = $settings.background_image;
    if (file === previewKey) return;
    previewKey = file;
    if (!file) {
      preview = null;
      return;
    }
    void backgroundAssetUrl()
      .then((url) => {
        if ($settings.background_image === file) preview = url;
      })
      .catch(() => {
        preview = null;
      });
  });

  async function choose() {
    if (busy) return;
    error = '';
    busy = true;
    try {
      const path = await openImageFilePicker();
      if (!path) return;
      invalidateBackgroundCache();
      const fileName = await importBackground(path);
      const updated = await setSetting('background_image', fileName);
      settings.set(updated);
      preview = await backgroundAssetUrl();
      await applyBackground(updated);
    } catch (reason) {
      console.error('[appearance] failed to import background', reason);
      error = m.appearance_action_failed();
    } finally {
      busy = false;
    }
  }

  async function clear() {
    if (busy) return;
    error = '';
    busy = true;
    try {
      await removeBackground();
      invalidateBackgroundCache();
      const updated = await setSetting('background_image', '');
      settings.set(updated);
      preview = null;
      await applyBackground(updated);
    } catch (reason) {
      console.error('[appearance] failed to remove background', reason);
      error = m.appearance_action_failed();
    } finally {
      busy = false;
    }
  }

  /** Live dim preview; persist on release. */
  function previewDim(value: number) {
    document.documentElement.style.setProperty('--app-bg-dim', `${value}%`);
  }

  async function commitDim(value: number) {
    const updated = await setSetting('background_dim', String(value));
    settings.set(updated);
    await applyBackground(updated);
  }

  function previewGlass(value: number) {
    applyGlassOpacity(value);
  }

  async function commitGlass(value: number) {
    const updated = await setSetting('glass_opacity', String(value));
    settings.set(updated);
    applyGlassOpacity(updated.glass_opacity);
  }
</script>

<div class="group-label">{m.appearance_group_background()}</div>

<div class="background-block">
  <div class="row">
    <div class="row-text">
      <span class="label">{m.appearance_bg_image_label()}</span>
      <span class="desc">{m.appearance_bg_image_desc()}</span>
    </div>
    <div class="row-actions">
      {#if $settings.background_image}
        <button type="button" class="btn" onclick={choose} disabled={busy}>
          {m.appearance_bg_replace()}
        </button>
        <button type="button" class="btn danger" onclick={clear} disabled={busy}>
          {m.appearance_bg_remove()}
        </button>
      {:else}
        <button type="button" class="btn primary" onclick={choose} disabled={busy}>
          {m.appearance_bg_choose()}
        </button>
      {/if}
    </div>
  </div>

  {#if $settings.background_image}
    <div class="preview-block">
      {#if preview}
        <img class="preview-image" src={preview} alt={m.appearance_bg_image_label()} />
      {:else}
        <div class="preview-image preview-empty" aria-hidden="true"></div>
      {/if}
      <div class="preview-footer">
        <div class="dim-control">
          <div class="dim-head">
            <span class="dim-label">{m.appearance_bg_dim()}</span>
            <span class="dim-value">{$settings.background_dim}%</span>
          </div>
          <input
            class="dim-range"
            type="range"
            min="0"
            max="80"
            step="5"
            value={$settings.background_dim}
            oninput={(event) => previewDim(event.currentTarget.valueAsNumber)}
            onchange={(event) => commitDim(event.currentTarget.valueAsNumber)}
            aria-label={m.appearance_bg_dim()}
          />
        </div>
        <p class="hint">{m.appearance_bg_hint()}</p>
      </div>
    </div>
  {/if}

  <!-- Panel opacity over the wallpaper -->
  <div class="glass-row">
    <div class="row-text">
      <span class="label">{m.appearance_glass_label()}</span>
      <span class="desc">{m.appearance_glass_desc()}</span>
    </div>
    <div class="glass-control">
      <input
        class="dim-range"
        type="range"
        min="40"
        max="100"
        step="2"
        value={$settings.glass_opacity}
        oninput={(event) => previewGlass(event.currentTarget.valueAsNumber)}
        onchange={(event) => commitGlass(event.currentTarget.valueAsNumber)}
        aria-label={m.appearance_glass_label()}
      />
      <span class="dim-value">{$settings.glass_opacity}%</span>
    </div>
  </div>

  {#if error}<p class="error">{error}</p>{/if}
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

  .background-block {
    margin: 0 20px 12px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-md);
    overflow: hidden;
    background: color-mix(in oklch, var(--color-background-light) 22%, transparent);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 11px 14px;
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .label {
    font-size: 0.8125rem;
    color: var(--color-foreground);
  }

  .desc {
    font-size: 0.7rem;
    line-height: 1.4;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.72;
  }

  .row-actions {
    display: flex;
    gap: 8px;
    flex-shrink: 0;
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
  }

  .btn:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .preview-block {
    padding: 0 14px 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .preview-image {
    display: block;
    width: 100%;
    height: clamp(96px, 16vh, 150px);
    border-radius: var(--radius-md);
    border: 1px solid var(--color-separator);
    object-fit: cover;
    background: var(--surface-inset);
  }

  .preview-empty {
    background: repeating-linear-gradient(
      45deg,
      transparent,
      transparent 8px,
      color-mix(in oklch, var(--color-foreground) 7%, transparent) 8px,
      color-mix(in oklch, var(--color-foreground) 7%, transparent) 16px
    );
  }

  .preview-footer {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .glass-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 10px 14px;
    border-top: 1px solid var(--color-separator);
  }

  .glass-control {
    display: flex;
    align-items: center;
    gap: 10px;
    width: min(260px, 46%);
    flex-shrink: 0;
  }

  .dim-control {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .dim-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }

  .dim-label {
    font-size: 0.72rem;
    color: var(--color-foreground-darker, var(--color-foreground));
  }

  .dim-value {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.8;
  }

  .dim-range {
    width: 100%;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .hint {
    font-size: 0.68rem;
    line-height: 1.45;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.65;
  }

  .error {
    padding: 0 14px 12px;
    font-size: 0.72rem;
    color: color-mix(in oklch, var(--color-focus-round) 82%, var(--color-foreground));
  }

  @media (max-width: 620px) {
    .row {
      flex-direction: column;
      align-items: flex-start;
      gap: 8px;
    }
  }
</style>
