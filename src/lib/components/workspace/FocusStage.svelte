<script lang="ts">
  import * as m from '$paraglide/messages.js';
  import Tooltip from '$lib/components/Tooltip.svelte';
  import Icon from '$lib/components/workspace/Icon.svelte';
  import { formatClock } from '$lib/stores/timer';
  import { settings } from '$lib/stores/settings';
  import { setSetting } from '$lib/ipc';
  import type { RoundType } from '$lib/types';

  interface Props {
    title: string;
    path: string;
    round: RoundType;
    elapsed: number;
    total: number;
    running: boolean;
    paused: boolean;
    disabled: boolean;
    renameActive: boolean;
    workPips: { total: number; current: number } | null;
    sessionCount: number;
    /** Overrides the Start label (e.g. "New session & start" when idle without a session). */
    primaryLabelOverride?: string;
    /** Current work round counts up instead of down. */
    countUp?: boolean;
    /** Disable the finish-round action while no round is active. */
    finishDisabled?: boolean;
    /** The configured auto-cycle has finished; next round needs a manual start. */
    cyclePaused?: boolean;
    onPlay: () => void;
    onFinish: () => void;
    onSkip: () => void;
    onRenameActive: () => void;
  }

  let {
    title,
    path,
    round,
    elapsed,
    total,
    running,
    paused,
    disabled,
    renameActive,
    workPips,
    sessionCount,
    primaryLabelOverride,
    countUp = false,
    finishDisabled = false,
    cyclePaused = false,
    onPlay,
    onFinish,
    onSkip,
    onRenameActive,
  }: Props = $props();

  const effects = ['fold', 'roll', 'turn'] as const;
  type Effect = typeof effects[number];
  let effect = $state<Effect>('fold');
  import { onMount } from 'svelte';
  onMount(() => {
    const saved = localStorage.getItem('clock-effect') as Effect;
    if (effects.includes(saved)) effect = saved;
  });
  function choose(value: Effect) {
    effect = value;
    localStorage.setItem('clock-effect', value);
  }

  function pageTurn(_node: HTMLElement, style: Effect, exiting: boolean) {
    const direction = exiting ? -1 : 1;
    return {
      duration: matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 360,
      css: (t: number) => {
        const offset = direction * (1 - t);
        const transform = style === 'roll' ? `translateY(${offset * 100}%)`
          : style === 'fold' ? `rotateX(${offset * -90}deg)` : `rotateY(${offset * 90}deg)`;
        return `transform:${transform};opacity:${t};`;
      },
    };
  }
  const enterDigit = (node: HTMLElement, style: Effect) => pageTurn(node, style, false);
  const exitDigit = (node: HTMLElement, style: Effect) => pageTurn(node, style, true);

  const roundColor = $derived(
    round === 'work'
      ? 'var(--color-focus-round)'
      : round === 'short-break'
        ? 'var(--color-short-round)'
        : 'var(--color-long-round)'
  );
  const roundLabel = $derived(
    round === 'work'
      ? m.round_label_work()
      : round === 'short-break'
        ? m.round_label_short_break()
        : m.round_label_long_break()
  );
  const remaining = $derived(countUp ? elapsed : Math.max(0, total - elapsed));
  const clock = $derived(formatClock(remaining));
  const progress = $derived(
    countUp
      ? (elapsed % 3600) / 3600
      : total > 0
        ? Math.min(1, elapsed / total)
        : 0
  );
  const primaryLabel = $derived(
    primaryLabelOverride ??
      (running ? m.focus_pause() : paused ? m.focus_resume() : m.focus_start())
  );

  // Quick edit of the work-round duration from the main screen.
  let editingDuration = $state(false);
  let durationDraft = $state<string | number>('');
  const workMinutes = $derived(Math.round($settings.time_work_secs / 60));

  function toggleDurationEditor() {
    if (editingDuration) {
      editingDuration = false;
      return;
    }
    durationDraft = String(workMinutes);
    editingDuration = true;
  }

  async function applyDuration() {
    const minutes = Number.parseFloat(String(durationDraft).replace(',', '.'));
    if (!Number.isFinite(minutes)) {
      durationDraft = String(workMinutes);
      return;
    }
    const secs = Math.max(60, Math.min(5400, Math.round(minutes) * 60));
    const updated = await setSetting('time_work_secs', String(secs));
    settings.set(updated);
    editingDuration = false;
  }
</script>

<section
  class="stage"
  class:is-running={running}
  class:is-paused={paused}
  class:idle={!running && !paused}
  class:large={$settings.timer_size === 'large'}
  style:--round-color={roundColor}
>
  <header class="stage-head">
    <p class="crumb">
      <Icon name="folder" size={12} />
      <span class="crumb-text" title={path}>{path}</span>
    </p>
    <h1 {title}>{title}</h1>
    <div class="meta-row">
      <span class="round-pill">
        <span class="round-dot" aria-hidden="true"></span>
        {roundLabel}
        {#if countUp}
          <span class="count-up-badge">{m.focus_countup()}</span>
        {/if}
      </span>
      {#if renameActive}
        <Tooltip text={m.focus_edit()}>
          <button type="button" class="rename-btn" onclick={() => onRenameActive()}>
            <Icon name="pencil" size={11} />
            <span>{m.focus_rename()}</span>
          </button>
        </Tooltip>
      {/if}
    </div>
  </header>

  <div class="clock" class:running class:paused>
    <div class="clock-glow" aria-hidden="true"></div>
    <svg class="clock-ring" viewBox="0 0 320 320" aria-hidden="true">
      <circle class="ring-track" cx="160" cy="160" r="150" />
      <circle
        class="ring-value"
        cx="160"
        cy="160"
        r="150"
        stroke-dasharray="942.478"
        stroke-dashoffset={942.478 * (1 - progress)}
      />
    </svg>
    <div class="clock-center">
      <div
        class="face"
        class:wide={clock.length > 5}
        data-effect={effect}
        role="timer"
        aria-label={clock}
      >
        {#each clock.split('') as digit, index (index)}
          {#if digit === ':'}<span class="colon" aria-hidden="true">:</span>
          {:else}<span class="tile" aria-hidden="true"
              >{#key effect + digit}<span class="leaf" in:enterDigit={effect} out:exitDigit={effect}
                >{digit}</span
              >{/key}</span
            >{/if}
        {/each}
      </div>
    </div>
  </div>

  <div class="clock-tools">
    <div class="effect-switch" role="group" aria-label="时钟动效">
      {#each effects as value, i (value)}
        <button
          type="button"
          class:active={effect === value}
          aria-pressed={effect === value}
          onclick={() => choose(value)}
        >
          {['折页', '滚页', '侧翻'][i]}
        </button>
      {/each}
    </div>
    <button
      type="button"
      class="duration-trigger"
      class:active={editingDuration}
      title={m.focus_edit_duration()}
      aria-label={m.focus_edit_duration()}
      aria-expanded={editingDuration}
      onclick={toggleDurationEditor}
    >
      <Icon name="clock" size={12} />
      <span>{workMinutes} min</span>
    </button>
  </div>

  {#if editingDuration}
    <div class="duration-panel" role="dialog" aria-label={m.focus_edit_duration()}>
      <div class="duration-head">
        <div class="duration-meta">
          <span class="duration-title">{m.focus_edit_duration()}</span>
          <span class="duration-sub">{m.focus_duration_hint()}</span>
        </div>
        <button
          type="button"
          class="duration-close"
          aria-label={m.focus_cancel()}
          onclick={() => (editingDuration = false)}
        >
          <Icon name="close" size={11} />
        </button>
      </div>

      <div class="duration-presets" role="group" aria-label={m.focus_edit_duration()}>
        {#each [15, 25, 30, 45, 60, 90] as preset (preset)}
          <button
            type="button"
            class:active={Number(durationDraft) === preset}
            aria-pressed={Number(durationDraft) === preset}
            onclick={() => (durationDraft = preset)}
          >
            {preset}
          </button>
        {/each}
      </div>

      <div class="duration-custom">
        <button
          type="button"
          class="duration-step"
          aria-label="−5"
          onclick={() => {
            const current = Number(durationDraft);
            durationDraft = Math.max(1, (Number.isFinite(current) ? current : workMinutes) - 5);
          }}
        >
          −
        </button>
        <label class="duration-field">
          <input
            class="duration-input"
            type="number"
            min="1"
            max="90"
            step="1"
            bind:value={durationDraft}
            onkeydown={(event) => {
              if (event.key === 'Enter') void applyDuration();
              if (event.key === 'Escape') editingDuration = false;
            }}
          />
          <span class="duration-unit">{m.focus_duration_min()}</span>
        </label>
        <button
          type="button"
          class="duration-step"
          aria-label="+5"
          onclick={() => {
            const current = Number(durationDraft);
            durationDraft = Math.min(90, (Number.isFinite(current) ? current : workMinutes) + 5);
          }}
        >
          +
        </button>
        <button type="button" class="duration-apply" onclick={() => void applyDuration()}>
          {m.focus_duration_apply()}
        </button>
      </div>

      {#if running || paused}
        <p class="duration-note">{m.focus_duration_active_hint()}</p>
      {/if}
    </div>
  {/if}

  <div class="foot">
    <div class="track">
      {#if workPips}
        {@const pipTotal = workPips.total}
        {@const pipCurrent = workPips.current}
        <span
          class="round-progress"
          role="img"
          aria-label={`${m.round_progress_label({ current: pipCurrent, total: pipTotal })}. ${m.round_progress_hint({ total: pipTotal })}`}
        >
          <span class="round-progress-main">
            <span class="round-progress-text"
              >{m.round_progress_label({ current: pipCurrent, total: pipTotal })}</span
            >
            <span class="round-track" aria-hidden="true">
              {#each Array.from({ length: pipTotal }, (_, index) => index) as slot (slot)}
                <span
                  class="round-seg"
                  class:past={slot < pipCurrent - 1}
                  class:current={slot === pipCurrent - 1}
                ></span>
              {/each}
            </span>
          </span>
          <span class="round-hint" class:cycle-done={cyclePaused}>
            {cyclePaused ? m.timer_cycle_done_hint() : m.round_progress_hint({ total: pipTotal })}
          </span>
        </span>
      {:else}
        <span class="session-count">{m.round_session_label({ n: sessionCount })}</span>
      {/if}
    </div>

    <div class="actions">
      <button
        type="button"
        class="primary"
        class:playing={running}
        {disabled}
        onclick={() => onPlay()}
      >
        <span class="primary-glyphs" aria-hidden="true">
          <span class="glyph play"><Icon name="play" size={17} /></span>
          <span class="glyph pause"><Icon name="pause" size={17} /></span>
        </span>
        <span class="primary-label">{primaryLabel}</span>
      </button>
      <Tooltip text={m.tooltip_finish()}>
        <button
          type="button"
          class="ghost"
          disabled={finishDisabled}
          onclick={() => onFinish()}
        >
          <Icon name="stop" size={13} />
          <span>{round === 'work' ? m.focus_end() : m.focus_end_break()}</span>
        </button>
      </Tooltip>
      <Tooltip text={m.tooltip_skip()}>
        <button
          type="button"
          class="ghost icon-only"
          aria-label={m.tooltip_skip()}
          onclick={() => onSkip()}
        >
          <Icon name="skip" size={14} />
        </button>
      </Tooltip>
    </div>
  </div>
</section>

<style>
  .stage {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: clamp(10px, 2vh, 18px);
    width: 100%;
    max-width: 100%;
    min-width: 0;
    padding: clamp(18px, 2.8vh, 30px) clamp(18px, 4vw, 44px);
    overflow: hidden;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-xl);
    background:
      radial-gradient(
        118% 110% at 50% -16%,
        color-mix(in oklch, var(--round-color) 17%, transparent),
        transparent 62%
      ),
      linear-gradient(180deg, var(--surface-2), var(--surface-1));
    box-shadow:
      var(--shadow-2),
      inset 0 1px 0 color-mix(in oklch, var(--color-foreground) 5%, transparent);
    animation: stage-in var(--dur-slower) var(--ease-out) both;
  }

  .stage-head {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    width: 100%;
    min-width: 0;
    text-align: center;
  }

  .crumb {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    max-width: 100%;
    min-width: 0;
    color: var(--color-foreground-darker);
    font-size: var(--text-xs);
    letter-spacing: 0.01em;
  }

  .crumb :global(svg) {
    opacity: 0.62;
    flex-shrink: 0;
  }

  .crumb-text {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  h1 {
    max-width: 100%;
    margin: 0;
    font-family: var(--font-ui);
    font-size: clamp(1.625rem, 3.4vw, 2.5rem);
    font-weight: 600;
    line-height: 1.16;
    letter-spacing: -0.022em;
    overflow-wrap: anywhere;
    text-wrap: balance;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }

  .meta-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 24px;
  }

  .round-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px 3px 8px;
    border: 1px solid color-mix(in oklch, var(--round-color) 32%, transparent);
    border-radius: var(--radius-pill);
    background: color-mix(in oklch, var(--round-color) 13%, transparent);
    color: color-mix(in oklch, var(--color-foreground) 88%, var(--round-color));
    font-size: var(--text-2xs);
    font-weight: 600;
    letter-spacing: 0.045em;
    text-transform: uppercase;
    white-space: nowrap;
    transition:
      border-color var(--dur-base) var(--ease-out),
      background-color var(--dur-base) var(--ease-out);
  }

  .round-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--round-color);
    box-shadow: 0 0 8px color-mix(in oklch, var(--round-color) 70%, transparent);
  }

  .rename-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 9px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: var(--text-2xs);
    letter-spacing: 0.02em;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .rename-btn:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-2);
  }

  /* --- Clock ------------------------------------------------------------- */

  .clock {
    position: relative;
    display: grid;
    place-items: center;
    width: clamp(170px, min(30vh, 62vw), 276px);
    aspect-ratio: 1;
    margin: 2px auto 0;
    container-type: inline-size;
    flex-shrink: 0;
  }

  /* Large timer style (Settings → Appearance → Timer). The clock becomes the
     dominant element of the card while keeping the same interaction model. */
  .stage.large .clock {
    width: clamp(210px, min(42vh, 56vw), 420px);
    margin-top: clamp(4px, 1.4vh, 16px);
  }

  .stage.large {
    gap: clamp(12px, 2.4vh, 24px);
    padding: clamp(22px, 3.4vh, 40px) clamp(22px, 4.6vw, 56px);
  }

  .stage.large h1 {
    font-size: clamp(1.9rem, 3.8vw, 3rem);
  }

  .clock-glow {
    position: absolute;
    inset: 9%;
    border-radius: 50%;
    pointer-events: none;
    background: radial-gradient(
      circle at 50% 38%,
      color-mix(in oklch, var(--round-color) 22%, transparent),
      transparent 68%
    );
    opacity: 0.55;
  }

  .clock.running .clock-glow {
    animation: halo-breathe 4.5s var(--ease-out) infinite;
  }

  .clock-ring {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
    overflow: visible;
  }

  .ring-track {
    fill: none;
    stroke: color-mix(in oklch, var(--color-foreground) 10%, transparent);
    stroke-width: 5;
  }

  .ring-value {
    fill: none;
    stroke: var(--round-color);
    stroke-width: 5;
    stroke-linecap: round;
    transition: stroke-dashoffset 500ms cubic-bezier(0.22, 1, 0.36, 1);
    filter: drop-shadow(0 0 6px color-mix(in oklch, var(--round-color) 45%, transparent));
  }

  .clock.paused .ring-value {
    opacity: 0.55;
  }

  .clock-center {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
  }

  .face {
    display: flex;
    align-items: center;
    gap: 0.035em;
    font: 500 min(25cqw, 4.55rem) / 1 var(--font-ui);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.035em;
    text-shadow: 0 1px 2px color-mix(in oklch, black 20%, transparent);
  }

  .face.wide {
    font-size: min(18.5cqw, 3.35rem);
  }

  .stage.large .face {
    font-size: min(25cqw, 6.6rem);
  }

  .stage.large .face.wide {
    font-size: min(18.5cqw, 4.6rem);
  }

  .colon {
    font-size: 0.6em;
    color: var(--color-foreground-darker);
    transform: translateY(-0.04em);
  }

  .is-running .colon {
    animation: colon-pulse 2s var(--ease-out) infinite;
  }

  .tile {
    display: grid;
    place-items: center;
    width: 0.66em;
    height: 1.04em;
    perspective: 420px;
    position: relative;
    overflow: hidden;
    border-radius: 0.12em;
    background: linear-gradient(
      180deg,
      color-mix(in oklch, var(--color-foreground) 7%, transparent),
      color-mix(in oklch, var(--color-foreground) 2%, transparent)
    );
    box-shadow: inset 0 1px 0 color-mix(in oklch, var(--color-foreground) 9%, transparent);
  }

  .leaf {
    display: block;
    grid-area: 1/1;
    backface-visibility: hidden;
  }

  [data-effect='fold'] .tile::after {
    content: '';
    position: absolute;
    inset: 50% 0 auto;
    border-top: 1px solid color-mix(in oklch, var(--color-foreground) 8%, transparent);
  }

  .clock-tools {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
    width: 100%;
  }

  .duration-trigger {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: transparent;
    color: color-mix(in oklch, var(--color-foreground-darker) 85%, transparent);
    font-size: var(--text-2xs);
    letter-spacing: 0.03em;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .duration-trigger:hover,
  .duration-trigger.active {
    color: var(--color-foreground);
    background: var(--surface-inset);
    border-color: var(--stroke-2);
  }

  .duration-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: min(100%, 336px);
    padding: 14px;
    border: 1px solid var(--stroke-2);
    border-radius: var(--radius-lg);
    background: color-mix(in oklch, var(--color-background-light) 84%, transparent);
    backdrop-filter: blur(22px) saturate(1.5);
    box-shadow:
      inset 0 1px 0 color-mix(in oklch, white 10%, transparent),
      0 18px 44px -18px color-mix(in oklch, black 50%, transparent);
    animation: surface-in var(--dur-base) var(--ease-out) both;
  }

  .duration-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }

  .duration-meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .duration-title {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--color-foreground);
  }

  .duration-sub {
    font-size: 0.68rem;
    line-height: 1.35;
    color: var(--color-foreground-darker);
  }

  .duration-close {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    flex-shrink: 0;
    padding: 0;
    border: 1px solid var(--stroke-1);
    border-radius: 7px;
    background: transparent;
    color: var(--color-foreground-darker);
    cursor: pointer;
  }

  .duration-close:hover {
    background: var(--color-hover);
    color: var(--color-foreground);
  }

  .duration-presets {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 5px;
  }

  .duration-presets button {
    padding: 6px 0;
    border: 1px solid var(--stroke-1);
    border-radius: 9px;
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: 0.72rem;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .duration-presets button:hover {
    color: var(--color-foreground);
    border-color: var(--stroke-2);
  }

  .duration-presets button.active {
    border-color: color-mix(in oklch, var(--round-color) 65%, transparent);
    background: color-mix(in oklch, var(--round-color) 20%, transparent);
    color: var(--color-foreground);
    font-weight: 600;
  }

  .duration-custom {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .duration-step {
    display: grid;
    place-items: center;
    width: 28px;
    height: 30px;
    flex-shrink: 0;
    padding: 0;
    border: 1px solid var(--stroke-1);
    border-radius: 8px;
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: 0.95rem;
    line-height: 1;
    cursor: pointer;
  }

  .duration-step:hover {
    color: var(--color-foreground);
    border-color: var(--stroke-3);
  }

  .duration-field {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 4px;
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--stroke-1);
    border-radius: 8px;
    background: var(--surface-inset);
  }

  .duration-input {
    width: 54px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-foreground);
    font: 600 1.05rem/1 var(--font-ui);
    font-variant-numeric: tabular-nums;
    text-align: center;
    outline: none;
    appearance: textfield;
    -moz-appearance: textfield;
  }

  .duration-input::-webkit-inner-spin-button,
  .duration-input::-webkit-outer-spin-button {
    appearance: none;
    margin: 0;
  }

  .duration-input:focus {
    color: var(--color-accent);
  }

  .duration-unit {
    font-size: var(--text-2xs);
    color: var(--color-foreground-darker);
  }

  .duration-apply {
    flex-shrink: 0;
    height: 30px;
    padding: 0 14px;
    border: 1px solid color-mix(in oklch, var(--round-color) 65%, transparent);
    border-radius: var(--radius-pill);
    background: linear-gradient(
      180deg,
      color-mix(in oklch, var(--round-color) 88%, white 12%),
      color-mix(in oklch, var(--round-color) 82%, black 12%)
    );
    color: var(--color-background);
    font-size: var(--text-2xs);
    font-weight: 650;
    cursor: pointer;
    box-shadow: 0 6px 16px -8px color-mix(in oklch, var(--round-color) 65%, transparent);
  }

  .duration-apply:hover {
    filter: brightness(1.05);
  }

  .duration-note {
    font-size: 0.625rem;
    text-align: center;
    color: color-mix(in oklch, var(--color-foreground-darker) 78%, transparent);
  }

  @media (max-width: 640px) {
    .stage {
      gap: 10px;
      padding: 14px clamp(12px, 3vw, 20px);
    }

    .stage.large {
      gap: 10px;
      padding: 16px 14px;
    }

    .stage.large .clock {
      width: clamp(190px, 58vw, 310px);
    }
  }

  @media (max-height: 700px) {
    .stage.large {
      gap: 10px;
      padding: 16px clamp(16px, 4vw, 30px);
    }

    .stage.large .clock {
      width: clamp(180px, 34vh, 300px);
    }

    .stage.large h1 {
      font-size: clamp(1.5rem, 3vw, 2.2rem);
    }
  }

  @media (max-height: 620px) {
    .stage.large .clock {
      width: clamp(150px, 26vh, 230px);
    }
  }

  .effect-switch {
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    border-radius: var(--radius-pill);
    background: color-mix(in oklch, var(--color-foreground) 5%, transparent);
  }

  .effect-switch button {
    padding: 4px 11px;
    border: none;
    border-radius: var(--radius-pill);
    background: none;
    color: color-mix(in oklch, var(--color-foreground-darker) 80%, transparent);
    font-size: var(--text-2xs);
    letter-spacing: 0.04em;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .effect-switch button:hover {
    color: var(--color-foreground-darker);
  }

  .effect-switch button.active {
    background: color-mix(in oklch, var(--color-foreground) 9%, transparent);
    color: var(--color-foreground);
  }

  @keyframes colon-pulse {
    0%,
    100% {
      opacity: 0.55;
    }
    50% {
      opacity: 1;
    }
  }

  /* --- Pips + actions ------------------------------------------------------ */

  .foot {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: clamp(8px, 1.5vh, 14px);
    width: 100%;
  }

  .track {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 14px;
    color: var(--color-foreground-darker);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }

  .round-progress {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    padding: 3px 4px;
    white-space: nowrap;
  }

  .round-progress-main {
    display: inline-flex;
    align-items: center;
    gap: 9px;
  }

  .round-progress-text {
    font-size: var(--text-2xs);
    font-weight: 500;
    letter-spacing: 0.02em;
    color: var(--color-foreground-darker);
    font-variant-numeric: tabular-nums;
  }

  .round-hint {
    font-size: 0.6rem;
    letter-spacing: 0.01em;
    color: color-mix(in oklch, var(--color-foreground-darker) 62%, transparent);
  }

  .round-hint.cycle-done {
    color: var(--color-accent);
    font-weight: 600;
  }

  .round-track {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }

  .round-seg {
    width: 16px;
    height: 3px;
    border-radius: 2px;
    background: var(--stroke-2);
    box-shadow: inset 0 0 0 1px var(--stroke-1);
    transition:
      background-color var(--dur-base) var(--ease-out),
      box-shadow var(--dur-base) var(--ease-out);
  }

  .round-seg.past {
    background: color-mix(in oklch, var(--round-color) 48%, transparent);
  }

  .round-seg.current {
    background: var(--round-color);
    box-shadow:
      0 0 0 1px color-mix(in oklch, var(--round-color) 30%, transparent),
      0 0 8px color-mix(in oklch, var(--round-color) 45%, transparent);
  }

  .session-count {
    padding: 2px 9px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
    font-size: var(--text-2xs);
    letter-spacing: 0.03em;
    white-space: nowrap;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 10px;
    max-width: 100%;
  }

  .primary {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 9px;
    min-height: 46px;
    padding: 12px 28px 12px 24px;
    border: 1px solid color-mix(in oklch, var(--round-color) 72%, transparent);
    border-radius: var(--radius-pill);
    background: linear-gradient(
      180deg,
      color-mix(in oklch, var(--round-color) 92%, white 8%),
      color-mix(in oklch, var(--round-color) 84%, black 12%)
    );
    color: var(--color-background);
    font-size: var(--text-lg);
    font-weight: 650;
    letter-spacing: 0.01em;
    cursor: pointer;
    box-shadow:
      0 1px 1px color-mix(in oklch, black 20%, transparent),
      0 12px 28px -8px color-mix(in oklch, var(--round-color) 55%, transparent),
      inset 0 1px 0 color-mix(in oklch, white 26%, transparent);
    transition:
      transform var(--dur-quick) var(--ease-out),
      box-shadow var(--dur-base) var(--ease-out),
      filter var(--dur-quick) var(--ease-out);
  }

  .primary:hover:not(:disabled) {
    transform: translateY(-1px);
    filter: brightness(1.05);
    box-shadow:
      0 1px 1px color-mix(in oklch, black 12%, transparent),
      0 14px 30px color-mix(in oklch, var(--round-color) 32%, transparent),
      inset 0 1px 0 color-mix(in oklch, var(--color-foreground) 14%, transparent);
  }

  .primary:active:not(:disabled) {
    transform: scale(0.97);
  }

  .primary:disabled {
    opacity: 0.45;
    cursor: default;
    box-shadow: none;
  }

  .primary-glyphs {
    position: relative;
    display: inline-block;
    width: 17px;
    height: 17px;
    flex-shrink: 0;
  }

  .glyph {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    transition:
      opacity var(--dur-quick) var(--ease-out),
      transform var(--dur-base) var(--ease-spring);
  }

  .glyph.pause {
    opacity: 0;
    transform: scale(0.55);
  }

  .primary.playing .glyph.play {
    opacity: 0;
    transform: scale(0.55);
  }

  .primary.playing .glyph.pause {
    opacity: 1;
    transform: scale(1);
  }

  .primary-label {
    white-space: nowrap;
  }

  .count-up-badge {
    margin-left: 2px;
    padding: 1px 6px;
    border-radius: var(--radius-pill);
    background: color-mix(in oklch, var(--round-color) 22%, transparent);
    color: color-mix(in oklch, var(--color-foreground) 92%, var(--round-color));
    font-size: 0.58rem;
    font-weight: 650;
    letter-spacing: 0.04em;
  }

  .ghost:disabled {
    opacity: 0.4;
    cursor: not-allowed;
    transform: none;
  }

  .ghost:disabled:hover {
    color: var(--color-foreground-darker);
    background: var(--surface-inset);
    border-color: var(--stroke-1);
    transform: none;
    box-shadow: none;
  }

  .ghost {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 38px;
    padding: 8px 16px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: var(--text-sm);
    font-weight: 500;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out),
      box-shadow var(--dur-quick) var(--ease-out);
  }

  .ghost:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-2);
    transform: translateY(-1px);
    box-shadow: var(--shadow-1);
  }

  .ghost:active {
    transform: scale(0.97);
  }

  .ghost.icon-only {
    width: 38px;
    padding: 8px;
    justify-content: center;
  }

  @keyframes stage-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.995);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @keyframes digit-tick {
    from {
      opacity: 0;
      transform: translateY(0.16em);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @keyframes halo-breathe {
    0%,
    100% {
      opacity: 0.52;
      transform: scale(1);
    }
    50% {
      opacity: 0.74;
      transform: scale(1.035);
    }
  }

  @media (max-height: 620px) {
    .clock {
      width: clamp(160px, 26vh, 236px);
    }
  }

  @media (max-height: 460px) {
    .stage {
      gap: 8px;
      padding-block: 14px;
    }

    .clock {
      width: 150px;
    }

    .primary {
      min-height: 40px;
      padding-block: 9px;
    }
  }

  @media (max-width: 340px) {
    .primary {
      padding-inline: 18px;
    }

    .ghost {
      padding-inline: 12px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .stage,




    .glyph,
    .primary.playing .glyph.play,
    .primary.playing .glyph.pause {
      transition: none;
    }
  }
</style>
