<script lang="ts">
  import type { Snippet } from 'svelte';

  type Tone = 'accent' | 'focus' | 'short' | 'long';

  interface Props {
    label: string;
    value: string;
    unit?: string;
    sub?: string;
    icon?: Snippet;
    tone?: Tone;
    delay?: number;
  }

  let { label, value, unit, sub, icon, tone = 'accent', delay = 0 }: Props = $props();
</script>

<article class="stat-card tone-{tone}" style="--delay: {delay}ms">
  {#if icon}
    <span class="icon" aria-hidden="true">{@render icon()}</span>
  {/if}
  <span class="body">
    <span class="label">{label}</span>
    <span class="value-row">
      <span class="value">{value}</span>
      {#if unit}<span class="unit">{unit}</span>{/if}
    </span>
    {#if sub}<span class="sub">{sub}</span>{/if}
  </span>
</article>

<style>
  .stat-card {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
    padding: 14px 16px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    animation: stat-card-in var(--dur-slow) var(--ease-out) backwards;
    animation-delay: var(--delay, 0ms);
    transition:
      transform var(--dur-base) var(--ease-out),
      box-shadow var(--dur-base) var(--ease-out),
      border-color var(--dur-base) var(--ease-out);
  }

  .stat-card:hover {
    transform: translateY(-2px);
    border-color: var(--stroke-2);
    box-shadow: var(--shadow-2);
  }

  .tone-focus {
    --tone: var(--color-focus-round);
  }
  .tone-accent {
    --tone: var(--color-accent);
  }
  .tone-short {
    --tone: var(--color-short-round);
  }
  .tone-long {
    --tone: var(--color-long-round);
  }

  .icon {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 36px;
    height: 36px;
    border-radius: var(--radius-md);
    color: var(--tone);
    background: color-mix(in oklch, var(--tone) 14%, transparent);
    border: 1px solid color-mix(in oklch, var(--tone) 20%, transparent);
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .label {
    font-size: var(--text-2xs);
    font-weight: 600;
    line-height: 1.2;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .value-row {
    display: flex;
    align-items: baseline;
    gap: 5px;
    min-width: 0;
  }

  .value {
    font-family: var(--font-ui);
    font-size: clamp(1.55rem, 3.1vw, 1.95rem);
    font-weight: 580;
    line-height: 1.05;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums lining-nums;
    color: var(--color-foreground);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .unit {
    font-size: var(--text-xs);
    font-weight: 500;
    color: var(--color-foreground-darker);
    white-space: nowrap;
  }

  .sub {
    font-size: var(--text-2xs);
    line-height: 1.3;
    color: color-mix(in oklch, var(--color-foreground-darker) 72%, transparent);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  @keyframes stat-card-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-width: 560px) {
    .stat-card {
      flex-direction: column;
      align-items: flex-start;
      gap: 8px;
      padding: 12px;
    }

    .icon {
      width: 30px;
      height: 30px;
    }

    .label {
      white-space: normal;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .stat-card {
      animation: none;
    }
    .stat-card:hover {
      transform: none;
    }
  }
</style>
