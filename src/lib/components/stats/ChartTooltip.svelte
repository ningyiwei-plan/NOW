<script lang="ts">
  import type { Action } from 'svelte/action';

  interface Props {
    /** Viewport x anchor (usually the centre of the hovered mark). */
    x: number;
    /** Viewport y anchor (usually the top edge of the hovered mark). */
    y: number;
    title: string;
    detail?: string;
  }

  let { x, y, title, detail }: Props = $props();

  let el = $state<HTMLDivElement | undefined>(undefined);
  let measured = $state({ width: 0, height: 0 });
  let positioned = $state(false);

  /** Render the chip at <body> level: `position: fixed` is relative to the
      nearest transformed ancestor, and the statistics pane animates with a
      transform — that used to offset the tooltip away from the hovered bar. */
  const portal: Action<HTMLElement> = (node) => {
    if (typeof document !== 'undefined') document.body.appendChild(node);
    return {
      destroy() {
        node.remove();
      },
    };
  };

  const PAD = 8;
  const OFFSET = 10;

  $effect(() => {
    // Track the props that influence the chip size before measuring it.
    x;
    y;
    title;
    detail;
    if (!el) return;
    measured = { width: el.offsetWidth, height: el.offsetHeight };
    positioned = true;
  });

  const above = $derived(y - measured.height - OFFSET >= PAD);
  const top = $derived(above ? y - measured.height - OFFSET : y + OFFSET);
  const left = $derived(
    Math.max(PAD, Math.min(x - measured.width / 2, window.innerWidth - measured.width - PAD))
  );
  const arrowX = $derived(Math.max(14, Math.min(x - left, measured.width - 14)));
</script>

<div
  bind:this={el}
  use:portal
  class="chart-tip"
  class:positioned
  class:below={!above}
  style="top: {top}px; left: {left}px; --arrow-x: {arrowX}px"
  role="tooltip"
>
  <span class="tip-title">{title}</span>
  {#if detail}
    <span class="tip-detail">{detail}</span>
  {/if}
</div>

<style>
  .chart-tip {
    position: fixed;
    z-index: 9999;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    max-width: 260px;
    padding: 8px 12px;
    border-radius: 9px;
    border: 1px solid var(--stroke-2);
    background: var(--surface-3);
    box-shadow: var(--shadow-pop);
    color: var(--color-foreground);
    pointer-events: none;
    white-space: nowrap;
    visibility: hidden;
    opacity: 0;
    transition: opacity var(--dur-quick) var(--ease-out);
    animation: tip-in var(--dur-quick) var(--ease-out) both;
  }

  .chart-tip.positioned {
    visibility: visible;
    opacity: 1;
  }

  .tip-title {
    font-size: 0.8125rem;
    font-weight: 600;
    line-height: 1.3;
    font-variant-numeric: tabular-nums;
  }

  .tip-detail {
    font-size: 0.75rem;
    line-height: 1.35;
    color: var(--color-foreground-darker);
    font-variant-numeric: tabular-nums;
  }

  /* Arrow pointing down — chip sits above the hovered mark. */
  .chart-tip::after {
    content: '';
    position: absolute;
    top: 100%;
    left: var(--arrow-x, 50%);
    transform: translateX(-50%);
    border: 5px solid transparent;
    border-top-color: var(--surface-3);
  }

  /* Arrow pointing up — chip sits below the hovered mark. */
  .chart-tip.below::after {
    top: auto;
    bottom: 100%;
    border-top-color: transparent;
    border-bottom-color: var(--surface-3);
  }

  @keyframes tip-in {
    from {
      opacity: 0;
      transform: translateY(2px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .chart-tip {
      animation: none;
    }
  }
</style>
