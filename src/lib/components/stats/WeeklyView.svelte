<script lang="ts">
  import type { DayStat, StatsMetric, StreakInfo } from '$lib/types';
  import * as m from '$paraglide/messages.js';
  import { getLocale } from '$paraglide/runtime.js';
  import StatCard from './StatCard.svelte';
  import ChartTooltip from './ChartTooltip.svelte';

  let {
    week,
    streak,
    metric = 'rounds',
  }: { week: DayStat[] | null; streak: StreakInfo | null; metric?: StatsMetric } = $props();

  /** Duration mode never shrinks below a 60-minute full scale. */
  const DURATION_MIN_FULL_SCALE_MINS = 60;

  const locale = $derived(getLocale());
  const weekdayShort = $derived(new Intl.DateTimeFormat(locale, { weekday: 'short' }));
  const weekdayFull = $derived(
    new Intl.DateTimeFormat(locale, { weekday: 'long', month: 'short', day: 'numeric' })
  );

  const isDuration = $derived(metric === 'duration');

  function formatDuration(minutes: number): string {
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

  // Build the current calendar week, Monday first (Mon–Sun). The card is
  // labelled "This Week", so a rolling 7-day window that ends today is wrong:
  // e.g. on a Monday it pushed Monday to the far right of the chart.
  const days = $derived.by(() => {
    const byDate = new Map((week ?? []).map((day) => [day.date, day]));
    const today = new Date();
    today.setHours(0, 0, 0, 0);
    const todayStr = [
      today.getFullYear(),
      String(today.getMonth() + 1).padStart(2, '0'),
      String(today.getDate()).padStart(2, '0'),
    ].join('-');
    const mondayOffset = (today.getDay() + 6) % 7;
    const monday = new Date(today);
    monday.setDate(today.getDate() - mondayOffset);

    return Array.from({ length: 7 }, (_, index) => {
      const date = new Date(monday);
      date.setDate(monday.getDate() + index);
      const dateStr = [
        date.getFullYear(),
        String(date.getMonth() + 1).padStart(2, '0'),
        String(date.getDate()).padStart(2, '0'),
      ].join('-');
      const stat = byDate.get(dateStr);
      return {
        date: dateStr,
        label: weekdayShort.format(date),
        full: weekdayFull.format(date),
        rounds: stat?.rounds ?? 0,
        mins: stat?.focus_mins ?? 0,
        isToday: dateStr === todayStr,
        isFuture: date.getTime() > today.getTime(),
      };
    });
  });

  const maxRounds = $derived(Math.max(1, ...days.map((day) => day.rounds)));
  const maxMins = $derived(
    Math.max(DURATION_MIN_FULL_SCALE_MINS, ...days.map((day) => day.mins))
  );
  const totalWeekRounds = $derived(days.reduce((sum, day) => sum + day.rounds, 0));
  const totalWeekMins = $derived(days.reduce((sum, day) => sum + day.mins, 0));
  const ready = $derived(week !== null);
  const hasData = $derived(isDuration ? totalWeekMins > 0 : totalWeekRounds > 0);

  function dayValue(day: (typeof days)[number]): number {
    return isDuration ? day.mins : day.rounds;
  }

  function dayLabel(day: (typeof days)[number]): string {
    return isDuration ? formatDuration(day.mins) : String(day.rounds);
  }

  function dayDetail(day: (typeof days)[number]): string {
    return isDuration
      ? formatDuration(day.mins)
      : `${day.rounds} ${m.stats_rounds().toLowerCase()}`;
  }

  const streakActive = $derived((streak?.current ?? 0) > 0);
  const streakValue = $derived(streakActive ? String(streak?.current ?? 0) : '—');
  const streakUnit = $derived(
    streakActive ? ((streak?.current ?? 0) === 1 ? m.stats_day() : m.stats_days()) : undefined
  );
  const streakSub = $derived(streakActive ? undefined : m.stats_no_active_streak());

  interface Tip {
    x: number;
    y: number;
    title: string;
    detail: string;
  }
  let tip = $state<Tip | null>(null);
  let hovered = $state<number | null>(null);

  function barPercent(day: (typeof days)[number]): string {
    const value = dayValue(day);
    if (value <= 0) return '0';
    const max = isDuration ? maxMins : maxRounds;
    return Math.max(8, (value / max) * 100).toFixed(2);
  }

  function showTip(event: Event, index: number) {
    const day = days[index];
    const target = event.currentTarget;
    if (!target || !(target instanceof HTMLElement)) return;
    const rect = target.getBoundingClientRect();
    tip = {
      x: rect.left + rect.width / 2,
      y: rect.top - 2,
      title: day.full,
      detail: dayDetail(day),
    };
    hovered = index;
  }

  function hideTip() {
    tip = null;
    hovered = null;
  }
</script>

{#snippet weekIcon()}
  <svg viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true">
    <circle cx="8" cy="8" r="5.1" stroke="currentColor" stroke-width="1.4" />
    <path
      d="M8 4.6V8l2.3 1.4"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

{#snippet flameIcon()}
  <svg viewBox="0 0 16 16" width="16" height="16" fill="none" aria-hidden="true">
    <path
      d="M8 13.4c2.3 0 4-1.6 4-3.8 0-1.6-.9-2.8-2-3.9-.5-.5-1-1.1-1.2-2-1.2 1-1.8 2.1-1.9 3.2-.6-.3-1-.8-1.2-1.4C4.9 6.4 4 8 4 9.6c0 2.2 1.7 3.8 4 3.8Z"
      stroke="currentColor"
      stroke-width="1.3"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

<div class="view">
  <section
    class="summary"
    aria-label={`${m.stats_this_week()} · ${isDuration ? m.stats_metric_duration() : m.stats_metric_rounds()}`}
  >
    <StatCard
      label={isDuration ? m.stats_focus_time() : m.stats_this_week()}
      value={ready
        ? isDuration
          ? formatDuration(totalWeekMins)
          : String(totalWeekRounds)
        : '—'}
      unit={isDuration ? undefined : m.stats_rounds().toLowerCase()}
      tone="focus"
      icon={weekIcon}
    />
    <StatCard
      label={m.stats_current_streak()}
      value={streakValue}
      unit={streakUnit}
      sub={streakSub}
      tone="long"
      icon={flameIcon}
      delay={60}
    />
  </section>

  <section class="chart-card">
    {#if ready && !hasData}
      <div class="empty" role="status">
        <span class="empty-icon" aria-hidden="true">
          <svg viewBox="0 0 20 20" width="20" height="20" fill="none">
            <rect
              x="3.2"
              y="4.4"
              width="13.6"
              height="12.4"
              rx="2.4"
              stroke="currentColor"
              stroke-width="1.4"
            />
            <path
              d="M3.2 8.2h13.6M6.8 2.8v3M13.2 2.8v3"
              stroke="currentColor"
              stroke-width="1.4"
              stroke-linecap="round"
            />
          </svg>
        </span>
        <span class="empty-text">{m.stats_no_sessions_week()}</span>
        {#if isDuration}
          <span class="empty-metric">{m.stats_focus_time()}</span>
        {/if}
      </div>
    {:else}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="plot"
        role="group"
        aria-label={`${m.stats_this_week()} · ${isDuration
          ? m.stats_metric_duration()
          : m.stats_metric_rounds()}`}
        onpointerleave={hideTip}
      >
        <div class="grid" aria-hidden="true"></div>
        <div class="days">
          {#each days as day, index (day.date)}
            {@const value = dayValue(day)}
            <div
              class="day"
              class:is-today={day.isToday}
              class:is-dim={hovered !== null && hovered !== index}
            >
              <div class="track">
                {#if value > 0}
                  <span
                    class="value"
                    class:today-value={day.isToday}
                    style="--pct: {barPercent(day)}; --i: {index}">{dayLabel(day)}</span
                  >
                  <button
                    type="button"
                    class="bar"
                    class:bar-today={day.isToday}
                    style="height: calc(var(--pct) * 1%); --pct: {barPercent(
                      day
                    )}; --i: {index}"
                    aria-label={day.full + ' · ' + dayDetail(day)}
                    onpointerenter={(event) => showTip(event, index)}
                    onfocus={(event) => showTip(event, index)}
                    onblur={hideTip}
                  ></button>
                {:else}
                  <span class="dot" aria-hidden="true"></span>
                {/if}
              </div>
            </div>
          {/each}
        </div>
        <div class="axis" aria-hidden="true">
          {#each days as day (day.date)}
            <span class="day-label" class:today-label={day.isToday}>{day.label}</span>
          {/each}
        </div>
      </div>
    {/if}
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

  .summary {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    flex-shrink: 0;
  }

  /* ── Weekly chart card ───────────────────────────────────── */
  .chart-card {
    display: flex;
    flex: 1;
    min-height: 0;
    padding: 14px 18px 12px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
  }

  .plot {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    padding-top: 18px;
  }

  .grid {
    position: absolute;
    inset: 18px 0 18px 0;
    background: repeating-linear-gradient(to top, var(--stroke-1) 0 1px, transparent 1px 25%);
    opacity: 0.7;
    pointer-events: none;
  }

  .days {
    position: relative;
    z-index: 1;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: clamp(6px, 1.6vw, 18px);
    align-items: stretch;
  }

  .day {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    border-radius: var(--radius-md);
    transition: background-color var(--dur-base) var(--ease-out);
  }

  .day.is-dim {
    opacity: 0.55;
  }

  .track {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .bar {
    position: absolute;
    bottom: 0;
    left: 50%;
    width: min(100%, 46px);
    padding: 0;
    border: none;
    border-radius: 8px 8px 4px 4px;
    transform: translateX(-50%);
    transform-origin: bottom;
    background: linear-gradient(
      to top,
      color-mix(in oklch, var(--color-focus-round) 92%, transparent),
      color-mix(in oklch, var(--color-accent) 30%, transparent)
    );
    animation: week-bar-rise var(--dur-slow) var(--ease-out) backwards;
    animation-delay: calc(var(--i, 0) * 26ms);
    transition:
      height var(--dur-slower) var(--ease-swift),
      box-shadow var(--dur-base) var(--ease-out),
      filter var(--dur-quick) var(--ease-out),
      opacity var(--dur-base) var(--ease-out);
    cursor: pointer;
  }

  .bar:hover,
  .bar:focus-visible {
    filter: saturate(1.1) brightness(1.04);
    box-shadow:
      0 0 0 1px color-mix(in oklch, var(--color-accent) 50%, transparent),
      0 8px 22px color-mix(in oklch, var(--color-accent) 26%, transparent);
  }

  .bar:focus-visible {
    outline-offset: 2px;
  }

  .bar-today {
    background: linear-gradient(to top, var(--color-focus-round), var(--color-accent));
    box-shadow:
      0 0 0 1px color-mix(in oklch, var(--color-accent) 42%, transparent),
      0 6px 20px color-mix(in oklch, var(--color-accent) 32%, transparent);
  }

  .value {
    position: absolute;
    left: 50%;
    bottom: calc(var(--pct) * 1% + 7px);
    transform: translateX(-50%);
    max-width: 100%;
    font-size: var(--text-2xs);
    font-weight: 600;
    line-height: 1;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground-darker);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    opacity: 0;
    animation: value-in var(--dur-base) var(--ease-out) forwards;
    animation-delay: calc(120ms + var(--i, 0) * 26ms);
  }

  .today-value {
    color: var(--color-accent);
  }

  .dot {
    position: absolute;
    left: 50%;
    bottom: 1px;
    width: 5px;
    height: 5px;
    border-radius: var(--radius-pill);
    transform: translateX(-50%);
    background: color-mix(in oklch, var(--color-foreground) 18%, transparent);
  }

  .axis {
    flex-shrink: 0;
    height: 18px;
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: clamp(6px, 1.6vw, 18px);
    align-items: end;
  }

  .day-label {
    text-align: center;
    font-size: 10px;
    font-weight: 500;
    letter-spacing: 0.02em;
    color: var(--color-foreground-darker);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .today-label {
    color: var(--color-accent);
    font-weight: 700;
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

  @keyframes week-bar-rise {
    from {
      opacity: 0;
      transform: translateX(-50%) scaleY(0.04);
    }
    to {
      opacity: 1;
      transform: translateX(-50%) scaleY(1);
    }
  }

  @keyframes value-in {
    from {
      opacity: 0;
      transform: translate(-50%, 3px);
    }
    to {
      opacity: 1;
      transform: translate(-50%, 0);
    }
  }

  @media (max-width: 560px) {
    .view {
      padding: 12px 12px 14px;
      gap: 10px;
    }

    .summary {
      gap: 8px;
    }

    .chart-card {
      padding: 12px 12px 10px;
    }

    .value {
      font-size: 9px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .bar {
      animation: none;
    }
    .value {
      animation: none;
      opacity: 1;
    }
  }
</style>
