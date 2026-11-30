<script lang="ts">
  import { goto } from "$app/navigation";
  import WorkspaceBackButton from '$lib/components/WorkspaceBackButton.svelte';
  import { isMac } from '$lib/utils/platform';
  import * as m from '$paraglide/messages.js';

  function close() {
    void goto('/');
  }
</script>

<nav class="titlebar" class:macos={isMac} data-tauri-drag-region>
  <WorkspaceBackButton />
  <h1 class="title">{m.settings_title()}</h1>
  <!-- Hidden on macOS; the native traffic light close button handles this. -->
  {#if !isMac}
    <button class="btn-close" onclick={close} aria-label="Close" title="Close">
      <svg width="12" height="12" viewBox="0 0 12 12">
        <line
          x1="1.5"
          y1="1.5"
          x2="10.5"
          y2="10.5"
          stroke="currentColor"
          stroke-width="1.5"
          stroke-linecap="round"
        />
        <line
          x1="10.5"
          y1="1.5"
          x2="1.5"
          y2="10.5"
          stroke="currentColor"
          stroke-width="1.5"
          stroke-linecap="round"
        />
      </svg>
    </button>
  {/if}
</nav>

<style>
  .titlebar {
    height: 44px;
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    flex-shrink: 0;
    border-bottom: 1px solid var(--color-separator);
    background: linear-gradient(
      180deg,
      color-mix(in oklch, var(--color-background-light) 26%, transparent),
      transparent
    );
  }

  /* Shift the centered title right of the traffic lights on macOS. */
  .macos {
    padding-left: 72px;
  }

  .title {
    font-size: 0.72rem;
    font-weight: 650;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.78;
    pointer-events: none;
  }

  .btn-close {
    position: absolute;
    right: 10px;
    background: none;
    border: none;
    cursor: pointer;
    color: var(--color-foreground-darker, var(--color-foreground));
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    opacity: 0.8;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      opacity var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .btn-close:hover {
    color: color-mix(in oklch, var(--color-background) 88%, white);
    background: color-mix(in oklch, var(--color-focus-round) 82%, var(--color-background));
    opacity: 1;
  }

  .btn-close:active {
    transform: scale(0.93);
  }

  .btn-close:focus-visible {
    outline: 2px solid color-mix(in oklch, var(--color-accent) 65%, transparent);
    outline-offset: 1px;
  }
</style>
