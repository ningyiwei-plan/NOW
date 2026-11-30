<script lang="ts">
  import { goto } from "$app/navigation";
  import '../../app.css';
  import { onMount } from 'svelte';
  import {
    getSettings,
    getThemes,
    onSettingsChanged,
    onThemesChanged,
    onRoundChange,
    onSessionsCleared,
    statsGetDetailed,
    statsGetHeatmap,
    statsGetInsights,
  } from '$lib/ipc';
  import { settings } from '$lib/stores/settings';
  import { applyAppearance, ensureActiveTheme } from '$lib/appearance';
  import { setLocale } from '$lib/locale.svelte.js';
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import { isMac } from '$lib/utils/platform';
  import type { UnlistenFn } from '@tauri-apps/api/event';
  import type {
    DetailedStats,
    HeatmapStats,
    InsightStats,
    StatsMetric,
    Theme,
  } from '$lib/types';
  import * as m from '$paraglide/messages.js';
  import { info, error as logError } from '@tauri-apps/plugin-log';

  import SegmentedControl from '$lib/components/stats/SegmentedControl.svelte';
  import WorkspaceBackButton from '$lib/components/WorkspaceBackButton.svelte';
  import DailyView from '$lib/components/stats/DailyView.svelte';
  import WeeklyView from '$lib/components/stats/WeeklyView.svelte';
  import YearlyView from '$lib/components/stats/YearlyView.svelte';
  import CollectionView from '$lib/components/stats/CollectionView.svelte';
  import TrendView from '$lib/components/stats/TrendView.svelte';

  type Tab = 'today' | 'week' | 'trend' | 'alltime' | 'collections';

  const METRIC_STORAGE_KEY = 'stats-metric';

  let activeTab = $state<Tab>('today');
  let detailed = $state<DetailedStats | null>(null);
  let heatmap = $state<HeatmapStats | null>(null);
  let heatmapLoaded = $state(false);
  let insights = $state<InsightStats | null>(null);
  let maximized = $state(false);
  /** Whether the Today/Week views chart completed rounds or focus duration. */
  let metric = $state<StatsMetric>('rounds');

  function minimize() {
    void getCurrentWebviewWindow().minimize();
  }

  function toggleMaximize() {
    void getCurrentWebviewWindow().toggleMaximize();
  }

  const tabs = $derived([
    { value: 'today', label: m.stats_tab_today() + ' · ' + m.stats_tab_week() },
    { value: 'alltime', label: m.stats_tab_alltime() },
    { value: 'collections', label: m.focus_analysis() },
  ]);
  const activeLabel = $derived(tabs.find((tab) => tab.value === activeTab)?.label ?? '');

  // Compact switch shown only on the Today · Week tab, charting either the
  // number of completed rounds or the focus duration per bucket.
  const metricTabs = $derived([
    { value: 'rounds', label: m.stats_metric_rounds() },
    { value: 'duration', label: m.stats_metric_duration() },
  ]);

  function handleMetricChange(value: string) {
    metric = value === 'duration' ? 'duration' : 'rounds';
    try {
      localStorage.setItem(METRIC_STORAGE_KEY, metric);
    } catch {
      // Storage may be unavailable (private mode) — keep the in-memory choice.
    }
  }

  function restoreMetric() {
    try {
      const stored = localStorage.getItem(METRIC_STORAGE_KEY);
      if (stored === 'rounds' || stored === 'duration') metric = stored;
    } catch {
      // Storage may be unavailable — fall back to the default metric.
    }
  }

  async function switchTab(tab: Tab) {
    activeTab = tab;
    if (tab === 'alltime' && !heatmapLoaded) {
      try {
        heatmap = await statsGetHeatmap();
        heatmapLoaded = true;
      } catch (e) {
        await logError(`[stats] failed to load heatmap: ${e}`);
      }
    }
  }

  function handleTabChange(value: string) {
    void switchTab(value as Tab);
  }

  function close() {
    void goto('/');
  }

  onMount(() => {
    restoreMetric();
    const cleanups: UnlistenFn[] = [];
    const win = getCurrentWebviewWindow();
    void win.isMaximized().then((value) => (maximized = value));
    const unlistenResize = win.onResized(async () => {
      maximized = await win.isMaximized();
    });
    cleanups.push(() => void unlistenResize.then((fn) => fn()).catch(() => {}));

    (async () => {
      let cachedThemes: Theme[] = [];
      try {
        cachedThemes = await getThemes();
        const s = await getSettings();
        settings.set(s);
        setLocale(s.language);
        await info(`[stats] settings loaded, locale=${s.language}`);

        const osDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
        const activeTheme = await applyAppearance(s, cachedThemes, osDark);

        // Show window immediately after theme is applied
        await getCurrentWebviewWindow().show();

        const [detailedStats, insightStats] = await Promise.all([
          statsGetDetailed(),
          statsGetInsights(),
        ]);
        detailed = detailedStats;
        insights = insightStats;
        await info(`[stats] initialized, theme=${activeTheme?.name ?? 'none'}`);
      } catch (e) {
        await logError(`[stats] initialization failed: ${e}`);
        throw e;
      }

      cleanups.push(
        await onRoundChange(async () => {
          try {
            const [detailedStats, insightStats] = await Promise.all([
              statsGetDetailed(),
              statsGetInsights(),
            ]);
            detailed = detailedStats;
            insights = insightStats;
            if (heatmapLoaded) heatmap = await statsGetHeatmap();
          } catch (e) {
            await logError(`[stats] failed to refresh stats after round change: ${e}`);
          }
        }),
        await onSessionsCleared(async () => {
          try {
            const [detailedStats, insightStats] = await Promise.all([
              statsGetDetailed(),
              statsGetInsights(),
            ]);
            detailed = detailedStats;
            insights = insightStats;
            if (heatmapLoaded) heatmap = await statsGetHeatmap();
          } catch (e) {
            await logError(`[stats] failed to refresh stats after session clear: ${e}`);
          }
        }),
        await onSettingsChanged(async (updated) => {
          const prevLanguage = $settings.language;
          settings.set(updated);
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
  <!-- Titlebar -->
  <nav class="titlebar" class:macos={isMac} data-tauri-drag-region>
    <WorkspaceBackButton />
    <span class="titlebar-label">{m.stats_title()}</span>
    {#if !isMac}
      <div class="titlebar-controls">
        <button type="button" class="btn-win" onclick={minimize} aria-label="Minimize" title="Minimize">
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
            <line
              x1="1"
              y1="6"
              x2="11"
              y2="6"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
            />
          </svg>
        </button>
        <button
          type="button"
          class="btn-win"
          onclick={toggleMaximize}
          aria-label={maximized ? 'Restore' : 'Maximize'}
          title={maximized ? 'Restore' : 'Maximize'}
        >
          {#if maximized}
            <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
              <rect
                x="3"
                y="1"
                width="8"
                height="8"
                rx="1.5"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
              />
              <path
                d="M1 4 L1 11 L8 11"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          {:else}
            <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
              <rect
                x="1.5"
                y="1.5"
                width="9"
                height="9"
                rx="2"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
              />
            </svg>
          {/if}
        </button>
        <button type="button" class="btn-win close" onclick={close} aria-label="Close" title="Close">
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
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
      </div>
    {/if}
  </nav>

  <!-- Slim header: segmented tab bar with animated indicator -->
  <header class="header">
    <SegmentedControl
      items={tabs}
      value={activeTab}
      onchange={handleTabChange}
      label={m.stats_title()}
      size="lg"
      kind="tabs"
      panelId="stats-panel"
    />
    {#if activeTab === 'today'}
      <SegmentedControl
        items={metricTabs}
        value={metric}
        onchange={handleMetricChange}
        label={`${m.stats_rounds()} / ${m.stats_focus_time()}`}
        size="sm"
      />
    {/if}
  </header>

  <!-- Content -->
  <div id="stats-panel" class="content" role="tabpanel" aria-label={activeLabel}>
    {#key activeTab}
      <div class="pane">
        {#if activeTab === 'today'}
          <DailyView today={detailed?.today ?? null} {metric} />
          <h2>{m.stats_tab_week()}</h2>
          <WeeklyView
            week={detailed?.week ?? null}
            streak={detailed?.streak ?? null}
            {metric}
          />

        {:else if activeTab === 'alltime'}
          <YearlyView {heatmap} />
          <TrendView {insights} />
        {:else}
          <CollectionView />
        {/if}
      </div>
    {/key}
  </div>
</div>

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: var(--color-background);
    color: var(--color-foreground);
    animation: app-fade-in var(--motion-enter) both;
    overflow: hidden;
    cursor: default;
  }

  /* ── Titlebar ──────────────────────────────────────────── */
  .titlebar {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    height: 44px;
    padding: 0 96px;
  }

  .titlebar.macos {
    padding: 0 16px 0 124px;
  }

  .titlebar-label {
    font-family: var(--font-ui);
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
    pointer-events: none;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .titlebar-controls {
    position: absolute;
    top: 9px;
    right: 10px;
    display: flex;
    gap: 2px;
  }

  .btn-win {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--color-foreground-darker);
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  .btn-win:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-1);
  }

  .btn-win.close:hover {
    color: color-mix(in oklch, var(--color-background) 88%, white);
    background: color-mix(in oklch, var(--color-focus-round) 82%, var(--color-background));
    border-color: transparent;
  }

  .btn-win:active {
    transform: scale(0.94);
  }

  /* ── Header / tabs ─────────────────────────────────────── */
  .header {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 6px 12px;
    flex-shrink: 0;
    min-height: 48px;
    padding: 5px 20px;
    background: var(--surface-1);
    border-bottom: 1px solid var(--stroke-1);
  }

  /* ── Content ───────────────────────────────────────────── */
  .content {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
    background: var(--surface-1);
  }

  .pane {
    width:min(100%,1160px);margin:0 auto;
    height:auto;
    min-height: 0;
    animation: pane-in var(--dur-slow) var(--ease-swift) both;
  }

  .pane h2 {font-size:var(--text-sm);padding:10px 24px;margin:0;color:var(--color-foreground-darker)}
  @keyframes pane-in {
    from {
      opacity: 0;
      transform: translateY(7px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-width: 560px) {
    .titlebar {
      padding: 0 96px 0 56px;
    }

    .titlebar.macos {
      padding: 0 16px 0 124px;
    }

    .header {
      padding: 5px 10px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .pane {
      animation: none;
    }
  }
</style>
