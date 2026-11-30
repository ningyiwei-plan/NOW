<script lang="ts">
  // A labelled toggle-switch row. Click anywhere on the row to toggle.
  import TooltipInfo from '$lib/components/TooltipInfo.svelte';

  interface Props {
    label: string;
    checked: boolean;
    description?: string;
    tooltip?: string;
    onclick: () => void;
  }

  let { label, checked, description, tooltip, onclick }: Props = $props();
</script>

<button class="row" {onclick}>
  <span class="text">
    <span class="label"
      >{label}{#if tooltip}<TooltipInfo text={tooltip} />{/if}</span
    >
    {#if description}
      <span class="desc">{description}</span>
    {/if}
  </span>
  <span class="toggle" class:on={checked} aria-checked={checked} role="switch"></span>
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 11px 20px;
    background: none;
    border: none;
    border-bottom: 1px solid var(--color-separator);
    cursor: pointer;
    text-align: left;
    gap: 16px;
    transition: background-color var(--dur-quick) var(--ease-out);
  }

  .row:hover {
    background: var(--color-hover);
  }

  .row:active {
    background: var(--color-active);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .label {
    font-size: 0.8125rem;
    color: var(--color-foreground);
    letter-spacing: 0.01em;
  }

  .desc {
    font-size: 0.7rem;
    color: var(--color-foreground-darker, var(--color-foreground));
    letter-spacing: 0.01em;
    opacity: 0.72;
    line-height: 1.4;
  }

  /* macOS-style pill switch with a spring knob. */
  .toggle {
    position: relative;
    width: 38px;
    height: 22px;
    flex-shrink: 0;
    border-radius: var(--radius-pill);
    background: color-mix(in oklch, var(--color-foreground) 20%, transparent);
    box-shadow: inset 0 1px 2px color-mix(in oklch, black 14%, transparent);
    transition:
      background-color var(--dur-base) var(--ease-out),
      box-shadow var(--dur-base) var(--ease-out);
  }

  .toggle::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--color-background);
    box-shadow:
      0 1px 2px color-mix(in oklch, black 26%, transparent),
      0 0.5px 0 color-mix(in oklch, black 16%, transparent);
    transition: transform var(--dur-base) var(--ease-spring);
  }

  .toggle.on {
    background: var(--color-accent);
    box-shadow:
      inset 0 1px 2px color-mix(in oklch, black 10%, transparent),
      0 0 0 1px color-mix(in oklch, var(--color-accent) 30%, transparent);
  }

  .toggle.on::after {
    transform: translateX(16px);
  }

  .row:focus-visible .toggle {
    outline: 2px solid color-mix(in oklch, var(--color-accent) 70%, transparent);
    outline-offset: 3px;
  }

  @media (prefers-reduced-motion: reduce) {
    .toggle::after {
      transition: none;
    }
  }
</style>
