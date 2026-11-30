<script lang="ts">
  // Pick the symbol shown at the start of the floating timer. Presets are SVG
  // glyphs; "custom" imports a local image served through the asset protocol.
  import { settings } from '$lib/stores/settings';
  import {
    importOverlayIcon,
    openImageFilePicker,
    removeOverlayIcon,
    setSetting,
  } from '$lib/ipc';
  import { invalidateBackgroundCache, overlayIconAssetUrl } from '$lib/appearance';
  import OverlayGlyph from '$lib/components/OverlayGlyph.svelte';
  import * as m from '$paraglide/messages.js';

  const ICONS: { value: string; label: () => string }[] = [
    { value: 'meter', label: m.appearance_icon_meter },
    { value: 'dot', label: m.appearance_icon_dot },
    { value: 'tomato', label: m.appearance_icon_tomato },
    { value: 'hourglass', label: m.appearance_icon_hourglass },
    { value: 'moon', label: m.appearance_icon_moon },
    { value: 'none', label: m.appearance_icon_none },
    { value: 'custom', label: m.appearance_icon_custom },
  ];

  let customUrl = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');
  let borderPreview = $state(1);
  let iconSizePreview = $state(15);
  let iconPaddingPreview = $state(7);

  $effect(() => {
    borderPreview = $settings.overlay_border_width;
    iconSizePreview = $settings.overlay_icon_size;
    iconPaddingPreview = $settings.overlay_icon_padding;
  });

  async function commitNumber(key: string, value: number) {
    const updated = await setSetting(key, String(value));
    settings.set(updated);
  }

  let iconKey = '';
  $effect(() => {
    const file = $settings.overlay_icon_image;
    if (file === iconKey) return;
    iconKey = file;
    if (!file) {
      customUrl = null;
      return;
    }
    void overlayIconAssetUrl()
      .then((url) => {
        if ($settings.overlay_icon_image === file) customUrl = url;
      })
      .catch(() => {
        customUrl = null;
      });
  });

  async function select(value: string) {
    if (busy) return;
    error = '';
    if (value === 'custom') {
      if (!$settings.overlay_icon_image) {
        await pickImage();
        return;
      }
      const updated = await setSetting('overlay_icon', 'custom');
      settings.set(updated);
      return;
    }
    const updated = await setSetting('overlay_icon', value);
    settings.set(updated);
  }

  async function pickImage() {
    if (busy) return;
    error = '';
    busy = true;
    try {
      const path = await openImageFilePicker();
      if (!path) return;
      invalidateBackgroundCache();
      const fileName = await importOverlayIcon(path);
      const withImage = await setSetting('overlay_icon_image', fileName);
      settings.set(withImage);
      const updated = await setSetting('overlay_icon', 'custom');
      settings.set(updated);
      customUrl = await overlayIconAssetUrl();
    } catch (reason) {
      console.error('[appearance] failed to import overlay icon', reason);
      error = m.appearance_action_failed();
    } finally {
      busy = false;
    }
  }

  async function removeImage() {
    if (busy) return;
    error = '';
    busy = true;
    try {
      await removeOverlayIcon();
      invalidateBackgroundCache();
      customUrl = null;
      const cleared = await setSetting('overlay_icon_image', '');
      settings.set(cleared);
      if (settings && $settings.overlay_icon === 'custom') {
        const updated = await setSetting('overlay_icon', 'meter');
        settings.set(updated);
      }
    } catch (reason) {
      console.error('[appearance] failed to remove overlay icon', reason);
      error = m.appearance_action_failed();
    } finally {
      busy = false;
    }
  }
</script>

<div class="group-label">{m.appearance_group_overlay_icon()}</div>

<div class="icon-block">
  <div class="row">
    <div class="row-text">
      <span class="label">{m.appearance_overlay_icon_label()}</span>
      <span class="desc">{m.appearance_overlay_icon_desc()}</span>
    </div>
    {#if $settings.overlay_icon === 'custom'}
      <div class="row-actions">
        <button type="button" class="mini-btn" onclick={pickImage} disabled={busy}>
          {m.appearance_icon_replace()}
        </button>
        <button type="button" class="mini-btn danger" onclick={removeImage} disabled={busy}>
          {m.appearance_icon_remove()}
        </button>
      </div>
    {/if}
  </div>

  <div class="icon-grid" role="radiogroup" aria-label={m.appearance_overlay_icon_label()}>
    {#each ICONS as icon (icon.value)}
      <button
        type="button"
        class="icon-choice"
        class:active={$settings.overlay_icon === icon.value}
        role="radio"
        aria-checked={$settings.overlay_icon === icon.value}
        onclick={() => select(icon.value)}
        title={icon.label()}
      >
        <span class="icon-visual">
          {#if icon.value === 'custom' && customUrl}
            <OverlayGlyph name="custom" imageUrl={customUrl} size={18} />
          {:else}
            <OverlayGlyph
              name={icon.value === 'custom' ? 'dot' : icon.value}
              size={18}
            />
          {/if}
        </span>
        <span class="icon-label">
          {icon.value === 'custom' && customUrl ? icon.label() : icon.label()}
        </span>
      </button>
    {/each}
  </div>

  <div class="tuning">
    <label class="tuning-row">
      <span class="tuning-label">{m.appearance_overlay_border()}</span>
      <input
        class="tuning-range"
        type="range"
        min="0"
        max="4"
        step="1"
        value={borderPreview}
        oninput={(event) => (borderPreview = event.currentTarget.valueAsNumber)}
        onchange={(event) => commitNumber('overlay_border_width', event.currentTarget.valueAsNumber)}
      />
      <span class="tuning-value">{borderPreview}px</span>
    </label>
    <label class="tuning-row">
      <span class="tuning-label">{m.appearance_overlay_icon_padding()}</span>
      <input
        class="tuning-range"
        type="range"
        min="0"
        max="14"
        step="1"
        value={iconPaddingPreview}
        oninput={(event) => (iconPaddingPreview = event.currentTarget.valueAsNumber)}
        onchange={(event) => commitNumber('overlay_icon_padding', event.currentTarget.valueAsNumber)}
      />
      <span class="tuning-value">{iconPaddingPreview}px</span>
    </label>
    <label class="tuning-row">
      <span class="tuning-label">{m.appearance_overlay_icon_size()}</span>
      <input
        class="tuning-range"
        type="range"
        min="12"
        max="28"
        step="1"
        value={iconSizePreview}
        oninput={(event) => (iconSizePreview = event.currentTarget.valueAsNumber)}
        onchange={(event) => commitNumber('overlay_icon_size', event.currentTarget.valueAsNumber)}
      />
      <span class="tuning-value">{iconSizePreview}px</span>
    </label>
    <label class="tuning-row">
      <span class="tuning-label">{m.appearance_overlay_border()}</span>
      <input
        class="tuning-range"
        type="range"
        min="0"
        max="4"
        step="1"
        value={borderPreview}
        oninput={(event) => (borderPreview = event.currentTarget.valueAsNumber)}
        onchange={(event) => commitNumber('overlay_border_width', event.currentTarget.valueAsNumber)}
      />
      <span class="tuning-value">{borderPreview}px</span>
    </label>
  </div>

  <div class="overlay-preview">
    <span class="preview-caption">{m.appearance_overlay_preview()}</span>
    <span class="pill-preview" style:border-width={`${borderPreview}px`}>
      {#if $settings.overlay_icon !== 'none'}
        <span
          class="pill-icon-chip"
          style:padding={`${iconPaddingPreview}px`}
        >
          <OverlayGlyph
            name={$settings.overlay_icon === 'custom' && !customUrl ? 'meter' : $settings.overlay_icon}
            imageUrl={customUrl}
            size={iconSizePreview}
          />
        </span>
      {/if}
      <span class="preview-text">25:00</span>
    </span>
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

  .icon-block {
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
    border-bottom: 1px solid var(--color-separator);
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
    gap: 6px;
    flex-shrink: 0;
  }

  .mini-btn {
    padding: 4px 10px;
    border: 1px solid color-mix(in oklch, var(--color-foreground) 18%, transparent);
    border-radius: var(--radius-pill);
    background: none;
    color: var(--color-foreground-darker, var(--color-foreground));
    font-size: 0.68rem;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .mini-btn:hover:enabled {
    color: var(--color-foreground);
    border-color: color-mix(in oklch, var(--color-foreground) 38%, transparent);
  }

  .mini-btn.danger {
    color: color-mix(in oklch, var(--color-focus-round) 80%, var(--color-foreground));
    border-color: color-mix(in oklch, var(--color-focus-round) 32%, transparent);
  }

  .mini-btn:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .icon-grid {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 6px;
    padding: 12px 14px;
  }

  @media (max-width: 720px) {
    .icon-grid {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }

  .icon-choice {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    padding: 9px 4px 7px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: color-mix(in oklch, var(--color-foreground) 4%, transparent);
    color: var(--color-foreground-darker, var(--color-foreground));
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .icon-choice:hover {
    color: var(--color-foreground);
    background: color-mix(in oklch, var(--color-foreground) 7%, transparent);
  }

  .icon-choice.active {
    border-color: color-mix(in oklch, var(--color-accent) 60%, transparent);
    background: color-mix(in oklch, var(--color-accent) 14%, transparent);
    color: var(--color-foreground);
  }

  .icon-visual {
    display: grid;
    place-items: center;
    min-height: 20px;
  }

  .icon-label {
    font-size: 0.62rem;
    line-height: 1.2;
    text-align: center;
    opacity: 0.8;
  }

  .overlay-preview {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 14px 14px;
  }

  .tuning {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 14px 12px;
  }

  .tuning-row {
    display: grid;
    grid-template-columns: 86px minmax(0, 1fr) 40px;
    align-items: center;
    gap: 10px;
  }

  .tuning-label {
    font-size: 0.72rem;
    color: var(--color-foreground-darker, var(--color-foreground));
  }

  .tuning-range {
    width: 100%;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .tuning-value {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    text-align: end;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.85;
  }

  .preview-caption {
    font-size: 0.7rem;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.6;
  }

  .pill-preview {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 14px 6px 10px;
    border-radius: 999px;
    border: 1px solid color-mix(in oklch, var(--color-foreground) 12%, transparent);
    background: color-mix(in oklch, var(--color-background-light) 72%, var(--color-background));
    color: var(--color-foreground);
    box-shadow:
      0 1px 1px color-mix(in oklch, black 18%, transparent),
      0 8px 18px color-mix(in oklch, black 20%, transparent);
  }

  .pill-icon-chip {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    border-radius: 8px;
    background: var(--color-accent);
    color: var(--color-background);
  }

  .preview-text {
    font-family: var(--font-mono);
    font-size: 0.72rem;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }

  .error {
    padding: 0 14px 12px;
    font-size: 0.72rem;
    color: color-mix(in oklch, var(--color-focus-round) 82%, var(--color-foreground));
  }
</style>
