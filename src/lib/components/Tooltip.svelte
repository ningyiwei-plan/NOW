<script lang="ts">
  import { onDestroy } from 'svelte';

  interface Props {
    text: string;
    delay?: number;
    placement?: 'above' | 'below';
    children: import('svelte').Snippet;
  }

  let { text, delay = 260, placement = 'above', children }: Props = $props();

  let wrapper = $state<HTMLSpanElement | undefined>(undefined);
  let tooltip: HTMLSpanElement | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let visible = $state(false);

  const PAD = 8;

  function ensureElement() {
    if (tooltip) return;
    tooltip = document.createElement('span');
    tooltip.className = 'fw-tooltip';
    tooltip.id = 'fw-tooltip';
    tooltip.setAttribute('role', 'tooltip');
    document.body.appendChild(tooltip);
  }

  function position() {
    if (!wrapper || !tooltip) return;
    tooltip.textContent = text;
    tooltip.classList.remove('fw-visible', 'below');
    // Measure while hidden so width/height are available for clamping.
    const w = wrapper.getBoundingClientRect();
    const t = tooltip.getBoundingClientRect();
    const centerX = w.left + w.width / 2;

    let below = placement === 'below';
    if (!below && w.top - 10 - t.height < PAD) below = true;
    if (below && w.bottom + 10 + t.height > window.innerHeight - PAD) below = false;

    let top = below ? w.bottom + 8 : w.top - 8 - t.height;
    top = Math.max(PAD, Math.min(top, window.innerHeight - t.height - PAD));
    let left = Math.min(
      Math.max(PAD, centerX - t.width / 2),
      window.innerWidth - PAD - t.width
    );
    left = Math.max(PAD, left);

    tooltip.classList.toggle('below', below);
    tooltip.style.top = `${Math.round(top)}px`;
    tooltip.style.left = `${Math.round(left)}px`;
    tooltip.style.setProperty('--arrow-left', `${Math.round(centerX - left)}px`);
    tooltip.classList.add('fw-visible');
  }

  function show() {
    if (visible || timer !== undefined) return;
    const run = () => {
      timer = undefined;
      ensureElement();
      visible = true;
      position();
    };
    if (delay <= 0) run();
    else timer = setTimeout(run, delay);
  }

  function hide() {
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
    visible = false;
    tooltip?.classList.remove('fw-visible');
  }

  // Keep the live text in sync when the tooltip is already open.
  $effect(() => {
    if (visible && tooltip) {
      tooltip.textContent = text;
      position();
    }
  });

  onDestroy(() => {
    hide();
    tooltip?.remove();
    tooltip = undefined;
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span
  class="tooltip-wrapper"
  bind:this={wrapper}
  onpointerenter={show}
  onpointermove={show}
  onpointerleave={hide}
  aria-describedby={visible ? 'fw-tooltip' : undefined}
>
  {@render children()}
</span>

<style>
  .tooltip-wrapper {
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  /* The tooltip lives at <body> level so transformed/overflow-hidden parents
     (stage animations, sliding session actions) cannot clip or offset it. */
  :global(.fw-tooltip) {
    --tooltip-bg: color-mix(in oklch, var(--color-background-light) 88%, var(--color-background));
    position: fixed;
    z-index: 9999;
    max-width: 260px;
    width: max-content;
    padding: 7px 11px;
    border-radius: 8px;
    border: 1px solid color-mix(in oklch, var(--color-foreground) 12%, transparent);
    background: var(--tooltip-bg);
    color: var(--color-foreground);
    font-family: var(--font-ui);
    font-size: 0.75rem;
    font-weight: 500;
    line-height: 1.45;
    text-align: center;
    white-space: normal;
    pointer-events: none;
    visibility: hidden;
    opacity: 0;
    box-shadow:
      0 1px 2px color-mix(in oklch, black 20%, transparent),
      0 10px 28px color-mix(in oklch, black 26%, transparent);
    transition: opacity var(--dur-quick) var(--ease-out);
  }

  :global(.fw-tooltip.fw-visible) {
    visibility: visible;
    opacity: 1;
  }

  :global(.fw-tooltip)::after {
    content: '';
    position: absolute;
    top: 100%;
    left: var(--arrow-left, 50%);
    transform: translateX(-50%);
    border: 5px solid transparent;
    border-top-color: var(--tooltip-bg);
  }

  :global(.fw-tooltip.below)::after {
    top: auto;
    bottom: 100%;
    border-top-color: transparent;
    border-bottom-color: var(--tooltip-bg);
  }

  @media (prefers-reduced-motion: reduce) {
    :global(.fw-tooltip) {
      transition: none;
    }
  }
</style>
