<script lang="ts">
  import type { HeatmapStats, HeatmapEntry } from '$lib/types';
  import * as m from '$paraglide/messages.js';
  import { getLocale } from '$paraglide/runtime.js';
  import StatCard from './StatCard.svelte';
  import ChartTooltip from './ChartTooltip.svelte';

  let { heatmap }: { heatmap: HeatmapStats | null } = $props();

  // Heatmap grid geometry, in SVG user units. 12/3/3.2 matches the dense
  // GitHub-style rhythm used by the dashboard references (13px cells, 4px gap).
  const CELL = 12;
  const GAP = 3;
  const STRIDE = CELL + GAP;
  const DAYS = 7;
  const GRID_H = DAYS * STRIDE - GAP;
  const LEFT_OFFSET = 30;
  const MONTH_LABEL_H = 18;

  const locale = $derived(getLocale());
  const monthFormatter = $derived(new Intl.DateTimeFormat(locale, { month: 'short' }));
  const weekdayFormatter = $derived(new Intl.DateTimeFormat(locale, { weekday: 'short' }));
  const dateFormatter = $derived(
    new Intl.DateTimeFormat(locale, { month: 'short', day: 'numeric', year: 'numeric' })
  );

  const monthNames: string[] = $derived(
    Array.from({ length: 12 }, (_, month) => monthFormatter.format(new Date(2000, month, 1)))
  );
  // Row labels: Mon (row 1), Wed (row 3), Fri (row 5) — reference dates landing on those days.
  const rowLabels: Record<number, string> = $derived({
    1: weekdayFormatter.format(new Date(2000, 0, 3)),
    3: weekdayFormatter.format(new Date(2000, 0, 5)),
    5: weekdayFormatter.format(new Date(2000, 0, 7)),
  });

  // Year navigation state.
  const currentYear = new Date().getFullYear();
  let selectedYear = $state(currentYear);

  // Earliest year with recorded sessions (determines how far back the user can navigate).
  const firstYear = $derived.by(() => {
    if (!heatmap || heatmap.entries.length === 0) return currentYear;
    return Number(heatmap.entries[0].date.slice(0, 4));
  });

  interface GridCell {
    date: string;
    count: number;
    level: 0 | 1 | 2 | 3;
    dimmed: boolean; // future or out-of-year
  }

  interface MonthLabel {
    x: number;
    label: string;
  }

  function fmtDate(date: Date): string {
    return [
      date.getFullYear(),
      String(date.getMonth() + 1).padStart(2, '0'),
      String(date.getDate()).padStart(2, '0'),
    ].join('-');
  }

  function buildGridForYear(
    year: number,
    entries: HeatmapEntry[]
  ): { grid: GridCell[][]; months: MonthLabel[]; weekCount: number } {
    const byDate = new Map(entries.map((entry) => [entry.date, entry.count]));

    const today = new Date();
    today.setHours(0, 0, 0, 0);

    // Grid start: Sunday on or before Jan 1 of the selected year.
    const jan1 = new Date(year, 0, 1);
    const gridStart = new Date(jan1);
    gridStart.setDate(jan1.getDate() - jan1.getDay());

    // Grid end: Saturday on or after Dec 31 of the selected year.
    const dec31 = new Date(year, 11, 31);
    const gridEnd = new Date(dec31);
    gridEnd.setDate(dec31.getDate() + (6 - dec31.getDay()));

    const msPerWeek = 7 * 24 * 60 * 60 * 1000;
    const weekCount = Math.round((gridEnd.getTime() - gridStart.getTime()) / msPerWeek) + 1;

    const grid: GridCell[][] = [];
    const months: MonthLabel[] = [];
    let lastMonth = -1;

    for (let week = 0; week < weekCount; week++) {
      const column: GridCell[] = [];
      for (let day = 0; day < DAYS; day++) {
        const date = new Date(gridStart);
        date.setDate(gridStart.getDate() + week * DAYS + day);
        const dateStr = fmtDate(date);
        const count = byDate.get(dateStr) ?? 0;
        const dimmed = date > today || date.getFullYear() !== year;
        const level: 0 | 1 | 2 | 3 =
          dimmed || count === 0 ? 0 : count <= 3 ? 1 : count <= 7 ? 2 : 3;
        column.push({ date: dateStr, count, level, dimmed });
      }

      // Month label when the first cell of the week belongs to the selected year
      // and starts a new month.
      const firstDate = new Date(column[0].date + 'T00:00:00');
      const month = firstDate.getMonth();
      if (firstDate.getFullYear() === year && month !== lastMonth) {
        months.push({ x: week * STRIDE, label: monthNames[month] });
        lastMonth = month;
      }

      grid.push(column);
    }

    return { grid, months, weekCount };
  }

  function fmtHours(hours: number): string {
    return hours >= 1000 ? `${(hours / 1000).toFixed(1)}k` : String(hours);
  }

  function roundsText(count: number): string {
    const word = m.stats_rounds().toLowerCase();
    return count === 1 ? word.replace(/s$/, '') : word;
  }

  function cellDate(date: string): Date {
    return new Date(date + 'T00:00:00');
  }

  const LEVEL_FILL = ['var(--heat-0)', 'var(--heat-1)', 'var(--heat-2)', 'var(--heat-3)'] as const;

  // Tooltip — viewport-fixed so it escapes SVG / overflow clipping.
  interface Tip {
    x: number;
    y: number;
    title: string;
    detail: string;
  }
  let tooltip = $state<Tip | null>(null);

  function showTooltip(event: PointerEvent, cell: GridCell) {
    if (cell.dimmed) {
      tooltip = null;
      return;
    }
    const rect = (event.currentTarget as SVGRectElement).getBoundingClientRect();
    tooltip = {
      x: rect.left + rect.width / 2,
      y: rect.top - 2,
      title: dateFormatter.format(cellDate(cell.date)),
      detail:
        cell.count === 0 ? m.stats_no_sessions_today() : `${cell.count} ${roundsText(cell.count)}`,
    };
  }

  const { grid, months, weekCount } = $derived.by(() => {
    if (!heatmap) {
      return { grid: [] as GridCell[][], months: [] as MonthLabel[], weekCount: 52 };
    }
    return buildGridForYear(selectedYear, heatmap.entries);
  });

  const GRID_W = $derived(weekCount * STRIDE - GAP);
  const SVG_W = $derived(LEFT_OFFSET + GRID_W);
  const SVG_H = MONTH_LABEL_H + GRID_H;

  const hasData = $derived(heatmap !== null && heatmap.total_rounds > 0);

  function changeYear(delta: number) {
    tooltip = null;
    selectedYear = Math.min(currentYear, Math.max(firstYear, selectedYear + delta));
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
  {#if heatmap === null}
    <div class="heat-card skeleton-card" aria-busy="true">
      <div class="heat-head">
        <span class="skeleton sk-year"></span>
        <span class="skeleton sk-legend"></span>
      </div>
      <div class="heat-body">
        <span class="skeleton sk-grid"></span>
      </div>
    </div>
    <div class="totals">
      {#each [0, 1, 2] as index (index)}
        <div class="skeleton-card">
          <span class="skeleton sk-label"></span>
          <span class="skeleton sk-value"></span>
        </div>
      {/each}
    </div>
    <span class="sr-only" role="status">{m.stats_loading()}</span>
  {:else}
    <div class="heat-card">
      <div class="heat-head">
        <div class="year-nav">
          <button
            type="button"
            class="year-btn"
            onclick={() => changeYear(-1)}
            disabled={selectedYear <= firstYear}
            aria-label={m.stats_prev_year()}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" fill="none" aria-hidden="true">
              <polyline
                points="9,2.5 4.5,7 9,11.5"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </button>
          <span class="year-label">{selectedYear}</span>
          <button
            type="button"
            class="year-btn"
            onclick={() => changeYear(1)}
            disabled={selectedYear >= currentYear}
            aria-label={m.stats_next_year()}
          >
            <svg width="14" height="14" viewBox="0 0 14 14" fill="none" aria-hidden="true">
              <polyline
                points="5,2.5 9.5,7 5,11.5"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </button>
        </div>

        <div class="legend">
          <span class="legend-label">{m.stats_legend_less()}</span>
          {#each [0, 1, 2, 3] as level (level)}
            <span class="legend-cell" style="background: {LEVEL_FILL[level]}"></span>
          {/each}
          <span class="legend-label">{m.stats_legend_more()}</span>
        </div>
      </div>

      <div class="heat-body">
        <svg
          width={SVG_W}
          height={SVG_H}
          viewBox="0 0 {SVG_W} {SVG_H}"
          class="heatmap-svg"
          role="img"
          aria-label="{m.stats_title()} {selectedYear}"
          onpointerleave={() => (tooltip = null)}
        >
          {#each months as month (month.x)}
            <text x={LEFT_OFFSET + month.x} y="11" class="month-label">{month.label}</text>
          {/each}

          {#each Object.entries(rowLabels) as [rowIndex, rowLabel] (rowIndex)}
            <text
              x={LEFT_OFFSET - 5}
              y={MONTH_LABEL_H + Number(rowIndex) * STRIDE + CELL / 2 + 3.5}
              text-anchor="end"
              class="dow-label">{rowLabel}</text
            >
          {/each}

          {#each grid as column, week (week)}
            {#each column as cell, day (cell.date)}
              {@const x = LEFT_OFFSET + week * STRIDE}
              {@const y = MONTH_LABEL_H + day * STRIDE}
              <rect
                {x}
                {y}
                width={CELL}
                height={CELL}
                rx="3.2"
                style="fill: {LEVEL_FILL[cell.level]}"
                class="cell"
                class:cell-dimmed={cell.dimmed}
                role="img"
                aria-label="{dateFormatter.format(cellDate(cell.date))}: {cell.count} {roundsText(
                  cell.count
                )}"
                onpointerenter={(event) => showTooltip(event, cell)}
              />
            {/each}
          {/each}
        </svg>

        {#if !hasData}
          <div class="empty-overlay">
            <span class="empty-chip">{m.stats_empty_history()}</span>
          </div>
        {/if}
      </div>
    </div>

    <div class="totals">
      <StatCard
        label={m.stats_total_rounds()}
        value={heatmap.total_rounds.toLocaleString()}
        tone="focus"
        icon={roundsIcon}
      />
      <StatCard
        label={m.stats_focus_hours()}
        value={fmtHours(heatmap.total_hours)}
        tone="accent"
        icon={clockIcon}
        delay={60}
      />
      <StatCard
        label={m.stats_best_streak()}
        value={heatmap.longest_streak > 0 ? String(heatmap.longest_streak) : '—'}
        unit={heatmap.longest_streak > 0 ? m.stats_days() : undefined}
        tone="long"
        icon={flameIcon}
        delay={120}
      />
    </div>

    {#if tooltip}
      <ChartTooltip x={tooltip.x} y={tooltip.y} title={tooltip.title} detail={tooltip.detail} />
    {/if}
  {/if}
</div>

<style>
  .view {
    --heat-0: color-mix(in oklch, var(--color-foreground) 7%, transparent);
    --heat-1: color-mix(in oklch, var(--color-focus-round) 20%, var(--surface-1));
    --heat-2: color-mix(in oklch, var(--color-focus-round) 45%, var(--surface-1));
    --heat-3: var(--color-focus-round);
    display: flex;
    flex-direction: column;
    gap: 12px;
    height: auto;
    min-height: 0;
    padding: 14px 20px 16px;
  }

  /* ── Heatmap card ─────────────────────────────────────────── */
  .heat-card,
  .skeleton-card {
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
  }

  .heat-card {
    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    /* Size the card to the heatmap instead of stretching it to the viewport;
       a full remaining-height card left a small map floating in a huge frame. */
    flex: 0 0 auto;
    width: 100%;
    min-height: 0;
    gap: 12px;
    padding: 16px 18px 18px;
  }

  .heat-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-shrink: 0;
  }

  .year-nav {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .year-btn {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-foreground-darker);
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .year-btn:hover:not(:disabled) {
    color: var(--color-foreground);
    background: var(--surface-inset);
    border-color: var(--stroke-1);
  }

  .year-btn:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .year-label {
    min-width: 3.4em;
    text-align: center;
    font-family: var(--font-ui);
    font-size: var(--text-md);
    font-weight: 600;
    letter-spacing: 0.01em;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground);
  }

  .heat-body {
    position: relative;
    display: block;
    flex: none;
    min-height: 0;
    overflow-x: auto;
    overflow-y: hidden;
    padding-bottom: 2px;
  }

  .heatmap-svg {
    display: block;
    width: 100%;
    min-width: 540px;
    height: auto;
    overflow: visible;
  }

  .cell {
    cursor: default;
    transition:
      opacity 0.12s var(--ease-out),
      stroke 0.12s var(--ease-out);
  }

  .cell:hover:not(.cell-dimmed) {
    stroke: color-mix(in oklch, var(--color-foreground) 45%, transparent);
    stroke-width: 1.2;
  }

  .cell-dimmed {
    opacity: 0.24;
  }

  .month-label {
    fill: var(--color-foreground-darker);
    font-size: 9px;
    font-weight: 500;
    letter-spacing: 0.02em;
    cursor: default;
  }

  .dow-label {
    fill: var(--color-foreground-darker);
    font-size: 8px;
    letter-spacing: 0.02em;
    cursor: default;
  }

  /* ── Legend ───────────────────────────────────────────────── */
  .legend {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .legend-label {
    font-size: 9px;
    font-weight: 500;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
    padding: 0 2px;
  }

  .legend-cell {
    width: 10px;
    height: 10px;
    border-radius: 3px;
  }

  /* ── Lifetime totals ──────────────────────────────────────── */
  .totals {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    flex-shrink: 0;
    width: 100%;
  }

  /* ── Empty overlay ────────────────────────────────────────── */
  .empty-overlay {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    border-radius: var(--radius-md);
    background: color-mix(in oklch, var(--surface-1) 72%, transparent);
    pointer-events: none;
  }

  .empty-chip {
    padding: 7px 14px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--stroke-1);
    background: var(--surface-2);
    box-shadow: var(--shadow-1);
    font-size: var(--text-sm);
    color: color-mix(in oklch, var(--color-foreground-darker) 88%, transparent);
  }

  /* ── Loading skeleton ─────────────────────────────────────── */
  .skeleton-card {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
  }

  .skeleton {
    display: block;
    border-radius: var(--radius-sm);
    background: linear-gradient(
      100deg,
      var(--surface-inset) 32%,
      var(--surface-2) 50%,
      var(--surface-inset) 68%
    );
    background-size: 220% 100%;
    animation: skeleton-shimmer 1.4s var(--ease-out) infinite;
  }

  .sk-year {
    width: 96px;
    height: 22px;
  }

  .sk-legend {
    width: 128px;
    height: 12px;
    margin-left: auto;
  }

  .sk-grid {
    flex: 1;
    width: 100%;
    min-height: 86px;
    border-radius: var(--radius-md);
  }

  .sk-label {
    width: 62%;
    height: 10px;
  }

  .sk-value {
    width: 44%;
    height: 26px;
    margin-top: auto;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
    border: 0;
  }

  @keyframes skeleton-shimmer {
    from {
      background-position: 120% 0;
    }
    to {
      background-position: -120% 0;
    }
  }

  @media (max-width: 620px) {
    .heat-body {
      justify-content: flex-start;
      overflow-x: auto;
      overflow-y: hidden;
    }

    .heatmap-svg {
      max-width: none;
    }
  }

  @media (max-width: 560px) {
    .view {
      padding: 12px 12px 14px;
      gap: 10px;
    }

    .heat-card {
      padding: 12px;
    }

    .totals {
      gap: 8px;
    }

    .legend-label {
      font-size: 8px;
    }

    .legend-cell {
      width: 8px;
      height: 8px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .skeleton {
      animation: none;
    }
  }
</style>
