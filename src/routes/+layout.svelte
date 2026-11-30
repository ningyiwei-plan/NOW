<script lang="ts">
  import WorkspaceWindow from '$lib/components/WorkspaceWindow.svelte';
  import { page } from '$app/stores';
  import { onMount } from 'svelte';

  onMount(() => {
    const disableContextMenu = (event: MouseEvent) => {
      event.preventDefault();
    };

    document.addEventListener('contextmenu', disableContextMenu, { capture: true });

    return () => {
      document.removeEventListener('contextmenu', disableContextMenu, { capture: true });
    };
  });
</script>

<!-- The wallpaper layer lives inside the layout so every page shares the same
     background stack. When no custom image is configured it stays invisible and
     each window keeps its themed background. -->
<div class="app-shell">
  <div class="app-wallpaper" aria-hidden="true"></div>
  <div class="app-content">
    {#if !$page.url.pathname.startsWith('/focus-overlay')}
      <div class="workspace-window" hidden={$page.url.pathname !== '/'}><WorkspaceWindow /></div>
    {/if}
    <slot />
  </div>
</div>

<style>
  .app-shell {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }

  .app-wallpaper {
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    opacity: 0;
    background-image: var(--app-bg-image);
    background-size: cover;
    background-position: center;
    background-repeat: no-repeat;
    transition: opacity 220ms var(--ease-out);
  }

  .app-wallpaper::after {
    content: '';
    position: absolute;
    inset: 0;
    /* Darken the photo instead of tinting it with the theme colour: a light
       theme would otherwise wash a dark photo into a flat grey field. */
    background: color-mix(in oklch, black var(--app-bg-dim), transparent);
  }

  :global(html.has-bg-image) .app-wallpaper {
    opacity: 1;
  }

  .app-content {
    position: relative;
    z-index: 1;
    width: 100%;
    height: 100%;
  }

  .workspace-window {
    height: 100%;
    width: 100%;
  }

  @media (prefers-reduced-motion: reduce) {
    .app-wallpaper {
      transition: none;
    }
  }
</style>
