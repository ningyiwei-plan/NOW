<script lang="ts">
  import { onMount } from 'svelte';
  import type { StatsSlice } from './chart-types';

  interface Props {
    rows: StatsSlice[];
    selected: number | null;
    onselect: (index: number | null) => void;
    centerValue: string;
    centerLabel: string;
    /** Accessible name for the chart (data itself lives in the table). */
    label: string;
  }

  let { rows, selected, onselect, centerValue, centerLabel, label }: Props = $props();

  const VIEW = 120;
  const CENTER = 60;
  const RADIUS = 44;
  /** Angular breathing room between slices, in percentage points of the ring. */
  const GAP = 1.3;

  let revealed = $state(false);

  onMount(() => {
    // Draw the ring in on first paint, then sweep each slice to its real length.
    const timer = setTimeout(() => {
      revealed = true;
    }, 40);
    return () => clearTimeout(timer);
  });

  interface Slice {
    row: StatsSlice;
    index: number;
    start: number;
    length: number;
  }

  const slices = $derived.by<Slice[]>(() => {
    const total = rows.reduce((sum, row) => sum + row.seconds, 0);
    const single = rows.length === 1;
    let offset = 0;
    return rows.map((row, index) => {
      const share = total > 0 ? (row.seconds / total) * 100 : 0;
      const start = offset + (single ? 0 : GAP / 2);
      offset += share;
      return {
        row,
        index,
        start,
        length: single ? 100 : Math.max(0, share - GAP),
      };
    });
  });

  function sliceStyle(slice: Slice): string {
    const length = revealed ? slice.length : 0;
    return `stroke: ${slice.row.color}; stroke-dasharray: ${length} ${Math.max(0, 100 - length)}; stroke-dashoffset: ${-slice.start};`;
  }
</script>

<div class="donut">
  <svg
    viewBox="0 0 {VIEW} {VIEW}"
    role="img"
    aria-label={label}
    onpointerleave={() => onselect(null)}
  >
    <g transform="rotate(-90 {CENTER} {CENTER})">
      <circle class="track" cx={CENTER} cy={CENTER} r={RADIUS}></circle>
      {#each slices as slice (slice.row.id)}
        <circle
          class="slice"
          class:dimmed={selected !== null && selected !== slice.index}
          class:active={selected === slice.index}
          cx={CENTER}
          cy={CENTER}
          r={RADIUS}
          pathLength="100"
          style={sliceStyle(slice)}
          aria-hidden="true"
          onpointerenter={() => onselect(slice.index)}
        ></circle>
      {/each}
    </g>
  </svg>

  <div class="center" aria-hidden="true">
    <span class="center-value">{centerValue}</span>
    <span class="center-label">{centerLabel}</span>
  </div>
</div>

<style>
  .donut {
    position: relative;
    width: min(182px, 100%);
    aspect-ratio: 1;
    flex-shrink: 0;
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
    overflow: visible;
  }

  .track {
    fill: none;
    stroke: color-mix(in oklch, var(--color-foreground) 7%, transparent);
    stroke-width: 14;
  }

  .slice {
    fill: none;
    stroke-width: 14;
    cursor: default;
    transition:
      stroke-dasharray var(--dur-slower) var(--ease-swift),
      stroke-dashoffset var(--dur-slower) var(--ease-swift),
      stroke-width var(--dur-base) var(--ease-out),
      opacity var(--dur-base) var(--ease-out);
  }

  .slice.dimmed {
    opacity: 0.26;
  }

  .slice.active {
    stroke-width: 18;
  }

  .center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    padding: 0 22%;
    text-align: center;
    pointer-events: none;
  }

  .center-value {
    font-family: var(--font-ui);
    font-size: clamp(0.95rem, 2.2vw, 1.12rem);
    font-weight: 700;
    line-height: 1.1;
    letter-spacing: -0.01em;
    font-variant-numeric: tabular-nums lining-nums;
    color: var(--color-foreground);
    white-space: nowrap;
  }

  .center-label {
    font-size: 8.5px;
    font-weight: 600;
    line-height: 1.25;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  @media (prefers-reduced-motion: reduce) {
    .slice {
      transition: none;
    }
  }
</style>
