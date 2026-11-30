<script lang="ts">
  import '../../app.css';
  import { onMount } from 'svelte';
  import { getSettings, getThemes, onSettingsChanged, onThemesChanged } from '$lib/ipc';
  import { settings } from '$lib/stores/settings';
  import { applyAppearance, ensureActiveTheme } from '$lib/appearance';
  import { setLocale } from '$lib/locale.svelte.js';
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import type { UnlistenFn } from '@tauri-apps/api/event';
  import type { Theme } from '$lib/types';
  import { info, error as logError } from '@tauri-apps/plugin-log';
  import { createLocalShortcutHandler } from '$lib/utils/localShortcuts';

  import SettingsTitlebar from '$lib/components/settings/SettingsTitlebar.svelte';
  import TimerSection from '$lib/components/settings/sections/TimerSection.svelte';
  import AppearanceSection from '$lib/components/settings/sections/AppearanceSection.svelte';
  import NotificationsSection from '$lib/components/settings/sections/NotificationsSection.svelte';
  import ShortcutsSection from '$lib/components/settings/sections/ShortcutsSection.svelte';
  import SystemSection from '$lib/components/settings/sections/SystemSection.svelte';
  import AboutSection from '$lib/components/settings/sections/AboutSection.svelte';

  import * as m from '$paraglide/messages.js';

  type Section = 'timer' | 'appearance' | 'notifications' | 'shortcuts' | 'system' | 'about';

  const SECTIONS: { id: Section; label: () => string }[] = [
    { id: 'timer', label: m.nav_timer },
    { id: 'appearance', label: m.nav_appearance },
    { id: 'notifications', label: m.nav_notifications },
    { id: 'shortcuts', label: m.nav_shortcuts },
    { id: 'system', label: m.nav_system },
    { id: 'about', label: m.nav_about },
  ];

  let active = $state<Section>('timer');
  let nav = $state<HTMLElement | undefined>(undefined);
  /** Sliding selection pill in the sidebar (measured from the DOM). */
  let indicator = $state({ top: 0, height: 0, visible: false });

  // Local shortcut state for the settings window.
  let localVolume = $state(1.0);
  let preMuteVolume = $state(0.5);
  let isFullscreen = $state(false);

  function measureIndicator() {
    if (!nav) return;
    const index = SECTIONS.findIndex((section) => section.id === active);
    const button = nav.querySelectorAll<HTMLButtonElement>('.nav-item')[index];
    if (!button) return;
    indicator = {
      top: button.offsetTop,
      height: button.offsetHeight,
      visible: true,
    };
  }

  $effect(() => {
    // Track the active section so the pill glides after the DOM updates.
    active;
    measureIndicator();
  });

  onMount(() => {
    const cleanups: UnlistenFn[] = [];

    const resizeObserver = new ResizeObserver(() => measureIndicator());
    if (nav) resizeObserver.observe(nav);
    cleanups.push(() => resizeObserver.disconnect());

    // Mount local keyboard shortcut handler.
    const shortcutHandler = createLocalShortcutHandler({
      getSettings: () => $settings,
      getVolume: () => localVolume,
      setVolume: (v) => {
        localVolume = v;
      },
      getPreMuteVolume: () => preMuteVolume,
      setPreMuteVolume: (v) => {
        preMuteVolume = v;
      },
      getFullscreen: () => isFullscreen,
      setFullscreen: (v) => {
        isFullscreen = v;
      },
    });
    document.addEventListener('keydown', shortcutHandler);
    cleanups.push(() => document.removeEventListener('keydown', shortcutHandler));

    (async () => {
      let cachedThemes: Theme[] = [];
      try {
        cachedThemes = await getThemes();
        const s = await getSettings();
        settings.set(s);
        localVolume = s.volume;

        // Apply the stored locale on mount.
        setLocale(s.language);
        await info(`[settings] settings loaded, locale=${s.language}`);

        const osDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
        const activeTheme = await applyAppearance(s, cachedThemes, osDark);
        await info(`[settings] initialized, theme=${activeTheme?.name ?? 'none'}`);

        // Show the window now that the theme is applied (avoids white flash)
        await getCurrentWebviewWindow().show();
      } catch (e) {
        await logError(`[settings] initialization failed: ${e}`);
        throw e;
      }

      // Live OS color scheme changes — re-resolve only in auto mode.
      const mq = window.matchMedia('(prefers-color-scheme: dark)');
      const mqListener = async (e: MediaQueryListEvent) => {
        if ($settings.theme_mode !== 'auto') return;
        await applyAppearance($settings, cachedThemes, e.matches);
      };
      mq.addEventListener('change', mqListener);
      cleanups.push(() => mq.removeEventListener('change', mqListener));

      cleanups.push(
        await onSettingsChanged(async (updated) => {
          const prevLanguage = $settings.language;
          settings.set(updated);
          localVolume = updated.volume;
          if (updated.language !== prevLanguage) {
            setLocale(updated.language);
          }
          const dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
          cachedThemes = await ensureActiveTheme(updated, cachedThemes, dark);
          await applyAppearance(updated, cachedThemes, dark);
        }),
        await onThemesChanged(async (updated) => {
          cachedThemes = updated;
          const dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
          await applyAppearance($settings, updated, dark);
        })
      );
    })();

    return () => {
      for (const fn of cleanups) fn();
    };
  });
</script>

<div class="window">
  <SettingsTitlebar />

  <div class="body">
    <!-- Left sidebar navigation -->
    <aside class="sidebar">
      <nav bind:this={nav}>
        <span
          class="indicator"
          class:visible={indicator.visible}
          style:transform={`translateY(${indicator.top}px)`}
          style:height={`${indicator.height}px`}
          aria-hidden="true"
        ></span>
        {#each SECTIONS as section}
          <button
            class="nav-item"
            class:active={active === section.id}
            aria-current={active === section.id ? 'page' : undefined}
            onclick={() => {
              active = section.id;
            }}
          >
            {section.label()}
          </button>
        {/each}
      </nav>
    </aside>

    <!-- Right content area -->
    <main class="content">
      {#key active}
        <div class="content-inner">
          {#if active === 'timer'}
            <TimerSection />
          {:else if active === 'appearance'}
            <AppearanceSection />
          {:else if active === 'notifications'}
            <NotificationsSection />
          {:else if active === 'shortcuts'}
            <ShortcutsSection />
          {:else if active === 'system'}
            <SystemSection />
          {:else if active === 'about'}
            <AboutSection />
          {/if}
        </div>
      {/key}
    </main>
  </div>
</div>

<style>
  .window {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--color-background);
    animation: app-fade-in var(--motion-enter) both;
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  /* Sidebar */
  .sidebar {
    width: clamp(206px,22vw,266px);
    flex-shrink: 0;
    border-right: 1px solid var(--color-separator);
    background: color-mix(in oklch, var(--color-background-light) 46%, var(--color-background));
    overflow-y: auto;
    padding: 10px 8px;
  }

  .sidebar nav {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .indicator {
    position: absolute;
    inset-inline: 0;
    top: 0;
    border-radius: var(--radius-sm);
    background: color-mix(in oklch, var(--color-background-light) 82%, var(--color-background));
    border: 1px solid var(--color-separator);
    box-shadow:
      0 1px 2px color-mix(in oklch, black 10%, transparent),
      inset 0 1px 0 color-mix(in oklch, var(--color-foreground) 6%, transparent);
    opacity: 0;
    pointer-events: none;
    transition:
      transform var(--dur-slow) var(--ease-swift),
      height var(--dur-slow) var(--ease-swift),
      opacity var(--dur-base) var(--ease-out);
  }

  .indicator.visible {
    opacity: 1;
  }

  .nav-item {
    position: relative;
    z-index: 1;
    display: block;
    width: 100%;
    padding: 8px 12px;
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    text-align: left;
    font-size: 1rem;
    letter-spacing: 0.01em;
    color: var(--color-foreground-darker, var(--color-foreground));
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .nav-item:hover {
    color: var(--color-foreground);
  }

  .nav-item:active {
    transform: scale(0.985);
  }

  .nav-item.active {
    color: var(--color-foreground);
    font-weight: 600;
  }

  .nav-item:focus-visible {
    outline: 2px solid color-mix(in oklch, var(--color-accent) 65%, transparent);
    outline-offset: -1px;
  }

  /* Content */
  .content {
    flex: 1;
    overflow-y: auto;
    min-width: 0;
    background:
      radial-gradient(
        120% 80% at 80% -10%,
        color-mix(in oklch, var(--color-accent) 7%, transparent),
        transparent 60%
      ),
      var(--color-background);
  }

  .content-inner {
    padding:clamp(12px,2.4vw,32px);max-width:1050px;margin:auto;min-height:100%;
    animation: section-in var(--dur-slow) var(--ease-out) both;
  }

  @keyframes section-in {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .indicator,
    .content-inner {
      transition: none;
      animation: none;
    }
  }
  @media(max-width:600px) {
    .body {flex-direction:column}
    .sidebar {width:100%;overflow-x:auto;border-bottom:1px solid var(--stroke-1)}
    .sidebar nav {display:flex;flex-direction:row;width:max-content;padding:4px}
    .sidebar .indicator {display:none}
    .nav-item.active {background:var(--surface-3)}
    .content {min-height:0}
  }
</style>
