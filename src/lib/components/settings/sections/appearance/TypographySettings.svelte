<script lang="ts">
  // UI font family and global font scale.
  import { settings } from '$lib/stores/settings';
  import { setSetting } from '$lib/ipc';
  import { applyTypography, FONT_OPTIONS } from '$lib/appearance';
  import * as m from '$paraglide/messages.js';

  const SIZE_OPTIONS = [
    { value: 90, label: () => m.appearance_size_compact() },
    { value: 100, label: () => m.appearance_size_standard() },
    { value: 110, label: () => m.appearance_size_large() },
    { value: 120, label: () => m.appearance_size_xlarge() },
  ];

  const fontLabels: Record<string, () => string> = {
    system: m.appearance_font_system,
    yahei: m.appearance_font_yahei,
    dengxian: m.appearance_font_dengxian,
    simsun: m.appearance_font_simsun,
    kaiti: m.appearance_font_kaiti,
    georgia: m.appearance_font_georgia,
    mono: m.appearance_font_mono,
  };

  async function setFont(value: string) {
    const updated = await setSetting('ui_font', value);
    settings.set(updated);
    applyTypography(updated);
  }

  async function setScale(value: number) {
    const updated = await setSetting('ui_font_scale', String(value));
    settings.set(updated);
    applyTypography(updated);
  }
</script>

<div class="group-label">{m.appearance_group_typography()}</div>

<div class="typography-block">
  <div class="row">
    <div class="row-text">
      <span class="label">{m.appearance_font_label()}</span>
      <span class="desc">{m.appearance_font_desc()}</span>
    </div>
    <select
      class="font-select"
      value={$settings.ui_font}
      onchange={(event) => setFont(event.currentTarget.value)}
      aria-label={m.appearance_font_label()}
    >
      {#each FONT_OPTIONS as option (option.value)}
        <option value={option.value}>{fontLabels[option.value]()}</option>
      {/each}
    </select>
  </div>

  <div class="row">
    <div class="row-text">
      <span class="label">{m.appearance_font_size_label()}</span>
      <span class="desc">{m.appearance_font_size_desc()}</span>
    </div>
    <div class="size-pills" role="group" aria-label={m.appearance_font_size_label()}>
      {#each SIZE_OPTIONS as option (option.value)}
        <button
          type="button"
          class="size-pill"
          class:active={$settings.ui_font_scale === option.value}
          aria-pressed={$settings.ui_font_scale === option.value}
          onclick={() => setScale(option.value)}
        >
          {option.label()}
        </button>
      {/each}
    </div>
  </div>

  <div class="preview">
    <span class="preview-caption">{m.appearance_preview()}</span>
    <span class="preview-text">专注 Aa 25:00 · Now</span>
  </div>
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

  .typography-block {
    margin: 0 20px;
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

  .font-select {
    flex-shrink: 0;
    max-width: 180px;
    padding: 6px 26px 6px 9px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-sm);
    background: var(--surface-inset);
    color: var(--color-foreground);
    font: inherit;
    font-size: 0.78rem;
    cursor: pointer;
    outline: none;
  }

  .font-select:focus {
    border-color: var(--color-accent);
  }

  .size-pills {
    display: inline-flex;
    flex-shrink: 0;
    gap: 2px;
    padding: 3px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
  }

  .size-pill {
    padding: 5px 11px;
    border: none;
    border-radius: var(--radius-pill);
    background: none;
    color: var(--color-foreground-darker, var(--color-foreground));
    font-size: 0.72rem;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .size-pill:hover {
    color: var(--color-foreground);
  }

  .size-pill.active {
    background: color-mix(in oklch, var(--color-accent) 20%, transparent);
    color: var(--color-foreground);
    font-weight: 600;
  }

  .preview {
    display: flex;
    align-items: baseline;
    gap: 12px;
    padding: 12px 14px;
    flex-wrap: wrap;
  }

  .preview-caption {
    font-size: 0.85rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.6;
  }

  .preview-text {
    font-size: 1.05rem;
    color: var(--color-foreground);
  }

  @media (max-width: 620px) {
    .row {
      flex-direction: column;
      align-items: flex-start;
      gap: 8px;
    }
  }
</style>
