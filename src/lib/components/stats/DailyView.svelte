<script lang="ts">
  import type { DailyStats, StatsMetric } from '$lib/types';
  import * as m from '$paraglide/messages.js';
  import { getLocale } from '$paraglide/runtime.js';
  import StatCard from './StatCard.svelte';
  import ChartTooltip from './ChartTooltip.svelte';

  let {
    today,
    metric = 'rounds',
  }: { today: DailyStats | null; metric?: StatsMetric } = $props();

  const EMPTY_HOURS: number[] = Array.from({ length: 24 }, () => 0);
  const AXIS_HOURS = [0, 6, 12, 18];
  /** Duration mode plots minutes per hour against a fixed 60-minute full scale. */
  const DURATION_FULL_SCALE_MINS = 60;

  function formatMinutes(minutes: number): string {
    const zh = locale.startsWith('zh');
    const ja = locale.startsWith('ja');
    if (minutes < 60) {
      if (zh) return `${minutes} 分钟`;
      if (ja) return `${minutes} 分`;
      return `${minutes}m`;
    }
    const hours = Math.floor(minutes / 60);
    const rest = minutes % 60;
    if (zh) return rest === 0 ? `${hours} 小时` : `${hours} 小时 ${rest} 分`;
    if (ja) return rest === 0 ? `${hours} 時間` : `${hours} 時間 ${rest} 分`;
    return rest === 0 ? `${hours}h` : `${hours}h ${rest}m`;
  }

  function formatRate(rate: number | null): string {
    return rate === null ? '—' : `${Math.round(rate * 100)}%`;
  }

  const locale = $derived(getLocale());
  const hourFormatter = $derived(new Intl.DateTimeFormat(locale, { hour: 'numeric' }));
  const hourDetailed = $derived(
    new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit' })
  );
  const hourDates = $derived(
    Array.from({ length: 24 }, (_, hour) => {
      const date = new Date();
      date.setHours(hour, 0, 0, 0);
      return date;
    })
  );

  const isDuration = $derived(metric === 'duration');
  const byHourRounds = $derived(today?.by_hour ?? EMPTY_HOURS);
  const byHourMins = $derived(today?.by_hour_mins ?? EMPTY_HOURS);
  const maxRounds = $derived(Math.max(1, ...byHourRounds));
  const ready = $derived(today !== null);
  const hasData = $derived(
    isDuration ? byHourMins.some((mins) => mins > 0) : (today?.rounds ?? 0) > 0
  );

  interface Tip {
    x: number;
    y: number;
    title: string;
    detail: string;
  }
  let tip = $state<Tip | null>(null);

  function barHeight(value: number): string {
    if (value <= 0) return '0%';
    // Duration is capped at the 60-minute full scale so a >60 min bucket cannot
    // overflow the plot; rounds keep the dynamic max used before.
    const ratio = isDuration
      ? Math.min(1, value / DURATION_FULL_SCALE_MINS)
      : value / maxRounds;
    return `${Math.max(7, ratio * 100).toFixed(2)}%`;
  }

  function hourTitle(hour: number): string {
    return hourDetailed.format(hourDates[hour]);
  }

  function roundsDetail(count: number): string {
    return `${count} ${m.stats_rounds().toLowerCase()}`;
  }

  function tipTitle(hour: number): string {
    return isDuration ? formatMinutes(byHourMins[hour]) : hourTitle(hour);
  }

  function barAria(hour: number): string {
    const label = hourTitle(hour);
    const detail = roundsDetail(byHourRounds[hour]);
    return isDuration
      ? `${label} · ${formatMinutes(byHourMins[hour])} · ${detail}`
      : `${label} · ${detail}`;
  }

  function showTip(event: Event, hour: number) {
    const target = event.currentTarget;
    if (!(target instanceof HTMLElement)) return;
    const rect = target.getBoundingClientRect();
    tip = {
      x: rect.left + rect.width / 2,
      y: rect.top - 2,
      title: tipTitle(hour),
      detail: roundsDetail(byHourRounds[hour]),
    };
  }

  function hideTip() {
    tip = null;
  }
</script>

{#snippet roundsIcon()}
  <svg viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true">
    <circle cx="8" cy="8" r="5.1" stroke="currentColor" stroke-width="1.4" />
    <circle cx="8" cy="8" r="1.6" fill="currentColor" />
  </svg>
{/snippet}

{#snippet clockIcon()}
  <svg viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true">
    <circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.4" />
    <path
      d="M8 4.9V8l2.1 1.4"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

{#snippet checkIcon()}
  <svg viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true">
    <circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.4" />
    <path
      d="M5.6 8.1l1.7 1.7 3.2-3.6"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

<div class="view">
  <section class="cards" aria-label={m.stats_title()}>
    <StatCard
      label={m.stats_rounds()}
      value={today ? String(today.rounds) : '—'}
      tone="focus"
      icon={roundsIcon}
      delay={0}
    />
    <StatCard
      label={m.stats_focus_time()}
      value={today ? formatMinutes(today.focus_mins) : '—'}
      tone="accent"
      icon={clockIcon}
      delay={60}
    />
    <StatCard
      label={m.stats_completion()}
      value={today ? formatRate(today.completion_rate) : '—'}
      tone="short"
      icon={checkIcon}
      delay={120}
    />
  </section>

  <section class="chart-card">
    <header class="chart-head">
      <span class="micro-label">
        {isDuration ? m.stats_focus_time() : m.stats_sessions_by_hour()}
      </span>
      {#if hasData && today}
        <span class="chart-meta" class:duration-meta={isDuration}>
          {#if isDuration}
            {m.stats_hourly_axis()}
          {:else}
            {m.stats_focus_time()} · {formatMinutes(today.focus_mins)}
          {/if}
        </span>
      {/if}
    </header>

    <div class="chart-body">
      {#if ready && !hasData}
        <div class="empty" role="status">
          <span class="empty-icon" aria-hidden="true">
            <svg viewBox="0 0 20 20" width="20" height="20" fill="none">
              <circle cx="10" cy="10" r="7" stroke="currentColor" stroke-width="1.4" />
              <path
                d="M10 6.2V10l2.6 1.8"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </span>
          <span class="empty-text">{m.stats_no_sessions_today()}</span>
          {#if isDuration}
            <span class="empty-metric">{m.stats_focus_time()}</span>
          {/if}
        </div>
      {:else}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="plot" onpointerleave={hideTip}>
          <div class="grid" aria-hidden="true"></div>
          <div
            class="bars"
            role="group"
            aria-label={isDuration ? m.stats_metric_duration() : m.stats_sessions_by_hour()}
          >
            {#each byHourRounds as _, hour (hour)}
              {@const count = byHourRounds[hour]}
              {@const value = isDuration ? byHourMins[hour] : count}
              <div class="slot">
                {#if value > 0}
                  <button
                    type="button"
                    class="bar"
                    style="height: {barHeight(value)}; --i: {hour}"
                    aria-label={barAria(hour)}
                    onpointerenter={(event) => showTip(event, hour)}
                    onfocus={(event) => showTip(event, hour)}
                    onblur={hideTip}
                  ></button>
                {:else}
                  <span class="dot" aria-hidden="true"></span>
                {/if}
              </div>
            {/each}
          </div>
          <div class="axis" aria-hidden="true">
            {#each AXIS_HOURS as hour}
              <span class="axis-label" style="left: {((hour + 0.5) / 24) * 100}%"
                >{hourFormatter.format(hourDates[hour])}</span
              >
            {/each}
          </div>
        </div>
      {/if}
    </div>
  </section>
</div>

{#if tip}
  <ChartTooltip x={tip.x} y={tip.y} title={tip.title} detail={tip.detail} />
{/if}

<style>
  .view {
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: 100%;
    min-height: 0;
    padding: 14px 20px 16px;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    flex-shrink: 0;
  }

  /* ── Hourly chart card ───────────────────────────────────── */
  .chart-card {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    gap: 10px;
    padding: 14px 16px 12px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
  }

  .chart-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    flex-shrink: 0;
  }

  .micro-label {
    font-size: var(--text-2xs);
    font-weight: 600;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  .chart-meta {
    font-size: var(--text-2xs);
    font-variant-numeric: tabular-nums;
    color: color-mix(in oklch, var(--color-foreground-darker) 75%, transparent);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .chart-body {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  .plot {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    padding-top: 4px;
  }

  .grid {
    position: absolute;
    inset: 4px 0 18px 0;
    background: repeating-linear-gradient(to top, var(--stroke-1) 0 1px, transparent 1px 25%);
    opacity: 0.7;
    pointer-events: none;
  }

  .bars {
    position: relative;
    z-index: 1;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(24, minmax(0, 1fr));
    gap: clamp(2px, 0.45vw, 5px);
    align-items: stretch;
  }

  .slot {
    position: relative;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    height: 100%;
    min-width: 0;
  }

  .bar {
    width: 100%;
    max-width: 30px;
    padding: 0;
    border: none;
    border-radius: 6px 6px 3px 3px;
    background: linear-gradient(
      to top,
      var(--color-focus-round),
      color-mix(in oklch, var(--color-accent) 34%, transparent)
    );
    transform-origin: bottom;
    animation: bar-rise var(--dur-slow) var(--ease-out) backwards;
    animation-delay: calc(var(--i, 0) * 6ms);
    transition:
      height var(--dur-slower) var(--ease-swift),
      box-shadow var(--dur-base) var(--ease-out),
      filter var(--dur-quick) var(--ease-out);
    cursor: pointer;
  }

  .bar:hover,
  .bar:focus-visible {
    box-shadow:
      0 0 0 1px color-mix(in oklch, var(--color-accent) 45%, transparent),
      0 6px 18px color-mix(in oklch, var(--color-accent) 28%, transparent);
    filter: saturate(1.08);
  }

  .bar:focus-visible {
    outline-offset: 2px;
  }

  .dot {
    width: 4px;
    height: 4px;
    margin-bottom: 1px;
    border-radius: var(--radius-pill);
    background: color-mix(in oklch, var(--color-foreground) 18%, transparent);
  }

  .axis {
    position: relative;
    height: 18px;
    flex-shrink: 0;
  }

  .axis-label {
    position: absolute;
    bottom: 0;
    transform: translateX(-50%);
    font-size: 9.5px;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground-darker);
    white-space: nowrap;
  }

  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    color: var(--color-foreground-darker);
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: var(--radius-md);
    border: 1px solid var(--stroke-1);
    background: var(--surface-inset);
    color: color-mix(in oklch, var(--color-foreground-darker) 70%, transparent);
  }

  .empty-text {
    font-size: var(--text-sm);
    color: color-mix(in oklch, var(--color-foreground-darker) 85%, transparent);
  }

  .empty-metric {
    font-size: var(--text-2xs);
    font-weight: 600;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: color-mix(in oklch, var(--color-foreground-darker) 70%, transparent);
  }

  @keyframes bar-rise {
    from {
      opacity: 0.2;
      transform: scaleY(0.04);
    }
    to {
      opacity: 1;
      transform: scaleY(1);
    }
  }

  @media (max-width: 560px) {
    .view {
      padding: 12px 12px 14px;
      gap: 10px;
    }

    .cards {
      gap: 8px;
    }

    .chart-card {
      padding: 12px 12px 10px;
    }

    .chart-meta {
      display: none;
    }

    /* The full-scale hint is short enough to stay visible on narrow windows. */
    .chart-meta.duration-meta {
      display: inline;
      font-size: 8.5px;
    }

    .axis-label {
      font-size: 8.5px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .bar {
      animation: none;
    }
  }
</style>
