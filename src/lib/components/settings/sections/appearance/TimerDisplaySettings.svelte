<script lang="ts">
  // Choose the main timer card size (standard vs. large / immersive).
  import { settings } from '$lib/stores/settings';
  import { setSetting } from '$lib/ipc';
  import * as m from '$paraglide/messages.js';

  async function setSize(value: 'standard' | 'large') {
    if ($settings.timer_size === value) return;
    const updated = await setSetting('timer_size', value);
    settings.set(updated);
  }
</script>

<div class="group-label">{m.appearance_group_timer()}</div>

<div class="timer-block">
  <div class="row">
    <div class="row-text">
      <span class="label">{m.appearance_timer_label()}</span>
      <span class="desc">{m.appearance_timer_desc()}</span>
    </div>
    <div class="size-pills" role="group" aria-label={m.appearance_timer_label()}>
      <button
        type="button"
        class:active={$settings.timer_size !== 'large'}
        aria-pressed={$settings.timer_size !== 'large'}
        onclick={() => setSize('standard')}
      >
        {m.appearance_timer_standard()}
      </button>
      <button
        type="button"
        class:active={$settings.timer_size === 'large'}
        aria-pressed={$settings.timer_size === 'large'}
        onclick={() => setSize('large')}
      >
        {m.appearance_timer_large()}
      </button>
    </div>
  </div>

  <div class="preview">
    <div class="preview-card" class:large={$settings.timer_size === 'large'}>
      <span class="preview-ring" aria-hidden="true"></span>
      <span class="preview-time">25:00</span>
    </div>
    <span class="preview-caption">{m.appearance_overlay_preview()}</span>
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

  .timer-block {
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

  .size-pills {
    display: inline-flex;
    flex-shrink: 0;
    gap: 2px;
    padding: 3px;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
  }

  .size-pills button {
    padding: 5px 14px;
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

  .size-pills button:hover {
    color: var(--color-foreground);
  }

  .size-pills button.active {
    background: color-mix(in oklch, var(--color-accent) 20%, transparent);
    color: var(--color-foreground);
    font-weight: 600;
  }

  .preview {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
  }

  .preview-card {
    position: relative;
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 12px;
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    transition: all var(--dur-base) var(--ease-spring);
  }

  .preview-card.large {
    width: 64px;
    height: 64px;
    border-radius: 16px;
  }

  .preview-ring {
    position: absolute;
    inset: 5px;
    border-radius: 50%;
    border: 1.5px solid color-mix(in oklch, var(--color-accent) 55%, transparent);
  }

  .preview-time {
    font-family: var(--font-mono);
    font-size: 0.6rem;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground);
  }

  .preview-card.large .preview-time {
    font-size: 0.68rem;
  }

  .preview-caption {
    font-size: 0.7rem;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.6;
  }

  @media (max-width: 620px) {
    .row {
      flex-direction: column;
      align-items: flex-start;
      gap: 8px;
    }
  }
</style>
