<script lang="ts">
  import { onMount, tick } from 'svelte';
  import * as m from '$paraglide/messages.js';
  import { onRoundChange, onSessionsCleared } from '$lib/ipc';
  import {
    collectionPath,
    listCollections,
    statsByCollection,
    type Collection,
    type CollectionStats,
  } from '$lib/ipc/focus';
  import { formatClock } from '$lib/stores/timer';
  import { settings } from '$lib/stores/settings';
  import SegmentedControl from './SegmentedControl.svelte';
  import DonutChart from './DonutChart.svelte';
  import type { StatsSlice } from './chart-types';

  type Period = 'today' | 'week' | 'month' | 'custom';

  // Native date inputs follow color-scheme; keep them legible on dark themes.
  const prefersDark =
    typeof window !== 'undefined' && typeof window.matchMedia === 'function'
      ? window.matchMedia('(prefers-color-scheme: dark)')
      : null;

  // Categorical palette derived from theme round colours. The accent is
  // intentionally not used as a base slot: several themes set
  // --color-accent equal (or very close) to --color-focus-round, which made
  // the first two categories indistinguishable. Blends of the three round
  // colours stay distinguishable in both light and dark themes.
  const PALETTE = [
    'var(--color-focus-round)',
    'var(--color-short-round)',
    'var(--color-long-round)',
    'color-mix(in oklch, var(--color-focus-round) 58%, var(--color-short-round))',
    'color-mix(in oklch, var(--color-short-round) 58%, var(--color-long-round))',
    'color-mix(in oklch, var(--color-long-round) 58%, var(--color-focus-round))',
    'color-mix(in oklch, var(--color-focus-round) 62%, var(--color-foreground-darker))',
    'color-mix(in oklch, var(--color-long-round) 62%, var(--color-foreground-darker))',
  ];

  let collections = $state<Collection[]>([]);
  let parentId = $state<number | null>(null);
  let period = $state<Period>('week');
  let fromDate = $state('');
  let toDate = $state('');
  let stats = $state<CollectionStats | null>(null);
  let selected = $state<number | null>(null);
  let error = $state('');
  let themeMode = $state('auto');
  let request = 0;
  let pickerOpen = $state(false);
  let pickerButton = $state<HTMLButtonElement | undefined>(undefined);
  let pickerMenu = $state<HTMLDivElement | undefined>(undefined);
  let pickerStyle = $state('');

  const path = $derived(collectionPath(collections, parentId));

  const rows = $derived.by<StatsSlice[]>(() => {
    const total = stats?.total_seconds ?? 0;
    return (stats?.groups ?? []).map((group, index) => {
      const share = total > 0 ? (group.seconds / total) * 100 : 0;
      return {
        ...group,
        label:
          group.name ?? (parentId === null ? m.focus_uncategorized() : m.focus_analysis_direct()),
        share,
        color: PALETTE[index % PALETTE.length],
      };
    });
  });

  const totalSeconds = $derived(stats?.total_seconds ?? 0);
  const maxSeconds = $derived(Math.max(1, ...rows.map((row) => row.seconds)));
  const selectedRow = $derived(selected !== null ? (rows[selected] ?? null) : null);
  const centerValue = $derived(
    selectedRow ? `${selectedRow.share.toFixed(1)}%` : formatClock(totalSeconds)
  );
  const centerLabel = $derived(selectedRow ? m.focus_analysis_share() : m.focus_completed_time());
  const donutLabel = $derived(`${m.focus_completed_time()} ${formatClock(totalSeconds)}`);

  /** Completed time per session directly inside the current scope. */
  const itemRows = $derived.by(() => {
    const total = totalSeconds;
    return (stats?.items ?? []).map((item, index) => ({
      ...item,
      share: total > 0 ? (item.seconds / total) * 100 : 0,
      color: PALETTE[(index + 2) % PALETTE.length],
    }));
  });

  /** Flat list of every collection, with depth for indentation in the picker. */
  const scopeOptions = $derived.by(() => {
    const options: { id: number | null; label: string; depth: number }[] = [
      { id: null, label: m.focus_analysis_overview(), depth: 0 },
    ];
    const walk = (parent: number | null, depth: number) => {
      for (const collection of collections
        .filter((entry) => entry.parent_id === parent && !entry.archived_at)
        .sort((a, b) => a.name.localeCompare(b.name))) {
        options.push({ id: collection.id, label: collection.name, depth });
        if (depth < 3) walk(collection.id, depth + 1);
      }
    };
    walk(null, 1);
    return options;
  });

  const scopeLabel = $derived(
    parentId === null
      ? m.focus_analysis_all()
      : (collections.find((entry) => entry.id === parentId)?.name ?? m.focus_analysis_all())
  );

  const periodItems = $derived([
    { value: 'today', label: m.focus_analysis_today() },
    { value: 'week', label: m.focus_analysis_week() },
    { value: 'month', label: m.focus_analysis_month() },
    { value: 'custom', label: m.focus_analysis_custom() },
  ]);

  const darkScheme = $derived(
    themeMode === 'dark' || (themeMode === 'auto' && (prefersDark?.matches ?? false))
  );

  function dateInput(date: Date) {
    return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(
      date.getDate()
    ).padStart(2, '0')}`;
  }

  function setPeriod(next: Period) {
    period = next;
    if (next === 'custom') return;
    const start = new Date();
    toDate = dateInput(start);
    if (next === 'week') start.setDate(start.getDate() - 6);
    if (next === 'month') start.setDate(1);
    fromDate = dateInput(start);
  }

  function handlePeriod(next: string) {
    setPeriod(next as Period);
  }

  async function refresh(from: string, to: string, id: number | null) {
    const token = ++request;
    if (!from || !to || from > to) {
      stats = null;
      return;
    }
    error = '';
    const start = new Date(`${from}T00:00:00`);
    const end = new Date(`${to}T00:00:00`);
    end.setDate(end.getDate() + 1);
    try {
      const result = await statsByCollection(start.getTime() / 1000, end.getTime() / 1000, id);
      if (token === request) {
        stats = result;
        selected = null;
      }
    } catch (reason) {
      if (token === request) error = String(reason);
    }
  }

  function drill(id: number | null) {
    if (id === parentId) return;
    stats = null;
    selected = null;
    parentId = id;
  }

  function selectRow(index: number | null) {
    selected = index;
  }

  function barWidth(row: StatsSlice): string {
    return Math.max(1.5, (row.seconds / maxSeconds) * 100).toFixed(2);
  }

  function openRow(row: StatsSlice, index: number) {
    if (row.id !== null) drill(row.id);
    else selected = index;
  }

  function closePicker() {
    pickerOpen = false;
  }

  async function openPicker() {
    if (pickerOpen) {
      closePicker();
      return;
    }
    pickerOpen = true;
    await tick();
    const trigger = pickerButton?.getBoundingClientRect();
    if (!trigger) return;
    const width = Math.max(220, Math.round(trigger.width));
    const left = Math.min(
      Math.max(8, Math.round(trigger.left)),
      Math.max(8, window.innerWidth - width - 8)
    );
    const menuHeight = Math.min(360, pickerMenu?.getBoundingClientRect().height ?? 360);
    const fitsBelow = trigger.bottom + 8 + menuHeight <= window.innerHeight - 8;
    const top = fitsBelow
      ? Math.round(trigger.bottom + 8)
      : Math.max(8, Math.round(trigger.top - 8 - menuHeight));
    pickerStyle = `left:${left}px;top:${top}px;width:${width}px`;
  }

  function chooseScope(id: number | null) {
    closePicker();
    drill(id);
  }

  // Close the scope picker on outside click / Escape.
  $effect(() => {
    if (!pickerOpen) return;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Node;
      if (pickerMenu?.contains(target) || pickerButton?.contains(target)) return;
      closePicker();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') closePicker();
    };
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKeyDown);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('keydown', onKeyDown);
    };
  });

  $effect(() => {
    void refresh(fromDate, toDate, parentId);
  });

  onMount(() => {
    const unsubscribeTheme = settings.subscribe((value) => {
      themeMode = value.theme_mode;
    });
    setPeriod('week');
    const reload = () => {
      void listCollections()
        .then((data) => (collections = data))
        .catch((reason) => (error = String(reason)));
      void refresh(fromDate, toDate, parentId);
    };
    reload();
    const listeners = [onRoundChange(reload), onSessionsCleared(reload)];
    window.addEventListener('focus', reload);
    return () => {
      request++;
      unsubscribeTheme();
      window.removeEventListener('focus', reload);
      for (const listener of listeners)
        void listener.then((unlisten) => unlisten()).catch(() => {});
    };
  });
</script>

<div class="analysis">
  <div class="toolbar">
    <nav class="crumbs" aria-label={m.focus_analysis()}>
      <button
        type="button"
        class="crumb scope-trigger"
        bind:this={pickerButton}
        aria-haspopup="menu"
        aria-expanded={pickerOpen}
        aria-label={m.focus_analysis_switch()}
        title={m.focus_analysis_switch()}
        onclick={openPicker}
      >
        <svg class="scope-icon" viewBox="0 0 16 16" width="13" height="13" aria-hidden="true">
          <path
            d="M1.8 4.2A1.2 1.2 0 0 1 3 3h3l1.3 1.5H13a1.2 1.2 0 0 1 1.2 1.2v6.1A1.2 1.2 0 0 1 13 13H3a1.2 1.2 0 0 1-1.2-1.2V4.2Z"
            fill="none"
            stroke="currentColor"
            stroke-width="1.2"
            stroke-linejoin="round"
          />
        </svg>
        <span class="crumb-text">{scopeLabel}</span>
        <svg
          class="chevron"
          class:open={pickerOpen}
          viewBox="0 0 10 10"
          width="10"
          height="10"
          aria-hidden="true"
        >
          <polyline
            points="2,3.5 5,6.5 8,3.5"
            fill="none"
            stroke="currentColor"
            stroke-width="1.3"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      </button>
      {#each path.slice(0, -1) as part (part.id)}
        <svg class="crumb-sep" viewBox="0 0 10 10" width="10" height="10" aria-hidden="true">
          <polyline
            points="3.5,1.8 7,5 3.5,8.2"
            fill="none"
            stroke="currentColor"
            stroke-width="1.3"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
        <button type="button" class="crumb" onclick={() => drill(part.id)}>
          <span class="crumb-text">{part.name}</span>
        </button>
      {/each}
    </nav>

    {#if pickerOpen}
      <div class="scope-menu" role="menu" bind:this={pickerMenu} style={pickerStyle}>
        {#each scopeOptions as option (option.id ?? 'all')}
          <button
            type="button"
            role="menuitemradio"
            aria-checked={option.id === parentId}
            class="menu-item"
            class:active={option.id === parentId}
            style="padding-left: {10 + option.depth * 14}px"
            onclick={() => chooseScope(option.id)}
          >
            {#if option.id === null}
              <svg viewBox="0 0 16 16" width="13" height="13" fill="none" aria-hidden="true">
                <circle cx="8" cy="8" r="5.7" stroke="currentColor" stroke-width="1.2" />
                <path d="M8 2.3V8h5.7" stroke="currentColor" stroke-width="1.2" />
              </svg>
            {:else}
              <svg viewBox="0 0 16 16" width="13" height="13" fill="none" aria-hidden="true">
                <path
                  d="M1.8 4.2A1.2 1.2 0 0 1 3 3h3l1.3 1.5H13a1.2 1.2 0 0 1 1.2 1.2v6.1A1.2 1.2 0 0 1 13 13H3a1.2 1.2 0 0 1-1.2-1.2V4.2Z"
                  stroke="currentColor"
                  stroke-width="1.2"
                  stroke-linejoin="round"
                />
              </svg>
            {/if}
            <span>{option.label}</span>
          </button>
        {/each}
      </div>
    {/if}

    <div class="period">
      <SegmentedControl
        items={periodItems}
        value={period}
        onchange={handlePeriod}
        label={m.focus_analysis()}
        size="sm"
        kind="filter"
      />
    </div>
  </div>

  {#if period === 'custom'}
    <div class="range-card" class:dark-scheme={darkScheme}>
      <label class="date-field">
        <span class="micro-label">{m.focus_analysis_from()}</span>
        <input type="date" max={toDate} bind:value={fromDate} />
      </label>
      <span class="range-sep" aria-hidden="true"></span>
      <label class="date-field">
        <span class="micro-label">{m.focus_analysis_to()}</span>
        <input type="date" min={fromDate} bind:value={toDate} />
      </label>
    </div>
  {/if}

  {#if error}
    <p class="error-card" role="alert">{error}</p>
  {:else if stats && rows.length === 0}
    <div class="empty-card">
      <span class="empty-icon" aria-hidden="true">
        <svg viewBox="0 0 20 20" width="20" height="20" fill="none">
          <path
            d="M10 2.6a7.4 7.4 0 1 0 7.4 7.4H10V2.6Z"
            stroke="currentColor"
            stroke-width="1.4"
            stroke-linejoin="round"
          />
          <path
            d="M12.6 2.9A7.4 7.4 0 0 1 17.1 7.4h-4.5V2.9Z"
            stroke="currentColor"
            stroke-width="1.4"
            stroke-linejoin="round"
          />
        </svg>
      </span>
      <span class="empty-text">{m.focus_analysis_empty()}</span>
    </div>
  {:else if stats && rows.length}
    <section class="hero">
      <div class="hero-head">
        <span class="micro-label">{m.focus_completed_time()}</span>
        <span class="hero-value">{formatClock(totalSeconds)}</span>
      </div>

      <div class="donut-col">
        <DonutChart
          {rows}
          {selected}
          onselect={selectRow}
          {centerValue}
          {centerLabel}
          label={donutLabel}
        />
      </div>

      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="legend" aria-hidden="true" onpointerleave={() => selectRow(null)}>
        {#each rows as row, index (row.id)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="legend-row"
            class:selected={selected === index}
            onpointerenter={() => selectRow(index)}
          >
            <span class="swatch" style="background: {row.color}"></span>
            <span class="legend-name">{row.label}</span>
            <span class="legend-time">{formatClock(row.seconds)}</span>
            <span class="legend-share">{row.share.toFixed(1)}%</span>
            <span class="legend-track">
              <span class="legend-fill" style="width: {barWidth(row)}%; background: {row.color}"
              ></span>
            </span>
          </div>
        {/each}
      </div>
    </section>

    <section class="table-card">
      <table aria-label={m.focus_analysis()}>
        <thead>
          <tr>
            <th scope="col">{m.focus_collections()}</th>
            <th scope="col" class="time-col">{m.focus_completed_time()}</th>
            <th scope="col">{m.focus_analysis_rounds()}</th>
            <th scope="col">{m.focus_analysis_share()}</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as row, index (row.id)}
            <tr
              class:selected={selected === index}
              onpointerenter={() => selectRow(index)}
              onpointerleave={() => selectRow(null)}
            >
              <th scope="row">
                <span class="name-cell">
                  <span class="swatch" style="background: {row.color}" aria-hidden="true"></span>
                  <button
                    type="button"
                    class="name-btn"
                    onclick={() => openRow(row, index)}
                    onfocus={() => selectRow(index)}
                    onblur={() => selectRow(null)}
                  >
                    <span class="name-text">{row.label}</span>
                  </button>
                </span>
              </th>
              <td class="num time-col">{formatClock(row.seconds)}</td>
              <td class="num">{row.rounds}</td>
              <td class="num">{row.share.toFixed(1)}%</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>

    {#if itemRows.length}
      <section class="table-card sessions-card">
        <header class="section-head">
          <div>
            <span class="micro-label">{m.focus_analysis_sessions()}</span>
            <p class="section-hint">{m.focus_analysis_sessions_hint()}</p>
          </div>
          <span class="count-chip">{m.focus_analysis_session_count({ n: itemRows.length })}</span>
        </header>
        <table aria-label={m.focus_analysis_sessions()}>
          <thead>
            <tr>
              <th scope="col">{m.focus_items()}</th>
              <th scope="col" class="time-col">{m.focus_completed_time()}</th>
              <th scope="col">{m.focus_analysis_rounds()}</th>
              <th scope="col">{m.focus_analysis_share()}</th>
            </tr>
          </thead>
          <tbody>
            {#each itemRows as item (item.id)}
              <tr>
                <th scope="row">
                  <span class="name-cell">
                    <span class="swatch" style="background: {item.color}" aria-hidden="true"></span>
                    <svg class="item-icon" viewBox="0 0 16 16" width="13" height="13" aria-hidden="true">
                      <path
                        d="M4 2.3h5l3.2 3.2v8.2H4V2.3Z"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.2"
                        stroke-linejoin="round"
                      />
                      <path d="M9 2.5v3.2h3.1" stroke="currentColor" stroke-width="1.2" />
                    </svg>
                    <span class="name-text" title={item.title}>{item.title}</span>
                  </span>
                </th>
                <td class="num time-col">{formatClock(item.seconds)}</td>
                <td class="num">{item.rounds}</td>
                <td class="num">{item.share.toFixed(1)}%</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </section>
    {:else if parentId !== null}
      <p class="section-empty">{m.focus_analysis_no_sessions()}</p>
    {/if}
  {/if}
</div>

<style>
  .analysis {
    display: flex;
    flex-direction: column;
    gap: 14px;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 16px 22px 22px;
  }

  .micro-label {
    font-size: var(--text-xs);
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--color-foreground-darker);
    opacity: 0.9;
  }

  /* ── Toolbar ─────────────────────────────────────────────── */
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px 16px;
    flex-shrink: 0;
    padding: 10px 12px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
  }

  .crumbs {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 3px;
    min-width: 0;
  }

  .crumb {
    display: inline-flex;
    align-items: center;
    max-width: 240px;
    padding: 5px 11px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--stroke-1);
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-family: var(--font-ui);
    font-size: 0.8rem;
    font-weight: 500;
    line-height: 1.3;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out);
  }

  button.crumb:hover {
    color: var(--color-foreground);
    background: var(--surface-2);
    border-color: var(--stroke-2);
  }

  .crumb-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .crumb-sep {
    flex-shrink: 0;
    color: color-mix(in oklch, var(--color-foreground-darker) 65%, transparent);
  }

  .scope-trigger {
    gap: 6px;
    color: var(--color-foreground);
    border-color: color-mix(in oklch, var(--color-accent) 30%, transparent);
    background: color-mix(in oklch, var(--color-accent) 10%, var(--surface-inset));
    cursor: pointer;
  }

  .scope-trigger:hover {
    background: color-mix(in oklch, var(--color-accent) 16%, var(--surface-2));
    border-color: color-mix(in oklch, var(--color-accent) 42%, transparent);
  }

  .scope-icon {
    flex-shrink: 0;
    opacity: 0.8;
  }

  .chevron {
    flex-shrink: 0;
    margin-left: 1px;
    opacity: 0.7;
    transition: transform var(--dur-quick) var(--ease-out);
  }

  .chevron.open {
    transform: rotate(180deg);
  }

  .scope-menu {
    position: fixed;
    z-index: 9998;
    display: flex;
    flex-direction: column;
    max-height: 360px;
    padding: 5px;
    overflow-y: auto;
    border: 1px solid var(--stroke-2);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    box-shadow: var(--shadow-pop);
    animation: menu-in var(--dur-quick) var(--ease-out) both;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    min-height: 32px;
    padding: 6px 10px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--color-foreground-darker);
    font-family: var(--font-ui);
    font-size: 0.8rem;
    text-align: start;
    cursor: pointer;
    white-space: nowrap;
  }

  .menu-item:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
  }

  .menu-item.active {
    color: var(--color-foreground);
    background: color-mix(in oklch, var(--color-accent) 14%, transparent);
    font-weight: 600;
  }

  .menu-item span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .section-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 16px 0;
  }

  .section-hint {
    margin-top: 3px;
    font-size: 0.7rem;
    line-height: 1.4;
    color: color-mix(in oklch, var(--color-foreground-darker) 78%, transparent);
  }

  .count-chip {
    flex-shrink: 0;
    padding: 4px 9px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: 0.7rem;
    font-variant-numeric: tabular-nums;
  }

  .item-icon {
    flex-shrink: 0;
    color: color-mix(in oklch, var(--color-foreground-darker) 75%, transparent);
  }

  .section-empty {
    padding: 16px 18px;
    border: 1px dashed var(--stroke-2);
    border-radius: var(--radius-lg);
    color: color-mix(in oklch, var(--color-foreground-darker) 78%, transparent);
    font-size: 0.8125rem;
    text-align: center;
  }

  .period {
    max-width: 100%;
    min-width: 0;
  }

  /* ── Custom range ────────────────────────────────────────── */
  .range-card {
    display: flex;
    align-items: flex-end;
    flex-wrap: wrap;
    gap: 10px 14px;
    flex-shrink: 0;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
  }

  .date-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .date-field input {
    padding: 6px 9px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--stroke-2);
    background: var(--surface-2);
    color: var(--color-foreground);
    font-family: var(--font-ui);
    font-size: 0.8rem;
    font-variant-numeric: tabular-nums;
    transition:
      border-color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .date-field input:hover {
    border-color: var(--stroke-3);
  }

  .range-card.dark-scheme input {
    color-scheme: dark;
  }

  .range-sep {
    width: 14px;
    height: 1px;
    margin-bottom: 12px;
    background: var(--stroke-2);
  }

  /* ── Error / empty ───────────────────────────────────────── */
  .error-card {
    flex-shrink: 0;
    padding: 10px 14px;
    border-radius: var(--radius-md);
    border: 1px solid color-mix(in oklch, var(--color-focus-round) 32%, transparent);
    background: color-mix(in oklch, var(--color-focus-round) 10%, var(--surface-1));
    color: var(--color-foreground);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .empty-card {
    flex: 1;
    min-height: 170px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    color: var(--color-foreground-darker);
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: var(--radius-md);
    border: 1px solid var(--stroke-1);
    background: var(--surface-inset);
    color: color-mix(in oklch, var(--color-foreground-darker) 70%, transparent);
  }

  .empty-text {
    font-size: var(--text-sm);
    color: color-mix(in oklch, var(--color-foreground-darker) 85%, transparent);
  }

  /* ── Hero (total + donut + legend) ───────────────────────── */
  .hero {
    display: grid;
    grid-template-columns: minmax(160px, 210px) minmax(0, 1fr);
    grid-template-rows: auto 1fr;
    align-items: center;
    gap: 12px clamp(18px, 3vw, 30px);
    flex-shrink: 0;
    padding: 18px clamp(18px, 2.8vw, 26px);
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
  }

  .hero-head {
    grid-column: 1 / -1;
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .hero-value {
    font-family: var(--font-ui);
    font-size: clamp(1.85rem, 3.4vw, 2.35rem);
    font-weight: 600;
    line-height: 1.05;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums lining-nums;
    color: var(--color-foreground);
  }

  .donut-col {
    grid-column: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 0;
  }

  .legend {
    grid-column: 2;
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 192px;
    min-height: 0;
    overflow-y: auto;
    padding-right: 2px;
  }

  .legend-row {
    display: grid;
    grid-template-columns: 10px minmax(0, 1fr) auto auto;
    align-items: center;
    column-gap: 10px;
    row-gap: 4px;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    transition: background-color var(--dur-quick) var(--ease-out);
  }

  .legend-row.selected,
  .legend-row:hover {
    background: var(--surface-inset);
  }

  .swatch {
    width: 9px;
    height: 9px;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .legend-name {
    min-width: 0;
    font-size: 0.8125rem;
    color: var(--color-foreground);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .legend-time {
    font-size: 0.8125rem;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground);
    white-space: nowrap;
  }

  .legend-share {
    min-width: 3.4em;
    text-align: end;
    font-size: 0.7rem;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground-darker);
    white-space: nowrap;
  }

  .legend-track {
    grid-column: 1 / -1;
    display: block;
    height: 4px;
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
    overflow: hidden;
  }

  .legend-fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    transition: width var(--dur-slower) var(--ease-swift);
  }

  /* ── Data table ──────────────────────────────────────────── */
  .table-card {
    flex-shrink: 0;
    border-radius: var(--radius-lg);
    border: 1px solid var(--stroke-1);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    overflow-x: auto;
    overflow-y: hidden;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
    text-align: start;
  }

  thead th {
    padding: 10px 14px 9px;
    border-bottom: 1px solid var(--stroke-1);
    text-align: start;
    font-size: 0.6875rem;
    font-weight: 600;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  thead th:first-child {
    width: 44%;
  }

  thead th:nth-child(2) {
    width: 24%;
  }

  thead th:nth-child(3) {
    width: 14%;
  }

  thead th:nth-child(4) {
    width: 18%;
  }

  thead th:not(:first-child) {
    text-align: end;
  }

  tbody tr {
    transition: background-color var(--dur-quick) var(--ease-out);
  }

  tbody tr:hover,
  tbody tr.selected {
    background: var(--surface-inset);
  }

  tbody th,
  tbody td {
    padding: 10px 14px;
    border-bottom: 1px solid var(--stroke-1);
    text-align: start;
    font-size: 0.8125rem;
  }

  tbody tr:last-child > * {
    border-bottom: none;
  }

  tbody th {
    font-weight: 500;
    overflow: hidden;
  }

  tbody td {
    text-align: end;
    font-variant-numeric: tabular-nums;
    color: var(--color-foreground);
    white-space: nowrap;
  }

  .name-cell {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .name-btn {
    display: inline-flex;
    align-items: center;
    min-width: 0;
    max-width: 100%;
    padding: 2px 0;
    border: none;
    border-radius: 4px;
    background: none;
    color: var(--color-foreground);
    font-family: var(--font-ui);
    font-size: 0.8125rem;
    font-weight: 500;
    line-height: 1.3;
    text-align: start;
    cursor: pointer;
    transition: color var(--dur-quick) var(--ease-out);
  }

  .name-btn:hover {
    color: var(--color-accent);
  }

  .name-text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 560px) {
    .analysis {
      padding: 12px 12px 16px;
      gap: 10px;
    }

    .hero {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: auto auto auto;
      justify-items: center;
      gap: 12px;
      padding: 14px;
    }

    .hero-head {
      justify-self: stretch;
    }

    .donut-col {
      grid-column: 1;
    }

    .legend {
      grid-column: 1;
      width: 100%;
      max-height: 168px;
    }

    .toolbar {
      padding: 8px 10px;
    }

    .crumb {
      max-width: 148px;
    }

    thead th,
    tbody th,
    tbody td {
      padding-inline: 8px;
    }

    .time-col {
      display: none;
    }

    thead th:first-child {
      width: 56%;
    }

    thead th:nth-child(3) {
      width: 18%;
    }

    thead th:nth-child(4) {
      width: 26%;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .legend-fill {
      transition: none;
    }
  }
</style>
