<script lang="ts">
  import { goto } from '$app/navigation';
  import * as m from '$paraglide/messages.js';
  import { isMac } from '$lib/utils/platform';
</script>

<button
  type="button"
  class="back"
  class:macos={isMac}
  aria-label={m.focus_float_open()}
  title={m.focus_float_open()}
  onclick={() => goto('/')}
>
  <svg width="18" height="18" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="m14 5-7 7 7 7" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
  </svg>
</button>

<style>
  .back {
    position: absolute;
    left: 16px;
    top: 50%;
    margin-top: -16px;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: var(--color-foreground);
    cursor: pointer;
    transition: background-color var(--dur-quick) var(--ease-out);
  }

  .macos { left: 80px; }
  .back:hover { background-color: var(--surface-3); }
  .back:focus-visible { outline: 2px solid var(--color-accent); outline-offset: 2px; }

  @media (prefers-reduced-motion: no-preference) {
    .back svg { transition: transform var(--dur-quick) var(--ease-out); }
    .back:hover svg { transform: translateX(-2px); }
  }
</style>
