<script lang="ts">
  import * as m from '$paraglide/messages.js';
  import Tooltip from '$lib/components/Tooltip.svelte';
  import Icon from '$lib/components/workspace/Icon.svelte';
  import { formatFullStamp, isoStamp } from '$lib/components/workspace/format';
  import type { FocusRound } from '$lib/ipc/focus';
  import { formatClock } from '$lib/stores/timer';

  interface Props {
    /** Row id of the selected session; changing it cancels a pending delete confirmation. */
    itemId: number;
    title: string;
    completedSecs: number;
    rounds: FocusRound[];
    moreRounds: boolean;
    canRename: boolean;
    canMove: boolean;
    canArchive: boolean;
    canDelete: boolean;
    archived: boolean;
    /** This session is the timer's current focus item. */
    live: boolean;
    running: boolean;
    paused: boolean;
    /** A delete request is in flight, so the action is disabled. */
    deleting?: boolean;
    elapsedSecs: number;
    totalSecs: number;
    onRename: () => void;
    onMove: () => void;
    onArchive: () => void;
    onDelete: () => void;
    onLoadMore: () => void;
  }

  let {
    itemId,
    title,
    completedSecs,
    rounds,
    moreRounds,
    canRename,
    canMove,
    canArchive,
    canDelete,
    archived,
    live,
    running,
    paused,
    deleting = false,
    elapsedSecs,
    totalSecs,
    onRename,
    onMove,
    onArchive,
    onDelete,
    onLoadMore,
  }: Props = $props();

  /** Delete is a two-step action: the first click only asks for confirmation. */
  let confirmingDelete = $state(false);

  // A pending confirmation belongs to one session only: switching sessions
  // disarms it so the next click can never delete an unexpected item.
  $effect(() => {
    itemId;
    confirmingDelete = false;
  });

  function resetDelete() {
    confirmingDelete = false;
  }

  function handleDelete() {
    if (deleting) return;
    if (!confirmingDelete) {
      confirmingDelete = true;
      return;
    }
    confirmingDelete = false;
    onDelete();
  }

  function handleRename() {
    resetDelete();
    onRename();
  }

  function handleMove() {
    resetDelete();
    onMove();
  }

  function handleArchive() {
    resetDelete();
    onArchive();
  }

  const roundLive = $derived(live && (running || paused));
  const liveIndex = $derived(
    roundLive && rounds.length > 0 && !rounds[0].completed ? 0 : -1
  );
</script>

<section class="details" aria-label={title}>
  <header class="details-head">
    <div class="title-block">
      <p class="eyebrow">{m.focus_items()}</p>
      <h2 {title}>{title}</h2>
    </div>
    <div class="head-actions">
      {#if canRename}
        <button
          type="button"
          class="action-btn"
          title={m.focus_rename()}
          aria-label={m.focus_rename()}
          onclick={handleRename}
        >
          <Icon name="pencil" size={13} />
          <span>{m.focus_rename()}</span>
        </button>
      {/if}
      {#if canMove}
        <button
          type="button"
          class="action-btn"
          title={m.focus_move()}
          aria-label={m.focus_move()}
          onclick={handleMove}
        >
          <Icon name="move" size={13} />
          <span>{m.focus_move()}</span>
        </button>
      {/if}
      {#if canArchive}
        <Tooltip text={archived ? m.focus_restore() : m.focus_archive()}>
          <button
            type="button"
            class="action-btn icon-only"
            aria-label={archived ? m.focus_restore() : m.focus_archive()}
            onclick={handleArchive}
          >
            <Icon name={archived ? 'restore' : 'archive'} size={13} />
          </button>
        </Tooltip>
      {/if}
      {#if canDelete}
        <Tooltip text={confirmingDelete ? m.focus_delete_confirm() : m.focus_delete_session()}>
          <button
            type="button"
            class="action-btn icon-only"
            class:confirming={confirmingDelete}
            aria-label={confirmingDelete ? m.focus_delete_confirm() : m.focus_delete()}
            disabled={deleting}
            onclick={handleDelete}
          >
            <Icon name="trash" size={13} />
          </button>
        </Tooltip>
      {/if}
    </div>
  </header>

  <div class="stat">
    <span class="stat-label">{m.focus_completed_time()}</span>
    <strong class="stat-value">{formatClock(completedSecs)}</strong>
  </div>

  {#if roundLive}
    <div class="stat stat-live">
      <span class="stat-label">
        <span class="live-dot" aria-hidden="true"></span>
        {running ? m.focus_current_round() : m.focus_current_paused()}
      </span>
      <strong class="stat-value"
        >{formatClock(elapsedSecs)}{#if totalSecs > 0}<span class="stat-total"
            >/ {formatClock(totalSecs)}</span
          >{/if}</strong
      >
    </div>
  {/if}

  {#if rounds.length}
    <h3 class="history-label">{m.stats_rounds()}</h3>
    <ul class="timeline">
      {#each rounds as entry, index (`${entry.started_at}-${index}`)}
        {@const isLive = index === liveIndex}
        <li class="round-row" class:live={isLive} style:--i={index}>
          <span class="marker" class:done={entry.completed} class:pending={isLive} aria-hidden="true"
          ></span>
          <time class="round-time" datetime={isoStamp(entry.started_at)}
            >{formatFullStamp(entry.started_at)}</time
          >
          <span class="round-duration">
            {#if isLive}
              {formatClock(elapsedSecs)}{#if totalSecs > 0}<span class="round-total"
                  >/ {formatClock(totalSecs)}</span
                >{/if}
            {:else}
              {formatClock(entry.duration_secs)}
            {/if}
          </span>
          <span class="chip" class:done={entry.completed} class:pending={isLive}>
            {#if isLive}
              {running ? m.focus_in_progress() : m.focus_current_paused_short()}
            {:else}
              <Icon name={entry.completed ? 'check' : 'close'} size={11} />
              {entry.completed ? m.focus_done() : m.focus_incomplete()}
            {/if}
          </span>
        </li>
      {/each}
    </ul>
    {#if moreRounds}
      <button type="button" class="load-more" onclick={() => onLoadMore()}>
        {m.focus_more()}
      </button>
    {/if}
  {:else}
    <div class="empty">
      <Icon name="clock" size={20} />
      <p>{m.focus_unused()}</p>
    </div>
  {/if}
</section>

<style>
  .history-label { margin:8px 0 0;font-size:var(--text-sm);font-weight:600 }
  .timeline .round-row { min-height:44px;border-bottom:1px solid var(--stroke-1) }

  .details {
    display: flex;
    flex-direction: column;
    gap: 13px;
    width: 100%;
    min-width: 0;
    padding: clamp(15px, 2.3vh, 22px) clamp(15px, 3vw, 24px);
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-lg);
    background: linear-gradient(180deg, var(--surface-2), var(--surface-1));
    box-shadow: var(--shadow-1);
    animation: card-in var(--dur-slow) var(--ease-out) both;
    animation-delay: 40ms;
  }

  .details-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    min-width: 0;
  }

  .title-block {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .eyebrow {
    font-size: var(--text-2xs);
    font-weight: 650;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  h2 {
    min-width: 0;
    font-size: clamp(1rem, 1.8vw, 1.1875rem);
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }

  .head-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 2px;
    flex-shrink: 0;
    padding-top: 2px;
  }

  .action-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    width: auto;
    min-width: 28px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: var(--text-2xs);
    font-weight: 500;
    letter-spacing: 0.01em;
    white-space: nowrap;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .action-btn.icon-only {
    width: 28px;
    padding: 0;
  }

  .action-btn:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-1);
    transform: translateY(-1px);
  }

  .action-btn:active {
    transform: scale(0.94);
  }

  .action-btn:disabled {
    opacity: 0.45;
    cursor: default;
    transform: none;
  }

  /* Armed delete: the button grows into an explicit "click again" prompt. */
  .action-btn.confirming,
  .action-btn.confirming:hover {
    color: var(--color-danger, #e05252);
    border-color: color-mix(in oklch, var(--color-danger, #e05252) 55%, transparent);
    background: color-mix(in oklch, var(--color-danger, #e05252) 12%, transparent);
    transform: none;
  }

  .stat {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    padding: 9px 13px;
    border: 1px solid var(--stroke-1);
    border-radius: 10px;
    background: var(--surface-inset);
  }

  .stat-label {
    min-width: 0;
    font-size: var(--text-2xs);
    font-weight: 600;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
    overflow-wrap: anywhere;
  }

  .stat-value {
    flex-shrink: 0;
    font-family: var(--font-ui);
    font-size: clamp(1.125rem, 2vw, 1.375rem);
    font-weight: 500;
    font-variant-numeric: tabular-nums lining-nums;
    letter-spacing: -0.02em;
    color: var(--color-foreground);
  }

  .stat-live {
    border-color: color-mix(in oklch, var(--color-focus-round) 30%, transparent);
    background: color-mix(in oklch, var(--color-focus-round) 8%, var(--surface-inset));
  }

  .stat-live .stat-label {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--text-xs);
    font-weight: 500;
    letter-spacing: 0.01em;
    text-transform: none;
  }

  .stat-live .stat-value {
    font-size: clamp(1rem, 1.8vw, 1.25rem);
  }

  .stat-total {
    margin-left: 4px;
    font-size: var(--text-2xs);
    font-weight: 400;
    color: var(--color-foreground-darker);
  }

  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--color-focus-round);
    box-shadow: 0 0 7px color-mix(in oklch, var(--color-focus-round) 65%, transparent);
    animation: live-dot-pulse 1.8s var(--ease-out) infinite;
  }

  .timeline {
    display: flex;
    flex-direction: column;
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .round-row {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 10px;
    padding: 6px 4px 6px 18px;
    border-radius: 8px;
    animation: row-in var(--dur-base) var(--ease-out) both;
    animation-delay: min(calc(var(--i, 0) * 24ms), 480ms);
    transition: background-color var(--dur-quick) var(--ease-out);
  }

  .round-row::before {
    content: '';
    position: absolute;
    left: 6.5px;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--stroke-1);
  }

  .round-row:last-child::before {
    bottom: 50%;
  }

  .round-row:first-child::before {
    top: 50%;
  }

  .round-row:hover {
    background: var(--color-hover);
  }

  .round-row.live {
    background: color-mix(in oklch, var(--color-focus-round) 6%, transparent);
  }

  .round-total {
    margin-left: 3px;
    font-size: var(--text-2xs);
    color: var(--color-foreground-darker);
  }

  .marker.pending {
    border-color: var(--color-focus-round);
    background: color-mix(in oklch, var(--color-focus-round) 30%, transparent);
    box-shadow: 0 0 8px color-mix(in oklch, var(--color-focus-round) 55%, transparent);
    animation: live-dot-pulse 1.8s var(--ease-out) infinite;
  }

  .chip.pending {
    color: var(--color-foreground);
    border-color: color-mix(in oklch, var(--color-focus-round) 38%, transparent);
    background: color-mix(in oklch, var(--color-focus-round) 12%, transparent);
  }

  @keyframes live-dot-pulse {
    0%,
    100% {
      opacity: 0.7;
    }
    50% {
      opacity: 1;
    }
  }

  .marker {
    position: absolute;
    left: 3px;
    top: 50%;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    transform: translateY(-50%);
    border: 1.5px solid var(--stroke-2);
    background: var(--surface-2);
  }

  .marker.done {
    border-color: var(--color-short-round);
    background: var(--color-short-round);
    box-shadow: 0 0 8px color-mix(in oklch, var(--color-short-round) 40%, transparent);
  }

  .round-time {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: var(--text-xs);
    color: var(--color-foreground-darker);
    font-variant-numeric: tabular-nums lining-nums;
  }

  .round-duration {
    font-size: var(--text-sm);
    color: var(--color-foreground);
    font-variant-numeric: tabular-nums lining-nums;
    letter-spacing: -0.01em;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: var(--text-2xs);
    letter-spacing: 0.01em;
    white-space: nowrap;
  }

  .chip.done {
    color: var(--color-foreground);
    border-color: color-mix(in oklch, var(--color-short-round) 36%, transparent);
    background: color-mix(in oklch, var(--color-short-round) 14%, transparent);
  }

  .load-more {
    align-self: center;
    padding: 5px 14px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: var(--text-xs);
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .load-more:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    transform: translateY(-1px);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    padding: 18px 12px;
    color: color-mix(in oklch, var(--color-foreground-darker) 76%, transparent);
    font-size: var(--text-xs);
    text-align: center;
  }

  .empty :global(svg) {
    opacity: 0.55;
  }

  .empty p {
    overflow-wrap: anywhere;
  }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.997);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @keyframes row-in {
    from {
      opacity: 0;
      transform: translateY(5px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-width: 420px) {
    .round-row {
      gap: 7px;
      padding-inline-start: 16px;
    }

    .chip {
      padding-inline: 6px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .details,
    .round-row {
      animation: none;
    }
  }
</style>
