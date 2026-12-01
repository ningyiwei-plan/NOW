<script lang="ts">
  import '../../app.css';
  import { onMount, tick } from 'svelte';
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { getSettings, getThemes, timerToggle } from '$lib/ipc';
  import { overlayState, setOverlayHover, showMain, type OverlayMode } from '$lib/ipc/focus';
  import { setLocale } from '$lib/locale.svelte.js';
  import { settings } from '$lib/stores/settings';
  import { applyTheme } from '$lib/stores/theme';
  import { applyTypography, overlayIconAssetUrl } from '$lib/appearance';
  import OverlayGlyph from '$lib/components/OverlayGlyph.svelte';
  import { resolveThemeName } from '$lib/utils/theme';
  import { connectTimer, formatClock } from '$lib/stores/timer';
  import type { Settings, TimerState } from '$lib/types';
  import * as m from '$paraglide/messages.js';

  let snapshot = $state<TimerState | null>(null);
  let busy = $state(false);
  let error = $state('');
  let ready = $state(false);
  let hovering = $state(false);
  let pointer: { x: number; y: number } | null = null;
  let hoverToken = 0;
  /** Docked mode, mirrored from the native window controller. */
  let mode = $state<OverlayMode>({ docked: false, edge: null, expanded: true });
  /** Custom leading-icon asset URL, loaded only when the user picked one. */
  let customIconUrl = $state<string | null>(null);
  let iconKey = '';
  /** Edge flash after a countdown ends (completed round, not a skip). */
  let flashing = $state(false);
  let flashTimeout: ReturnType<typeof setTimeout> | undefined;

  /** Restart the flash animation even if a previous pulse is still running. */
  async function flashRound() {
    if (flashTimeout) clearTimeout(flashTimeout);
    flashing = false;
    await tick();
    flashing = true;
    flashTimeout = setTimeout(() => {
      flashing = false;
      flashTimeout = undefined;
    }, 2600);
  }

  $effect(() => {
    const key = $settings.overlay_icon_image;
    if (key === iconKey) return;
    iconKey = key;
    if (!key) {
      customIconUrl = null;
      return;
    }
    void overlayIconAssetUrl()
      .then((url) => {
        if ($settings.overlay_icon_image === key) customIconUrl = url;
      })
      .catch(() => {
        customIconUrl = null;
      });
  });

  const effectiveIcon = $derived(
    $settings.overlay_icon === 'custom' && !customIconUrl ? 'meter' : $settings.overlay_icon
  );

  const remaining = $derived(
    snapshot
      ? snapshot.count_up
        ? snapshot.elapsed_secs
        : Math.max(0, snapshot.total_secs - snapshot.elapsed_secs)
      : 0
  );
  const time = $derived(snapshot ? formatClock(remaining) : '–:––');
  const progress = $derived(
    snapshot
      ? snapshot.count_up
        ? (snapshot.elapsed_secs % 3600) / 3600
        : snapshot.total_secs > 0
          ? Math.min(1, Math.max(0, snapshot.elapsed_secs / snapshot.total_secs))
          : 0
      : 0
  );
  /** Controls stay visible while floating; a docked pill only shows them on hover. */
  const showControls = $derived(ready && (!mode.docked || hovering));
  const roundColor = $derived(
    !snapshot || snapshot.round_type === 'work'
      ? 'var(--color-focus-round)'
      : snapshot.round_type === 'short-break'
        ? 'var(--color-short-round)'
        : 'var(--color-long-round)'
  );
  const action = $derived(
    snapshot?.is_running
      ? m.focus_pause()
      : snapshot?.is_paused
        ? m.focus_resume()
        : m.focus_start()
  );

  function sleep(ms: number) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  async function run(operation: () => Promise<unknown>) {
    error = '';
    try {
      await operation();
    } catch (reason) {
      error = String(reason);
    }
  }

  function close() {
    return run(() => getCurrentWebviewWindow().close());
  }

  async function toggle() {
    if (!snapshot || busy) return;
    busy = true;
    await run(timerToggle);
    busy = false;
  }

  async function pointerEnter() {
    if (!mode.docked) {
      hovering = true;
      return;
    }
    const token = ++hoverToken;
    try {
      const next = await setOverlayHover(true);
      if (token !== hoverToken) return;
      mode = next;
      hovering = true;
    } catch (reason) {
      error = String(reason);
    }
  }

  async function pointerLeave() {
    if (!mode.docked) return;
    const token = ++hoverToken;
    // Let the buttons fade out before the native window shrinks.
    hovering = false;
    await sleep(matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 240);
    if (token !== hoverToken) return;
    try {
      const next = await setOverlayHover(false);
      if (token !== hoverToken) return;
      mode = next;
    } catch (reason) {
      error = String(reason);
    }
  }

  function applyMode(next: OverlayMode) {
    mode = next;
    if (next.docked && !next.expanded) {
      // Snapped while hovered (e.g. right after a drag): collapse cleanly.
      hovering = false;
    }
    if (!next.docked) hovering = true;
  }

  onMount(() => {
    let disposed = false;
    const cleanups: UnlistenFn[] = [];
    const media = window.matchMedia('(prefers-color-scheme: dark)');

    async function syncTheme() {
      try {
        const allThemes = await getThemes();
        const current =
          allThemes.find((theme) => theme.name === resolveThemeName($settings, media.matches)) ??
          allThemes[0];
        if (current && !disposed) applyTheme(current);
      } catch (reason) {
        if (!disposed) error = String(reason);
      }
    }

    void (async () => {
      try {
        const initial = await getSettings();
        settings.set(initial);
        setLocale(initial.language);
        applyTypography(initial);
        await syncTheme();
        const [overlay] = await Promise.all([overlayState()]);
        if (!disposed) applyMode(overlay);
      } catch (reason) {
        error = String(reason);
      } finally {
        if (!disposed) ready = true;
      }
    })();

    const timer = connectTimer(
      (next) => {
        snapshot = next;
      },
      (reason) => {
        error = String(reason);
      }
    );

    void listen<OverlayMode>('focus-overlay:mode', ({ payload }) => {
      if (!disposed) applyMode(payload);
    })
      .then((unlisten) => cleanups.push(unlisten))
      .catch((reason) => (error = String(reason)));

    void listen<Settings>('settings:changed', (event) => {
      if (disposed) return;
      const updated = event.payload;
      const previous = {
        light: $settings.theme_light,
        dark: $settings.theme_dark,
        mode: $settings.theme_mode,
      };
      settings.set(updated);
      // The floating timer follows the UI font/size (but never the wallpaper).
      applyTypography(updated);
      if (
        updated.theme_light !== previous.light ||
        updated.theme_dark !== previous.dark ||
        updated.theme_mode !== previous.mode
      ) {
        void syncTheme();
      }
    })
      .then((unlisten) => cleanups.push(unlisten))
      .catch(() => {});

    void listen('themes:changed', () => {
      if (!disposed) void syncTheme();
    })
      .then((unlisten) => cleanups.push(unlisten))
      .catch(() => {});

    // The countdown just ended: flash the edge so the floating timer draws the
    // eye even when the sound is muted or the desktop notification is missed.
    void listen<{ skipped: boolean; round_type: string }>('timer:round-complete', ({ payload }) => {
      if (disposed || payload.skipped) return;
      void flashRound();
    })
      .then((unlisten) => cleanups.push(unlisten))
      .catch(() => {});

    const refresh = () => {
      if (!document.hidden) timer.refresh();
    };
    document.addEventListener('visibilitychange', refresh);

    return () => {
      disposed = true;
      document.removeEventListener('visibilitychange', refresh);
      timer.close();
      if (flashTimeout) clearTimeout(flashTimeout);
      for (const unlisten of cleanups) unlisten();
    };
  });
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === 'Escape') void close();
  }}
/>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="shell"
  class:docked={mode.docked}
  class:right={mode.edge?.includes("right")}
  onpointerenter={pointerEnter}
  onpointerleave={pointerLeave}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="pill"
    class:compact={!showControls}
    class:flash={flashing}
    style:--round={roundColor}
    style:border-width={`${$settings.overlay_border_width}px`}
    style:--glyph-size={`${$settings.overlay_icon_size}px`}
    style:--chip-pad={`${$settings.overlay_icon_padding}px`}
    onpointerdown={(event) => {
      if (event.button === 0 && (event.target as HTMLElement).closest('.time')) {
        pointer = { x: event.clientX, y: event.clientY };
      }
    }}
    onpointermove={(event) => {
      if (
        pointer &&
        event.buttons & 1 &&
        Math.hypot(event.clientX - pointer.x, event.clientY - pointer.y) > 4
      ) {
        pointer = null;
        hovering = false;
        void run(() => getCurrentWebviewWindow().startDragging());
      }
    }}
    onpointerup={() => (pointer = null)}
    onpointercancel={() => (pointer = null)}
  >
    <div
      class="time"
      role="presentation"
      title={m.focus_float_drag()}
      ondblclick={() => run(showMain)}
    >
      {#if effectiveIcon !== 'none'}
        <span class="glyph-chip">
          <OverlayGlyph
            name={effectiveIcon}
            imageUrl={customIconUrl}
            running={snapshot?.is_running}
            size={$settings.overlay_icon_size}
          />
        </span>
      {/if}
      <span class="readout"><small>{snapshot?.is_paused ? m.focus_current_paused_short() : snapshot?.round_type === 'short-break' ? m.round_label_short_break() : snapshot?.round_type === 'long-break' ? m.round_label_long_break() : m.round_label_work()}</small>
      <span class="digits">{time}</span></span>
    </div>

    <div class="controls" inert={!showControls}>
        <button
          class="transport"
          aria-label={action}
          title={action}
          disabled={!snapshot || busy}
          onclick={toggle}
        >
          {#key snapshot?.is_running}
            <svg class="symbol" viewBox="0 0 16 16" aria-hidden="true">
              {#if snapshot?.is_running}<path
                  d="M5 4.5v7m6-7v7"
                  stroke="currentColor"
                  stroke-width="2"
                  stroke-linecap="round"
                />
              {:else}<path
                  d="M5.4 3.9a.7.7 0 0 0-1.1.6v7a.7.7 0 0 0 1.1.6l6-3.5a.7.7 0 0 0 0-1.2Z"
                  fill="currentColor"
                />{/if}
            </svg>
          {/key}
        </button>
        <button
          aria-label={m.focus_float_open()}
          title={m.focus_float_open()}
          onclick={() => run(showMain)}
        >
          <svg
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            stroke-width="1.3"
            aria-hidden="true"
          >
            <rect x="2.7" y="3.4" width="10.6" height="9.2" rx="1.8" /><path d="M3 6h10" />
          </svg>
        </button>
        <button
          class="close"
          aria-label={m.focus_float_close()}
          title={m.focus_float_close()}
          onclick={close}
        >
          <svg
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            stroke-width="1.3"
            stroke-linecap="round"
            aria-hidden="true"
          >
            <path d="m5 5 6 6m0-6-6 6" />
          </svg>
        </button>
      </div>

    <span class="progress" aria-hidden="true">
      <span class="progress-fill" style:width={`${progress * 100}%`}></span>
    </span>

    {#if error}<span class="error" role="alert" title={error}>!</span>{/if}
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    color-scheme: light dark;
    background: transparent !important;
    overflow: hidden;
  }
  .shell {
    width: 100vw;
    height: 100vh;
    padding: 10px;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .pill {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2px;
    width: 100%;
    height: 100%;
    padding: 0 4px 0 8px;
    border-radius: 999px;
    border: 1px solid color-mix(in oklch, var(--color-foreground) 12%, transparent);
    background:
      linear-gradient(
        180deg,
        color-mix(in oklch, var(--color-foreground) 6%, transparent),
        transparent 55%
      ),
      color-mix(in oklch, var(--color-background-light) 72%, var(--color-background));
    box-shadow:
      0 1px 1px color-mix(in oklch, black 22%, transparent),
      0 8px 20px color-mix(in oklch, black 24%, transparent),
      inset 0 1px 0 color-mix(in oklch, var(--color-foreground) 8%, transparent);

    transition: background-color var(--dur-base) var(--ease-out);
  }
  .pill.compact {
    padding-inline: 6px;
    justify-content: center;
  }
  .time {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-width: 0;
    flex: 1;
    height: 100%;
    cursor: grab;
    padding-inline: 4px;
  }
  .time:active {
    cursor: grabbing;
  }
  .digits {
    font: 550 15px var(--font-ui);
    font-variant-numeric: tabular-nums lining-nums;
    letter-spacing: 0.015em;
    white-space: nowrap;
    color: var(--color-foreground);
  }
  .controls {
    display: flex;
    align-items: center;
    gap: 2px;
    padding-inline: 2px;
    animation: controls-in 120ms ease-out both;
  }
  button {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: color-mix(in oklch, var(--color-foreground) 68%, transparent);
    cursor: pointer;
    transition:
      background-color var(--dur-quick) var(--ease-out),
      color var(--dur-quick) var(--ease-out),
      scale var(--dur-quick) var(--ease-out);
  }
  button:hover {
    background: color-mix(in oklch, var(--color-foreground) 10%, transparent);
    color: var(--color-foreground);
  }
  button:enabled:active {
    scale: 0.92;
  }
  .transport {
    background: color-mix(in oklch, var(--round) 16%, transparent);
    color: color-mix(in oklch, var(--round) 80%, var(--color-foreground));
  }
  .transport:hover {
    background: color-mix(in oklch, var(--round) 26%, transparent);
    color: color-mix(in oklch, var(--round) 92%, var(--color-foreground));
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid color-mix(in oklch, var(--round) 70%, transparent);
    outline-offset: 1px;
  }
  .close:hover {
    background: color-mix(in oklch, var(--color-focus-round) 18%, transparent);
    color: color-mix(in oklch, var(--color-focus-round) 88%, var(--color-foreground));
  }
  svg {
    width: 14px;
    height: 14px;
  }
  .symbol {
    animation: symbol-in var(--dur-quick) var(--ease-out) both;
  }
  .progress {
    position: absolute;
    inset: auto 14px 3px 14px;
    height: 2px;
    border-radius: 2px;
    background: color-mix(in oklch, var(--color-foreground) 9%, transparent);
    overflow: hidden;
  }
  .progress-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--round);
    opacity: 0.7;
    transition: width 700ms linear;
  }
  .error {
    position: absolute;
    top: 1px;
    left: 6px;
    color: color-mix(in oklch, var(--color-focus-round) 70%, white);
    font: 700 9px var(--font-ui);
  }
  @keyframes pill-in {
    from {
      opacity: 0;
      transform: scale(0.92) translateY(3px);
    }
    to {
      opacity: 1;
      transform: scale(1) translateY(0);
    }
  }
  @keyframes controls-in {
    from {
      opacity: 0;
      transform: translateX(6px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translateX(0) scale(1);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .pill,
    .controls,
    .symbol {
      animation: none;
    }
    .progress-fill {
      transition: none;
    }
  }
  .shell {justify-content:flex-start}
  .shell.right {justify-content:flex-end}
  .pill,.pill.compact {box-sizing:border-box;flex:none;width:244px;max-width:100%;height:56px;padding:0 9px;overflow:hidden;justify-content:flex-start;gap:8px;border-radius:15px;background:linear-gradient(120deg,var(--color-background-light),color-mix(in srgb,var(--round) 11%,var(--color-background-light)));box-shadow:0 3px 8px #0003,inset 0 1px 0 #ffffff24;transition:width 230ms cubic-bezier(.22,.75,.18,1)}
  .pill.compact {width:134px}
  .time {flex:0 0 113px;justify-content:flex-start;gap:9px;padding:0}
  .glyph-chip {display:grid;place-items:center;padding:var(--chip-pad, 7px);flex-shrink:0;border-radius:9px;background:var(--round);color:var(--color-background-light);transition:transform .24s cubic-bezier(.22,.75,.18,1)}
  .pill:hover .glyph-chip {transform:translateY(-1px)}
  .readout {display:grid;gap:1px;text-align:left}
  .readout small {font:600 10px/1.1 var(--font-ui);color:var(--color-foreground-darker)}
  .digits {font:620 20px/1.08 var(--font-ui);font-variant-numeric:tabular-nums;letter-spacing:-.04em}
  .controls {animation:none;flex:none;gap:3px;padding:0 0 0 7px;border-left:1px solid var(--stroke-2);transition:opacity .16s,transform .23s}
  .compact .controls {opacity:0;transform:translateX(-9px);pointer-events:none}
  .controls button {width:28px;height:30px;transition:transform .18s,background-color .18s}
  .controls button:hover {transform:translateY(-2px)}
  .controls button:active {transform:scale(.92)}
  .transport {background:var(--round);color:var(--color-background-light)}
  .controls .transport:hover {background:color-mix(in srgb,var(--round) 88%,var(--color-foreground));color:var(--color-background-light)}
  .progress {inset-inline:12px;bottom:3px;height:2px}
  /* Countdown ended: pulse the edge with the active round colour. */
  .pill.flash {animation:round-flash 800ms var(--ease-out) 3}
  @keyframes round-flash {
    0%,100% {border-color:color-mix(in oklch,var(--color-foreground) 12%,transparent);box-shadow:0 3px 8px #0003,inset 0 1px 0 #ffffff24}
    30% {border-color:color-mix(in oklch,var(--round) 88%,white);box-shadow:0 0 0 3px color-mix(in oklch,var(--round) 45%,transparent),0 0 8px color-mix(in oklch,var(--round) 80%,transparent),inset 0 0 10px color-mix(in oklch,var(--round) 30%,transparent)}
  }
  @media (prefers-reduced-motion: reduce) {
    .pill.flash {animation:none;border-color:color-mix(in oklch,var(--round) 88%,white);box-shadow:0 0 0 3px color-mix(in oklch,var(--round) 45%,transparent),0 0 8px color-mix(in oklch,var(--round) 70%,transparent),inset 0 0 10px color-mix(in oklch,var(--round) 25%,transparent)}
  }
  @media(prefers-reduced-motion:reduce){.pill,.controls,.glyph-chip {transition:none;animation:none}}
</style>
