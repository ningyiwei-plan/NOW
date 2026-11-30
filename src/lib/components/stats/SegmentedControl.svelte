<script lang="ts">
  import { onMount } from 'svelte';

  interface SegmentedItem {
    value: string;
    label: string;
  }

  interface Props {
    items: SegmentedItem[];
    value: string;
    onchange: (value: string) => void;
    /** Accessible name for the control group / tab list. */
    label: string;
    size?: 'lg' | 'sm';
    kind?: 'tabs' | 'filter';
    /** Panel id referenced by tabs via aria-controls. */
    panelId?: string;
  }

  let { items, value, onchange, label, size = 'sm', kind = 'filter', panelId }: Props = $props();

  let container = $state<HTMLDivElement | undefined>(undefined);
  let buttons = $state<(HTMLButtonElement | undefined)[]>([]);
  let ready = $state(false);
  let indicator = $state({ left: 0, top: 0, width: 0, height: 0 });

  function measure() {
    if (!container) return;
    const index = items.findIndex((item) => item.value === value);
    const button = buttons[index];
    if (!button) return;
    const containerRect = container.getBoundingClientRect();
    const rect = button.getBoundingClientRect();
    // Absolute children are positioned against the padding box, so subtract the
    // container border and add any internal scroll offset.
    indicator = {
      left: rect.left - containerRect.left - container.clientLeft + container.scrollLeft,
      top: rect.top - containerRect.top - container.clientTop + container.scrollTop,
      width: rect.width,
      height: rect.height,
    };
    ready = true;
  }

  onMount(() => {
    measure();
  });

  // Re-measure whenever the active value, the labels or the buttons change.
  $effect(() => {
    items;
    value;
    buttons;
    measure();
  });

  // Keep the pill aligned through resizes, font loading and locale changes.
  $effect(() => {
    if (!container) return;
    const observer = new ResizeObserver(() => measure());
    observer.observe(container);
    for (const button of buttons) {
      if (button) observer.observe(button);
    }
    return () => observer.disconnect();
  });

  function select(next: string) {
    if (next !== value) onchange(next);
  }

  function keydown(event: KeyboardEvent, index: number) {
    if (kind !== 'tabs') return;
    const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
    if (step === 0 || items.length === 0) return;
    event.preventDefault();
    const next = (index + step + items.length) % items.length;
    select(items[next].value);
    buttons[next]?.focus();
  }
</script>

<div
  class="segmented"
  class:lg={size === 'lg'}
  bind:this={container}
  role={kind === 'tabs' ? 'tablist' : 'group'}
  aria-label={label}
>
  {#if ready}
    <span
      class="indicator"
      aria-hidden="true"
      style="left: {indicator.left}px; top: {indicator.top}px; width: {indicator.width}px; height: {indicator.height}px"
    ></span>
  {/if}
  {#each items as item, index (item.value)}
    <button
      bind:this={buttons[index]}
      type="button"
      class="option"
      class:active={value === item.value}
      role={kind === 'tabs' ? 'tab' : undefined}
      aria-selected={kind === 'tabs' ? value === item.value : undefined}
      aria-pressed={kind === 'filter' ? value === item.value : undefined}
      aria-controls={kind === 'tabs' ? panelId : undefined}
      tabindex={kind === 'tabs' ? (value === item.value ? 0 : -1) : undefined}
      title={item.label}
      onclick={() => select(item.value)}
      onkeydown={(event) => keydown(event, index)}
    >
      {item.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 2px;
    max-width: 100%;
    padding: 3px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--stroke-1);
    background: var(--surface-inset);
    isolation: isolate;
  }

  .indicator {
    position: absolute;
    z-index: 0;
    border-radius: var(--radius-pill);
    border: 1px solid var(--stroke-2);
    background: var(--surface-2);
    box-shadow: var(--shadow-1);
    pointer-events: none;
    transition:
      left var(--dur-slow) var(--ease-swift),
      top var(--dur-slow) var(--ease-swift),
      width var(--dur-slow) var(--ease-swift),
      height var(--dur-slow) var(--ease-swift);
  }

  .option {
    position: relative;
    z-index: 1;
    flex: 0 1 auto;
    min-width: 0;
    max-width: 100%;
    padding: 6px 11px;
    border: none;
    border-radius: var(--radius-pill);
    background: none;
    color: var(--color-foreground-darker);
    font-family: var(--font-ui);
    font-size: var(--text-sm);
    font-weight: 500;
    line-height: 1;
    letter-spacing: 0.01em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .option.active {
    color: var(--color-foreground);
  }

  .option:not(.active):hover {
    color: var(--color-foreground);
    background: var(--color-hover);
  }

  .lg .option {
    padding: 7px 15px;
    font-size: var(--text-md);
  }

  .option:focus-visible {
    outline-offset: -1px;
  }

  @media (max-width: 480px) {
    .lg .option {
      padding: 7px 10px;
      font-size: var(--text-sm);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .indicator {
      transition: none;
    }
  }
</style>
