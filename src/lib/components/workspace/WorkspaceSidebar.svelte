<script lang="ts">
  import { onMount } from 'svelte';
  import * as m from '$paraglide/messages.js';
  import Tooltip from '$lib/components/Tooltip.svelte';
  import Icon from '$lib/components/workspace/Icon.svelte';
  import { formatShortStamp } from '$lib/components/workspace/format';
  import type { Editor } from '$lib/components/workspace/types';
  import { collectionPath, type Collection, type FocusItem } from '$lib/ipc/focus';
  import { formatClock } from '$lib/stores/timer';
  import type { RoundType } from '$lib/types';

  interface Props {
    collections: Collection[];
    collectionId: number | null;
    items: FocusItem[];
    itemId: number | null;
    activeItemId: number | null;
    activeRunning: boolean;
    activePaused: boolean;
    activeElapsed: number;
    round: RoundType;
    hasMore: boolean;
    drawer: boolean;
    compact: boolean;
    /** True while a modal dialog is open, so the panel leaves the tab order. */
    blocked: boolean;
    onSelectCollection: (id: number | null) => void;
    onSelectItem: (entry: FocusItem) => void;
    onLoadItems: () => void;
    onNewCollection: () => void;
    onNewItem: () => void;
    onEdit: (editor: Editor) => void;
    onRenameItem: (entry: FocusItem) => void;
    onMoveItem: (entry: FocusItem) => void;
    onArchiveItem: (entry: FocusItem) => void;
    onArchiveCollection: () => void;
    onDeleteCollection: (entry: Collection) => void;
  }

  let {
    collections,
    collectionId,
    items,
    itemId,
    activeItemId,
    activeRunning,
    activePaused,
    activeElapsed,
    round,
    hasMore,
    drawer,
    compact,
    blocked,
    onSelectCollection,
    onSelectItem,
    onLoadItems,
    onNewCollection,
    onNewItem,
    onEdit,
    onRenameItem,
    onMoveItem,
    onArchiveItem,
    onArchiveCollection,
    onDeleteCollection,
  }: Props = $props();

  // Collapsed collections survive restarts (same key as the workspace state).
  const COLLAPSED_KEY = 'collapsed-collections';
  let collapsed = $state<Set<number>>(new Set());

  onMount(() => {
    try {
      const raw = localStorage.getItem(COLLAPSED_KEY);
      if (raw) {
        const parsed: unknown = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          collapsed = new Set(parsed.filter((value): value is number => typeof value === 'number'));
        }
      }
    } catch {
      // Storage may be unavailable — start fully expanded.
    }
  });

  function persistCollapsed() {
    try {
      localStorage.setItem(COLLAPSED_KEY, JSON.stringify([...collapsed]));
    } catch {
      // Ignore storage failures; the current session still works.
    }
  }

  function toggleCollapse(id: number) {
    const next = new Set(collapsed);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    collapsed = next;
    persistCollapsed();
  }

  function hasChildren(id: number): boolean {
    return collections.some((entry) => entry.parent_id === id);
  }

  let confirmingDeleteId = $state<number | null>(null);

  function askDeleteCollection(entry: Collection) {
    if (confirmingDeleteId === entry.id) {
      confirmingDeleteId = null;
      onDeleteCollection(entry);
      return;
    }
    confirmingDeleteId = entry.id;
  }

  type TreeRow = { collection: Collection; depth: number };

  function flattenTree(parent: number | null, depth: number): TreeRow[] {
    return collections
      .filter((entry) => entry.parent_id === parent)
      .flatMap((entry) => {
        const row = { collection: entry, depth };
        if (collapsed.has(entry.id)) return [row];
        return [row, ...flattenTree(entry.id, depth + 1)];
      });
  }

  const rows = $derived(flattenTree(null, 0));
  const selectedPath = $derived(collectionPath(collections, collectionId));
  const selectedCollection = $derived(selectedPath.at(-1));
  const roundLabel = $derived(
    round === 'work'
      ? m.round_label_work()
      : round === 'short-break'
        ? m.round_label_short_break()
        : m.round_label_long_break()
  );

  function titleOf(entry: FocusItem) {
    return entry.id === 0 ? m.focus_legacy() : entry.title;
  }

  function renameCollection(entry: Collection) {
    onEdit({
      mode: 'rename',
      kind: 'collection',
      id: entry.id,
      name: entry.name,
      parent: entry.parent_id,
    });
  }

  function moveCollection(entry: Collection) {
    onEdit({
      mode: 'move',
      kind: 'collection',
      id: entry.id,
      name: entry.name,
      parent: entry.parent_id,
    });
  }

  function addChildCollection(entry: Collection) {
    onEdit({ kind: 'collection', id: null, name: '', parent: entry.id });
  }

  // --- Sliding selection pill ------------------------------------------------
  // A single absolutely-positioned pill is translated between rows, so selecting
  // a different collection glides instead of flashing. It is measured from the
  // rendered row rects, which keeps it correct through scrolling and resizing.
  let treeEl = $state<HTMLDivElement | undefined>(undefined);
  let pill = $state({ top: 0, height: 0, visible: false });

  function measurePill() {
    const container = treeEl;
    if (!container) return;
    const key = collectionId === null ? 'root' : String(collectionId);
    const target = container.querySelector<HTMLElement>(`[data-row-key="${key}"]`);
    if (!target) {
      if (pill.visible) pill = { ...pill, visible: false };
      return;
    }
    const containerRect = container.getBoundingClientRect();
    const rowRect = target.getBoundingClientRect();
    const next = {
      top: rowRect.top - containerRect.top,
      height: rowRect.height,
      visible: true,
    };
    if (next.top !== pill.top || next.height !== pill.height || !pill.visible) pill = next;
  }

  $effect(() => {
    // Re-measure whenever the selection or the tree data changes.
    collectionId;
    collections;
    const frame = requestAnimationFrame(measurePill);
    return () => cancelAnimationFrame(frame);
  });

  // A pending delete confirmation belongs to one collection only.
  $effect(() => {
    collectionId;
    confirmingDeleteId = null;
  });

  // Keep the selected collection visible: expand any collapsed ancestors.
  $effect(() => {
    const id = collectionId;
    if (id == null) return;
    const ancestors: number[] = [];
    let current = collections.find((entry) => entry.id === id)?.parent_id ?? null;
    let guard = 0;
    while (current != null && guard < 64) {
      ancestors.push(current);
      current = collections.find((entry) => entry.id === current)?.parent_id ?? null;
      guard += 1;
    }
    if (ancestors.some((ancestor) => collapsed.has(ancestor))) {
      const next = new Set(collapsed);
      for (const ancestor of ancestors) next.delete(ancestor);
      collapsed = next;
      persistCollapsed();
    }
  });

  onMount(() => {
    const observer = new ResizeObserver(() => measurePill());
    if (treeEl) observer.observe(treeEl);
    window.addEventListener('resize', measurePill);
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', measurePill);
    };
  });
</script>

<aside
  id="workspace-sidebar"
  class="sidebar"
  class:open={drawer}
  aria-label={m.focus_collections()}
  aria-hidden={blocked || (compact && !drawer) ? 'true' : undefined}
  inert={blocked || (compact && !drawer)}
>
  <header class="side-head">
    <h2>{m.focus_collections()}</h2>
    <button
      type="button"
      class="new-btn"
      title={m.focus_new_collection()}
      aria-label={m.focus_new_collection()}
      onclick={() => onNewCollection()}
    >
      <Icon name="plus" size={12} />
      <span>{m.focus_new_collection()}</span>
    </button>
  </header>

  <div class="tree" bind:this={treeEl}>
    <span
      class="selection-pill"
      class:visible={pill.visible}
      style:transform={`translateY(${pill.top}px)`}
      style:height={`${pill.height}px`}
      aria-hidden="true"
    ></span>

      <div class="tree-row" class:selected={collectionId === null} data-row-key="root">
        <span class="collapse-spacer" aria-hidden="true"></span>
        <button
          type="button"
          class="row-select root-row"
          aria-current={collectionId === null ? 'page' : undefined}
          onclick={() => onSelectCollection(null)}
        >
          <span class="row-icon"><Icon name="inbox" size={16} /></span>
          <span class="row-name">{m.focus_uncategorized()}</span>
          <span class="current-dot" aria-hidden="true"></span>
        </button>
        <span class="row-actions-spacer" aria-hidden="true"></span>
      </div>

    {#each rows as row, index (row.collection.id)}
      <div
        class="tree-row"
        class:selected={collectionId === row.collection.id}
        class:archived={!!row.collection.archived_at}
        data-row-key={String(row.collection.id)}
        style:--i={index}
      >
        {#if hasChildren(row.collection.id)}
          <button
            type="button"
            class="collapse-toggle"
            class:collapsed={collapsed.has(row.collection.id)}
            aria-label={collapsed.has(row.collection.id) ? m.focus_expand() : m.focus_collapse()}
            aria-expanded={!collapsed.has(row.collection.id)}
            title={collapsed.has(row.collection.id) ? m.focus_expand() : m.focus_collapse()}
            onclick={() => toggleCollapse(row.collection.id)}
          >
            <span class="collapse-icon"><Icon name="chevron" size={12} /></span>
          </button>
        {:else}
          <span class="collapse-spacer" aria-hidden="true"></span>
        {/if}
        <button
          type="button"
          class="row-select"
          aria-current={collectionId === row.collection.id ? 'page' : undefined}
          title={row.collection.name}
          onclick={() => onSelectCollection(row.collection.id)}
        >
          {#each Array.from({ length: row.depth }, (_, depth) => depth) as depth (depth)}
            <span class="guide" aria-hidden="true"></span>
          {/each}
          <span class="row-icon"><Icon name="folder" size={16} /></span>
          <span class="row-name">{row.collection.name}</span>
          <span class="current-dot" aria-hidden="true"></span>
          {#if row.collection.archived_at}
            <span class="badge">{m.focus_archived()}</span>
          {/if}
        </button>
        <div class="row-actions">
          {#if !row.collection.archived_at}
            <Tooltip text={m.focus_rename()}>
              <button
                type="button"
                class="row-action"
                aria-label={m.focus_rename()}
                onclick={() => renameCollection(row.collection)}
              >
                <Icon name="pencil" size={13} />
              </button>
            </Tooltip>
            <Tooltip text={m.focus_move()}>
              <button
                type="button"
                class="row-action"
                aria-label={m.focus_move()}
                onclick={() => moveCollection(row.collection)}
              >
                <Icon name="move" size={13} />
              </button>
            </Tooltip>
            {#if row.depth < 2}
              <Tooltip text={m.focus_new_child()}>
                <button
                  type="button"
                  class="row-action"
                  aria-label={m.focus_new_child()}
                  onclick={() => addChildCollection(row.collection)}
                >
                  <Icon name="child" size={13} />
                </button>
              </Tooltip>
            {/if}
          {/if}
          {#if collectionId === row.collection.id}
            <Tooltip text={row.collection.archived_at ? m.focus_restore() : m.focus_archive()}>
              <button
                type="button"
                class="row-action"
                aria-label={row.collection.archived_at ? m.focus_restore() : m.focus_archive()}
                onclick={() => onArchiveCollection()}
              >
                <Icon name={row.collection.archived_at ? 'restore' : 'archive'} size={13} />
              </button>
            </Tooltip>
          {/if}
          <Tooltip
            text={confirmingDeleteId === row.collection.id
              ? m.focus_delete_confirm()
              : m.focus_delete_collection()}
          >
            <button
              type="button"
              class="row-action danger"
              class:confirming={confirmingDeleteId === row.collection.id}
              aria-label={confirmingDeleteId === row.collection.id
                ? m.focus_delete_confirm()
                : m.focus_delete_collection()}
              onclick={() => askDeleteCollection(row.collection)}
            >
              <Icon name="trash" size={13} />
            </button>
          </Tooltip>
        </div>
      </div>
    {/each}
  </div>

  <section class="sessions">
    <header class="side-head">
      <h2>{m.focus_items()}</h2>
      <button
        type="button"
        class="new-btn"
        title={m.focus_new_item()}
        aria-label={m.focus_new_item()}
        disabled={!!selectedCollection?.archived_at}
        onclick={() => onNewItem()}
      >
        <Icon name="plus" size={12} />
        <span>{m.focus_new_item()}</span>
      </button>
    </header>

    {#if items.length === 0}
      <button
        type="button"
        class="empty empty-cta"
        disabled={!!selectedCollection?.archived_at}
        onclick={() => onNewItem()}
      >
        <Icon name="plus" size={18} />
        <p>{m.focus_new_item()}</p>
      </button>
    {:else}
      <ul class="session-list">
        {#each items as entry, index (entry.id)}
          <li>
            <div class="session-wrap" class:selected={itemId === entry.id} style:--i={index}>
              <button
                type="button"
                class="session-row"
                class:selected={itemId === entry.id}
                aria-current={itemId === entry.id ? 'true' : undefined}
                title={titleOf(entry)}
                onclick={() => onSelectItem(entry)}
                ondblclick={() => onRenameItem(entry)}
              >
                <span class="session-line">
                  <span class="session-title">{titleOf(entry)}</span>
                  {#if entry.archived_at}
                    <span class="badge">{m.focus_archived()}</span>
                  {/if}
                  {#if activeItemId === entry.id}
                    <span class="live-dot" role="img" aria-label={roundLabel}></span>
                  {/if}
                </span>
                <span class="session-meta">
                  <span class="meta-start"
                    >{entry.last_started_at === null
                      ? m.focus_unused()
                      : formatShortStamp(entry.last_started_at)}</span
                  >
                  <span class="meta-sep" aria-hidden="true">·</span>
                  {#if activeItemId === entry.id && (activeRunning || activePaused)}
                    <span class="meta-live" class:paused={activePaused}>
                      {activePaused
                        ? m.focus_live_paused({ time: formatClock(activeElapsed) })
                        : m.focus_live_running({ time: formatClock(activeElapsed) })}
                    </span>
                  {:else}
                    <span class="meta-duration">{formatClock(entry.completed_secs)}</span>
                  {/if}
                </span>
              </button>
              <div class="row-actions session-actions">
                {#if entry.id !== 0 && !entry.archived_at}
                  <Tooltip text={m.focus_rename()}>
                    <button
                      type="button"
                      class="row-action"
                      aria-label={m.focus_rename()}
                      onclick={() => onRenameItem(entry)}
                    >
                      <Icon name="pencil" size={12} />
                    </button>
                  </Tooltip>
                  <Tooltip text={m.focus_move()}>
                    <button
                      type="button"
                      class="row-action"
                      aria-label={m.focus_move()}
                      onclick={() => onMoveItem(entry)}
                    >
                      <Icon name="move" size={12} />
                    </button>
                  </Tooltip>
                {/if}
                {#if entry.id !== 0}
                  <Tooltip text={entry.archived_at ? m.focus_restore() : m.focus_archive()}>
                    <button
                      type="button"
                      class="row-action"
                      aria-label={entry.archived_at ? m.focus_restore() : m.focus_archive()}
                      onclick={() => onArchiveItem(entry)}
                    >
                      <Icon name={entry.archived_at ? 'restore' : 'archive'} size={12} />
                    </button>
                  </Tooltip>
                {/if}
              </div>
            </div>
          </li>
        {/each}
      </ul>
      {#if hasMore}
        <button type="button" class="load-more" onclick={() => onLoadItems()}>
          {m.focus_more()}
        </button>
      {/if}
    {/if}
  </section>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    padding: 16px 14px 20px;
    overflow-x: hidden;
    overflow-y: auto;
    background: linear-gradient(
      180deg,
      color-mix(in oklch, var(--surface-2) 72%, transparent),
      color-mix(in oklch, var(--surface-1) 52%, transparent)
    );
    border-inline-end: 1px solid var(--stroke-1);
    backdrop-filter: blur(22px) saturate(1.08);
    position: relative;
    z-index: 1;
  }

  .side-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding-inline: 4px;
  }

  .side-head h2 {
    font-size: 0.75rem;
    font-weight: 650;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .new-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-height: 24px;
    padding: 3px 9px 3px 7px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: 0.75rem;
    font-weight: 500;
    letter-spacing: 0.01em;
    white-space: nowrap;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .new-btn:hover:not(:disabled) {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-2);
    transform: translateY(-1px);
  }

  .new-btn:active:not(:disabled) {
    transform: scale(0.96);
  }

  .new-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .new-btn:focus-visible {
    outline: 2px solid color-mix(in oklch, var(--color-accent) 65%, transparent);
    outline-offset: 1px;
  }

  /* --- Collection tree ----------------------------------------------------- */

  .tree {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding-block: 2px;
  }

  .selection-pill {
    position: absolute;
    inset-inline: 0;
    top: 0;
    z-index: 0;
    border-radius: 10px;
    background: color-mix(in oklch, var(--color-foreground) 8%, transparent);
    box-shadow:
      inset 0 0 0 1px var(--stroke-1),
      0 1px 3px color-mix(in oklch, black 8%, transparent);
    opacity: 0;
    pointer-events: none;
    transition:
      transform 260ms var(--ease-swift),
      height 260ms var(--ease-swift),
      opacity var(--dur-quick) var(--ease-out);
  }

  .selection-pill.visible {
    opacity: 1;
  }

  .selection-pill::before {
    content: '';
    position: absolute;
    left: 4px;
    top: 50%;
    width: 2px;
    height: 16px;
    border-radius: 2px;
    transform: translateY(-50%);
    background: var(--color-accent);
    box-shadow: 0 0 8px color-mix(in oklch, var(--color-accent) 55%, transparent);
  }

  .tree-row {
    position: relative;
    z-index: 1;
    display: flex;
    align-items: center;
    border-radius: 10px;
    animation: row-in var(--dur-base) var(--ease-out) both;
    animation-delay: min(calc(var(--i, 0) * 22ms), 480ms);
  }

  .row-select {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 7px;
    min-height: 40px;
    margin: 0;
    padding: 6px 6px 6px 2px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: 1rem;
    text-align: start;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .row-select.root-row {
    padding-inline-start: 2px;
  }

  .tree-row:hover .row-select {
    color: var(--color-foreground);
  }

  .tree-row.selected .row-select {
    color: var(--color-foreground);
    font-weight: 550;
  }

  .tree-row.archived .row-select {
    color: color-mix(in oklch, var(--color-foreground-darker) 72%, transparent);
  }

  .guide {
    width: 16px;
    align-self: stretch;
    position: relative;
    flex-shrink: 0;
  }

  .guide::before {
    content: '';
    position: absolute;
    left: 6px;
    top: -6px;
    bottom: -6px;
    width: 1px;
    background: var(--stroke-1);
  }

  .row-icon {
    display: inline-flex;
    align-items: center;
    color: var(--color-foreground-darker);
    opacity: 0.66;
    flex-shrink: 0;
  }

  .tree-row.selected .row-icon {
    color: var(--color-accent);
    opacity: 0.9;
  }

  .row-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    letter-spacing: -0.005em;
  }

  .current-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--color-accent);
    box-shadow: 0 0 6px color-mix(in oklch, var(--color-accent) 60%, transparent);
    opacity: 0;
    transform: scale(0.4);
    flex-shrink: 0;
    transition:
      opacity var(--dur-base) var(--ease-out),
      transform var(--dur-base) var(--ease-spring);
  }

  .tree-row.selected .current-dot {
    opacity: 1;
    transform: scale(1);
  }

  .row-actions-spacer {
    width: 4px;
    flex-shrink: 0;
  }

  .collapse-toggle {
    display: grid;
    place-items: center;
    width: 18px;
    height: 26px;
    margin-inline-start: 2px;
    flex-shrink: 0;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--color-foreground-darker);
    opacity: 0.7;
    cursor: pointer;
    transition:
      opacity var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .collapse-toggle:hover {
    opacity: 1;
    background: var(--color-hover);
  }

  .collapse-icon {
    display: grid;
    place-items: center;
    transition: transform var(--dur-base) var(--ease-out);
  }

  .collapse-toggle.collapsed .collapse-icon {
    transform: rotate(-90deg);
  }

  .collapse-spacer {
    width: 18px;
    margin-inline-start: 2px;
    flex-shrink: 0;
  }

  .row-actions {
    display: flex;
    align-items: center;
    gap: 1px;
    padding-inline-end: 2px;
    flex-shrink: 0;
    opacity: 0;
    transform: translateX(2px);
    transition:
      opacity var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .tree-row:hover .row-actions,
  .tree-row:focus-within .row-actions,
  .tree-row.selected .row-actions {
    opacity: 1;
    transform: translateX(0);
  }

  .row-action {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--color-foreground-darker);
    cursor: pointer;
    transition:
      background-color var(--dur-quick) var(--ease-out),
      color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .row-action:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-1);
  }

  .row-action.danger:hover {
    color: var(--color-danger, #f87171);
  }

  .row-action.confirming {
    color: var(--color-danger, #f87171);
    background: color-mix(in oklch, #f87171 16%, transparent);
    border-color: color-mix(in oklch, #f87171 40%, transparent);
  }

  .row-action:active {
    transform: scale(0.92);
  }

  .badge {
    flex-shrink: 0;
    padding: 1px 6px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--stroke-1);
    background: var(--surface-inset);
    color: var(--color-foreground-darker);
    font-size: 0.75rem;
    letter-spacing: 0.02em;
    white-space: nowrap;
  }

  /* --- Session list -------------------------------------------------------- */

  .sessions {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--stroke-1);
  }

  .session-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    list-style: none;
  }

  .session-wrap {
    position: relative;
    display: flex;
    min-width: 0;
  }

  .session-wrap .session-row {
    flex: 1;
  }

  .session-actions {
    position: absolute;
    top: 50%;
    right: 3px;
    z-index: 2;
    display: flex;
    gap: 1px;
    padding-inline-start: 14px;
    border-radius: var(--radius-sm);
    background: linear-gradient(
      90deg,
      transparent,
      color-mix(in oklch, var(--surface-2) 92%, transparent) 36%
    );
    opacity: 0;
    pointer-events: none;
    transform: translateY(-50%) translateX(4px);
    transition:
      opacity var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .session-wrap:hover .session-actions,
  .session-wrap:focus-within .session-actions {
    opacity: 1;
    pointer-events: auto;
    transform: translateY(-50%) translateX(0);
  }

  .session-wrap:hover .session-row,
  .session-wrap:focus-within .session-row {
    padding-inline-end: 76px;
  }

  .session-row {
    display: flex;
    flex-direction: column;
    gap: 3px;
    width: 100%;
    min-width: 0;
    padding: 10px 12px;
    border: 1px solid transparent;
    border-radius: 9px;
    background: transparent;
    color: var(--color-foreground-darker);
    text-align: start;
    cursor: pointer;
    animation: row-in var(--dur-base) var(--ease-out) both;
    animation-delay: min(calc(var(--i, 0) * 22ms), 480ms);
    transition:
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .session-row:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    transform: translateY(-1px);
  }

  .session-row.selected {
    color: var(--color-foreground);
    background: color-mix(in oklch, var(--color-foreground) 8%, transparent);
    border-color: var(--stroke-1);
    box-shadow: inset 2px 0 var(--color-accent);
  }

  .session-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .session-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 1rem;
    font-weight: 550;
    letter-spacing: -0.005em;
  }

  .session-meta {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-size: 0.8125rem;
    color: color-mix(in oklch, var(--color-foreground-darker) 82%, transparent);
    font-variant-numeric: tabular-nums lining-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .meta-start {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .meta-duration {
    flex-shrink: 0;
    color: var(--color-foreground-darker);
  }

  .meta-sep {
    flex-shrink: 0;
    opacity: 0.6;
  }

  .meta-live {
    flex-shrink: 0;
    color: color-mix(in oklch, var(--color-focus-round) 85%, var(--color-foreground));
    font-weight: 600;
    letter-spacing: 0.01em;
  }

  .meta-live.paused {
    color: var(--color-foreground-darker);
  }

  .live-dot {
    position: relative;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--round-color, var(--color-accent));
    box-shadow: 0 0 8px color-mix(in oklch, var(--color-accent) 65%, transparent);
    flex-shrink: 0;
  }

  .live-dot::after {
    content: '';
    position: absolute;
    inset: -3px;
    border-radius: 50%;
    border: 1px solid color-mix(in oklch, var(--color-accent) 45%, transparent);
    animation: live-pulse 2.4s var(--ease-out) infinite;
  }

  .load-more {
    align-self: center;
    margin-top: 4px;
    padding: 5px 12px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: 0.8125rem;
    cursor: pointer;
    transition:
      background-color var(--dur-quick) var(--ease-out),
      color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .load-more:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    transform: translateY(-1px);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 18px 12px 14px;
    color: color-mix(in oklch, var(--color-foreground-darker) 78%, transparent);
    text-align: center;
    font-size: 0.8125rem;
    animation: row-in var(--dur-slow) var(--ease-out) both;
  }

  .empty-cta {
    border: 1px dashed var(--stroke-2);
    border-radius: var(--radius-md);
    background: transparent;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .empty-cta:hover:not(:disabled) {
    color: var(--color-foreground);
    border-color: color-mix(in oklch, var(--color-accent) 45%, transparent);
    background: var(--color-hover);
  }

  .empty-cta:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .empty p {
    overflow-wrap: anywhere;
  }

  @keyframes row-in {
    from {
      opacity: 0;
      transform: translateY(5px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @keyframes live-pulse {
    0%,
    100% {
      opacity: 0.75;
      transform: scale(1);
    }
    50% {
      opacity: 0.1;
      transform: scale(1.65);
    }
  }

  @media (max-width: 760px) {
    .sidebar {
      position: absolute;
      z-index: 5;
      inset-block: 0;
      left: 0;
      width: min(340px, 90vw);
      padding-top: 54px;
      border-inline-end: 1px solid var(--stroke-2);
      transform: translateX(-104%);
      visibility: hidden;
      box-shadow: 0 24px 60px color-mix(in oklch, black 40%, transparent);
      transition:
        transform var(--dur-slow) var(--ease-swift),
        visibility var(--dur-slow) var(--ease-swift),
        opacity var(--dur-base) var(--ease-out);
      animation: none;
    }

    .sidebar.open {
      transform: translateX(0);
      visibility: visible;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .sidebar,
    .tree-row,
    .session-row,
    .empty {
      animation: none;
    }

    .live-dot::after {
      animation: none;
      opacity: 0.55;
    }

    .selection-pill {
      transition:
        opacity var(--dur-quick) var(--ease-out),
        transform 0ms,
        height 0ms;
    }
  }
</style>
