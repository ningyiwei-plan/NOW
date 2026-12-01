<script lang="ts">
  import * as m from '$paraglide/messages.js';
  import { getLocale } from '$paraglide/runtime.js';
  import { formatClock } from '$lib/stores/timer';
  import type { InsightStats } from '$lib/types';
  import ChartTooltip from './ChartTooltip.svelte';
  import StatCard from './StatCard.svelte';

  interface Props {
    insights: InsightStats | null;
  }

  let { insights }: Props = $props();

  const DAYS = 30;
  const BANDS = 6;
  const bands = Array.from({ length: BANDS }, (_, band) => band);

  const locale = $derived(getLocale());
  const monthDay = $derived(
    new Intl.DateTimeFormat(locale, { month: 'numeric', day: 'numeric' })
  );
  const fullDate = $derived(
    new Intl.DateTimeFormat(locale, { month: 'short', day: 'numeric', weekday: 'short' })
  );

  function localDate(date: Date): string {
    return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(
      date.getDate()
    ).padStart(2, '0')}`;
  }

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

  function bandLabel(band: number): string {
    return `${String(band * 4).padStart(2, '0')}–${String(band * 4 + 4).padStart(2, '0')}`;
  }

  const days = $derived.by(() => {
    const byDate = new Map<string, { rounds: number; mins: number; hours: number[] }>();
    for (const cell of insights?.cells ?? []) {
      const entry = byDate.get(cell.date) ?? {
        rounds: 0,
        mins: 0,
        hours: Array.from({ length: 24 }, () => 0),
      };
      entry.rounds += cell.rounds;
      entry.mins += Math.round(cell.focus_secs / 60);
      entry.hours[Math.min(23, Math.max(0, cell.hour))] += cell.rounds;
      byDate.set(cell.date, entry);
    }

    const today = new Date();
    today.setHours(0, 0, 0, 0);
    return Array.from({ length: DAYS }, (_, index) => {
      const date = new Date(today);
      date.setDate(today.getDate() - (DAYS - 1 - index));
      const key = localDate(date);
      const entry = byDate.get(key);
      return {
        key,
        date,
        label: monthDay.format(date),
        full: fullDate.format(date),
        rounds: entry?.rounds ?? 0,
        mins: entry?.mins ?? 0,
        hours: entry?.hours ?? Array.from({ length: 24 }, () => 0),
        isToday: index === DAYS - 1,
      };
    });
  });

  const maxMins = $derived(Math.max(1, ...days.map((day) => day.mins)));
  const monthLabel = $derived(
    days.length
      ? new Intl.DateTimeFormat(locale, { month: 'long' }).format(days[0].date)
      : ''
  );
  const hasData = $derived((insights?.total_rounds ?? 0) > 0);
  const leading = $derived(
    insights && insights.active_days > 0
      ? Math.round(insights.total_focus_mins / insights.active_days)
      : 0
  );
  const percent = $derived(
    insights ? Math.round((insights.active_days / DAYS) * 100) : 0
  );

  // ── Trend chart geometry ────────────────────────────────────────────────
  const CHART_W = 960;
  const CHART_H = 240;
  const PAD_L = 10;
  const PAD_R = 10;
  const PAD_T = 22;
  const PAD_B = 34;
  const plotW = CHART_W - PAD_L - PAD_R;
  const plotH = CHART_H - PAD_T - PAD_B;

  function pointFor(index: number, minutes: number) {
    return {
      x: PAD_L + (index / (DAYS - 1)) * plotW,
      y: PAD_T + plotH - (minutes / maxMins) * plotH,
    };
  }

  const points = $derived(days.map((day, index) => pointFor(index, day.mins)));

  const linePath = $derived.by(() => {
    if (points.length === 0) return '';
    let path = `M ${points[0].x.toFixed(1)} ${points[0].y.toFixed(1)}`;
    for (let index = 0; index < points.length - 1; index++) {
      const current = points[index];
      const next = points[index + 1];
      const cp1x = current.x + (next.x - current.x) / 3;
      const cp2x = next.x - (next.x - current.x) / 3;
      path += ` C ${cp1x.toFixed(1)} ${current.y.toFixed(1)} ${cp2x.toFixed(1)} ${next.y.toFixed(1)} ${next.x.toFixed(1)} ${next.y.toFixed(1)}`;
    }
    return path;
  });

  const areaPath = $derived.by(() => {
    if (!linePath) return '';
    const last = points[points.length - 1];
    const first = points[0];
    const base = CHART_H - PAD_B;
    return `${linePath} L ${last.x.toFixed(1)} ${base} L ${first.x.toFixed(1)} ${base} Z`;
  });

  const gridLines = $derived([0, 0.25, 0.5, 0.75, 1].map((ratio) => PAD_T + plotH * (1 - ratio)));
  const maxLabel = $derived(formatMinutes(maxMins));
  const todayPoint = $derived(points[points.length - 1]);

  interface Tip {
    x: number;
    y: number;
    title: string;
    detail: string;
  }
  let tip = $state<Tip | null>(null);

  function showDayTip(event: PointerEvent, day: (typeof days)[number]) {
    tip = {
      x: event.clientX,
      y: event.clientY,
      title: day.full,
      detail: `${day.rounds} ${m.stats_rounds()} · ${formatMinutes(day.mins)}`,
    };
  }

  function showCellTip(
    event: PointerEvent,
    day: (typeof days)[number],
    band: number
  ) {
    const rounds = day.hours
      .slice(band * 4, band * 4 + 4)
      .reduce((sum, value) => sum + value, 0);
    tip = {
      x: event.clientX,
      y: event.clientY,
      title: `${day.full} · ${bandLabel(band)}`,
      detail: `${rounds} ${m.stats_rounds()}`,
    };
  }

  function bandTotal(day: (typeof days)[number], band: number): number {
    return day.hours.slice(band * 4, band * 4 + 4).reduce((sum, value) => sum + value, 0);
  }

  const bandMax = $derived.by(() => {
    let max = 1;
    for (const day of days) {
      for (let band = 0; band < BANDS; band++) max = Math.max(max, bandTotal(day, band));
    }
    return max;
  });

  function levelFor(rounds: number): 0 | 1 | 2 | 3 | 4 {
    if (rounds <= 0) return 0;
    if (rounds === 1) return 1;
    if (rounds <= 3) return 2;
    if (rounds <= 5) return 3;
    return 4;
  }

 /** Sparse active-day strip for the streak card. */
  const strip = $derived(
    days.map((day) => ({
      key: day.key,
      full: day.full,
      rounds: day.rounds,
      level: levelFor(day.rounds),
    }))
  );
</script>

{#snippet clockIcon()}
  <svg width="18" height="18" viewBox="0 0 20 20" fill="none" aria-hidden="true">
    <circle cx="10" cy="10" r="7.2" stroke="currentColor" stroke-width="1.5" />
    <path d="M10 5.8V10l2.8 1.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
  </svg>
{/snippet}

{#snippet roundsIcon()}
  <svg width="18" height="18" viewBox="0 0 20 20" fill="none" aria-hidden="true">
    <circle cx="10" cy="10" r="7.2" stroke="currentColor" stroke-width="1.5" />
    <circle cx="10" cy="10" r="2.6" fill="currentColor" />
  </svg>
{/snippet}

{#snippet calendarIcon()}
  <svg width="18" height="18" viewBox="0 0 20 20" fill="none" aria-hidden="true">
    <rect x="3" y="4.5" width="14" height="12" rx="2.4" stroke="currentColor" stroke-width="1.5" />
    <path d="M3 8h14M7 2.8v3M13 2.8v3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
  </svg>
{/snippet}

{#snippet flameIcon()}
  <svg width="18" height="18" viewBox="0 0 20 20" fill="none" aria-hidden="true">
    <path
      d="M10 2.6c.4 2.7 3.6 3.9 3.6 7.3a3.6 3.6 0 1 1-7.2 0c0-1.6 1-2.7 1.9-3.7.4 1.3 1 1.9 1.7 2.1-.3-2.1-.7-4.1 0-5.7Z"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

<div class="trend">
  <header class="trend-head">
    <div>
      <p class="eyebrow">{m.stats_tab_trend()}</p>
      <h2>{m.stats_trend_title()}</h2>
      <p class="subtitle">{m.stats_trend_subtitle()}</p>
    </div>
    <span class="range-chip">{m.stats_period_30d()}</span>
  </header>

  <div class="stats">
    <StatCard
      label={m.stats_trend_focus()}
      value={insights ? formatMinutes(insights.total_focus_mins) : '—'}
      sub={insights ? m.stats_trend_avg({ mins: leading }) : undefined}
      icon={clockIcon}
      tone="focus"
    />
    <StatCard
      label={m.stats_trend_rounds()}
      value={insights ? String(insights.total_rounds) : '—'}
      sub={m.stats_period_30d()}
      icon={roundsIcon}
      tone="accent"
      delay={50}
    />
    <StatCard
      label={m.stats_trend_active()}
      value={insights ? String(insights.active_days) : '—'}
      unit={m.stats_days()}
      sub={insights ? m.stats_active_ratio({ active: insights.active_days, total: DAYS }) : undefined}
      icon={calendarIcon}
      tone="short"
      delay={100}
    />
    <StatCard
      label={m.stats_trend_streak()}
      value={insights ? String(insights.current_streak) : '—'}
      unit={m.stats_days()}
      sub={insights ? `${m.stats_trend_longest()} ${insights.longest_streak} ${m.stats_days()}` : undefined}
      icon={flameIcon}
      tone="long"
      delay={150}
    />
  </div>

  <section class="chart-card" aria-label={m.stats_trend_title()}>
    <header class="card-head">
      <div>
        <p class="micro-label">{m.stats_trend_focus()}</p>
        <p class="card-hint">{m.stats_trend_hint()}</p>
      </div>
      <span class="chart-max">{maxLabel}</span>
    </header>

    <div class="chart-wrap">
      <svg
        class="chart"
        viewBox={`0 0 ${CHART_W} ${CHART_H}`}
        role="img"
        aria-label={m.stats_trend_title()}
        onpointerleave={() => (tip = null)}
      >
        <defs>
          <linearGradient id="trend-fill" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="var(--color-focus-round)" stop-opacity="0.32" />
            <stop offset="70%" stop-color="var(--color-focus-round)" stop-opacity="0.06" />
            <stop offset="100%" stop-color="var(--color-focus-round)" stop-opacity="0" />
          </linearGradient>
        </defs>

        {#each gridLines as y (y)}
          <line class="grid-line" x1={PAD_L} y1={y} x2={CHART_W - PAD_R} y2={y} />
        {/each}

        {#if hasData}
          <path class="area" d={areaPath} fill="url(#trend-fill)" />
          <path class="line" d={linePath} />
          {#if todayPoint}
            <circle class="today-dot" cx={todayPoint.x} cy={todayPoint.y} r="4" />
            <line
              class="today-rule"
              x1={todayPoint.x}
              y1={PAD_T}
              x2={todayPoint.x}
              y2={CHART_H - PAD_B}
            />
          {/if}
        {/if}

        {#each days as day, index (day.key)}
          {#if index === 0 || index === DAYS - 1 || index % 5 === 0}
            <text
              class="x-label"
              x={pointFor(index, 0).x}
              y={CHART_H - 12}
              text-anchor={index === 0 ? 'start' : index === DAYS - 1 ? 'end' : 'middle'}
              >{day.label}</text
            >
          {/if}
          <rect
            class="hit"
            x={PAD_L + (index / DAYS) * plotW}
            y={PAD_T}
            width={plotW / DAYS}
            height={plotH}
            role="img"
            aria-label={`${day.full}: ${day.rounds} ${m.stats_rounds()}`}
            onpointerenter={(event) => showDayTip(event, day)}
            onpointermove={(event) => showDayTip(event, day)}
          />
        {/each}
      </svg>

      {#if !hasData}
        <div class="chart-empty">
          <span>{m.stats_trend_empty()}</span>
        </div>
      {/if}
    </div>
  </section>

  <div class="lower">
    <section class="heat-card" aria-label={m.stats_time_distribution()}>
      <header class="card-head">
        <div>
          <p class="micro-label">{m.stats_time_distribution()}</p>
          <p class="card-hint">{m.stats_time_distribution_hint()}</p>
        </div>
        <div class="legend">
          <span class="heat-month">{monthLabel}</span>
          {#each [0, 1, 2, 3, 4] as level (level)}
            <span class="legend-cell level-{level}"></span>
          {/each}
        </div>
      </header>

      <div class="heat-body">
        <div class="heat-labels" aria-hidden="true">
          {#each bands as band (band)}
            <span>{bandLabel(band)}</span>
          {/each}
        </div>
        <div
          class="heat-grid"
          role="group"
          aria-label={m.stats_time_distribution()}
          onpointerleave={() => (tip = null)}
        >
          <!-- Row = time band, column = day: the grid fills row-major, so the
               band loop must be outer for cells to line up with the row labels
               and the day axis (and with each cell's tooltip / aria-label). -->
          {#each bands as band (band)}
            {#each days as day (day.key)}
              {@const rounds = bandTotal(day, band)}
              <span
                class="cell level-{levelFor(rounds)}"
                class:today={day.isToday}
                role="img"
                aria-label={`${day.full} ${bandLabel(band)} ${rounds} ${m.stats_rounds()}`}
                onpointerenter={(event) => showCellTip(event, day, band)}
                onpointermove={(event) => showCellTip(event, day, band)}
              >
                {#if rounds > 0}
                  <span class="cell-dot" style:opacity={rounds / bandMax}></span>
                {/if}
              </span>
            {/each}
          {/each}
        </div>
      </div>
      <div class="heat-foot" aria-hidden="true">
        <span class="heat-foot-spacer"></span>
        <div class="heat-days">
          {#each days as day, index (day.key)}
            <span>{index % 5 === 0 || day.isToday ? String(day.date.getDate()) : ''}</span>
          {/each}
        </div>
      </div>
    </section>

    <section class="streak-card" aria-label={m.stats_streak_title()}>
      <header class="card-head">
        <div>
          <p class="micro-label">{m.stats_streak_title()}</p>
          <p class="card-hint">{m.stats_streak_hint()}</p>
        </div>
      </header>
      <div class="streak-main">
        <span class="streak-value">{insights?.current_streak ?? '—'}</span>
        <span class="streak-unit">{m.stats_days()}</span>
        <span class="streak-flame">{@render flameIcon()}</span>
      </div>
      <dl class="streak-facts">
        <div>
          <dt>{m.stats_trend_longest()}</dt>
          <dd>{insights ? `${insights.longest_streak} ${m.stats_days()}` : '—'}</dd>
        </div>
        <div>
          <dt>{m.stats_trend_active()}</dt>
          <dd>{insights ? m.stats_active_ratio({ active: insights.active_days, total: DAYS }) : '—'}</dd>
        </div>
        <div>
          <dt>{m.stats_trend_focus()}</dt>
          <dd>{insights ? formatMinutes(insights.total_focus_mins) : '—'}</dd>
        </div>
      </dl>
      <div class="strip" aria-hidden="true">
        {#each strip as item (item.key)}
          <span class="strip-cell level-{item.level}" class:today={item.key === days[days.length - 1].key} title={item.full}></span>
        {/each}
      </div>
    </section>
  </div>

  {#if tip}
    <ChartTooltip x={tip.x} y={tip.y} title={tip.title} detail={tip.detail} />
  {/if}
</div>

<style>
  .trend {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 100%;
    padding: 16px 20px 20px;
  }

  .trend-head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px;
    padding: 2px 2px 0;
  }

  .eyebrow {
    font-size: var(--text-2xs);
    font-weight: 650;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  .trend-head h2 {
    margin-top: 3px;
    font-size: clamp(1.35rem, 2.4vw, 1.7rem);
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--color-foreground);
    line-height: 1.15;
  }

  .subtitle {
    margin-top: 3px;
    font-size: var(--text-xs);
    color: color-mix(in oklch, var(--color-foreground-darker) 82%, transparent);
  }

  .range-chip {
    flex-shrink: 0;
    padding: 4px 10px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: var(--text-2xs);
    font-weight: 500;
    letter-spacing: 0.03em;
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
  }

  .card-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .micro-label {
    font-size: var(--text-2xs);
    font-weight: 650;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  .card-hint {
    margin-top: 2px;
    font-size: var(--text-2xs);
    color: color-mix(in oklch, var(--color-foreground-darker) 68%, transparent);
  }

  .chart-card,
  .heat-card,
  .streak-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    padding: 14px 16px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    animation: card-in var(--dur-slow) var(--ease-out) backwards;
    animation-delay: 60ms;
  }

  .chart-wrap {
    position: relative;
    width: 100%;
  }

  .chart {
    display: block;
    width: 100%;
    height: auto;
    overflow: visible;
  }

  .chart-max {
    font-size: var(--text-2xs);
    color: color-mix(in oklch, var(--color-foreground-darker) 75%, transparent);
    font-variant-numeric: tabular-nums;
  }

  .grid-line {
    stroke: var(--stroke-1);
    stroke-width: 1;
    stroke-dasharray: 3 5;
  }

  .line {
    fill: none;
    stroke: var(--color-focus-round);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
    filter: drop-shadow(0 4px 12px color-mix(in oklch, var(--color-focus-round) 32%, transparent));
    stroke-dasharray: 2400;
    stroke-dashoffset: 2400;
    animation: draw-line 1200ms var(--ease-out) 120ms forwards;
  }

  .area {
    opacity: 0;
    animation: fade-in var(--dur-slower) var(--ease-out) 420ms forwards;
  }

  .today-dot {
    fill: var(--color-focus-round);
    stroke: var(--color-background);
    stroke-width: 1.6;
  }

  .today-rule {
    stroke: color-mix(in oklch, var(--color-focus-round) 32%, transparent);
    stroke-width: 1;
    stroke-dasharray: 2 4;
  }

  .x-label {
    fill: color-mix(in oklch, var(--color-foreground-darker) 72%, transparent);
    font-size: 10px;
    font-variant-numeric: tabular-nums;
    cursor: default;
  }

  .hit {
    fill: transparent;
    cursor: default;
  }

  .chart-empty {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: color-mix(in oklch, var(--color-foreground-darker) 70%, transparent);
    font-size: var(--text-sm);
    font-style: italic;
  }

  .lower {
    display: grid;
    grid-template-columns: minmax(0, 1.75fr) minmax(220px, 1fr);
    gap: 12px;
    align-items: stretch;
  }

  /* ── Time-of-day heatmap ── */
  .legend {
    display: inline-flex;
    align-items: center;
    gap: 3px;
  }

  .heat-month {
    margin-right: 7px;
    font-size: var(--text-2xs);
    color: color-mix(in oklch, var(--color-foreground-darker) 72%, transparent);
  }

  .legend-cell {
    width: 9px;
    height: 9px;
    border-radius: 2.5px;
  }

  .heat-body {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr);
    gap: 8px;
    align-items: stretch;
  }

  .heat-labels {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .heat-labels span {
    flex: 1;
    display: flex;
    align-items: center;
    font-size: 9px;
    letter-spacing: 0.01em;
    color: color-mix(in oklch, var(--color-foreground-darker) 68%, transparent);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .heat-grid {
    display: grid;
    grid-template-columns: repeat(30, minmax(0, 1fr));
    grid-template-rows: repeat(6, minmax(14px, 1fr));
    gap: 3px;
  }

  .cell {
    position: relative;
    display: grid;
    place-items: center;
    min-width: 0;
    border-radius: 3px;
    border: 1px solid transparent;
    cursor: default;
    transition:
      transform var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .cell:hover {
    transform: scale(1.18);
    border-color: color-mix(in oklch, var(--color-foreground) 35%, transparent);
    z-index: 1;
  }

  .cell.today {
    box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--color-accent) 55%, transparent);
  }

  .cell-dot {
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: color-mix(in oklch, var(--color-background) 65%, transparent);
  }

  .level-0 {
    background: color-mix(in oklch, var(--color-foreground) 5%, transparent);
  }
  .level-1 {
    background: color-mix(in oklch, var(--color-focus-round) 20%, transparent);
  }
  .level-2 {
    background: color-mix(in oklch, var(--color-focus-round) 40%, transparent);
  }
  .level-3 {
    background: color-mix(in oklch, var(--color-focus-round) 65%, transparent);
  }
  .level-4 {
    background: var(--color-focus-round);
  }

  .heat-foot {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr);
    gap: 8px;
    padding-left: 0;
  }

  .heat-foot-spacer {
    display: block;
  }

  .heat-days {
    display: grid;
    grid-template-columns: repeat(30, minmax(0, 1fr));
    gap: 3px;
  }

  .heat-days span {
    font-size: 8.5px;
    color: color-mix(in oklch, var(--color-foreground-darker) 62%, transparent);
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
  }

  /* ── Streak card ── */
  .streak-card {
    gap: 12px;
  }

  .streak-main {
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin-top: 2px;
  }

  .streak-value {
    font-size: clamp(2.6rem, 5vw, 3.4rem);
    font-weight: 750;
    line-height: 1;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground);
  }

  .streak-unit {
    font-size: var(--text-sm);
    color: var(--color-foreground-darker);
  }

  .streak-flame {
    display: inline-flex;
    margin-left: auto;
    width: 34px;
    height: 34px;
    place-items: center;
    border-radius: var(--radius-md);
    color: var(--color-long-round);
    background: color-mix(in oklch, var(--color-long-round) 14%, transparent);
    border: 1px solid color-mix(in oklch, var(--color-long-round) 22%, transparent);
  }

  .streak-facts {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 0 0;
    border-top: 1px solid var(--stroke-1);
  }

  .streak-facts > div {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
  }

  .streak-facts dt {
    font-size: var(--text-2xs);
    color: color-mix(in oklch, var(--color-foreground-darker) 72%, transparent);
  }

  .streak-facts dd {
    font-size: var(--text-xs);
    font-weight: 600;
    color: var(--color-foreground);
    font-variant-numeric: tabular-nums;
  }

  .strip {
    display: grid;
    grid-template-columns: repeat(30, minmax(0, 1fr));
    gap: 2px;
    margin-top: auto;
  }

  .strip-cell {
    height: 8px;
    border-radius: 2px;
  }

  .strip-cell.today {
    box-shadow: 0 0 0 1px color-mix(in oklch, var(--color-accent) 65%, transparent);
  }

  @keyframes draw-line {
    to {
      stroke-dashoffset: 0;
    }
  }

  @keyframes fade-in {
    to {
      opacity: 1;
    }
  }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-width: 820px) {
    .trend {
      padding: 14px 14px 18px;
    }

    .stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .lower {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .line,
    .area,
    .chart-card,
    .heat-card,
    .streak-card {
      animation: none;
    }

    .line {
      stroke-dashoffset: 0;
    }

    .area {
      opacity: 1;
    }
  }
</style>
