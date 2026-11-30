<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { ask } from '@tauri-apps/plugin-dialog';
  import * as m from '$paraglide/messages.js';
  import Tooltip from '$lib/components/Tooltip.svelte';
  import DetailsCard from '$lib/components/workspace/DetailsCard.svelte';
  import EditorModal from '$lib/components/workspace/EditorModal.svelte';
  import FocusStage from '$lib/components/workspace/FocusStage.svelte';
  import Icon from '$lib/components/workspace/Icon.svelte';
  import WorkspaceSidebar from '$lib/components/workspace/WorkspaceSidebar.svelte';
  import type { Editor } from '$lib/components/workspace/types';
  import {
    archiveCollection,
    archiveFocusItem,
    collectionArchiveCount,
    collectionPath,
    deleteCollection,
    deleteFocusItem,
    getFocusContext,
    getFocusRounds,
    listCollections,
    listFocusItems,
    renameCollection,
    renameFocusItem,
    restoreWorkspaceSize,
    saveCollection,
    saveFocusItem,
    startFocus,
    toggleOverlay,
    type Collection,
    type FocusItem,
    type FocusRound,
  } from '$lib/ipc/focus';
  import {
    notificationShow,
    onRoundChange,
    onSessionsCleared,
    timerFinish,
    timerSkip,
    timerToggle,
  } from '$lib/ipc';
  import { settings } from '$lib/stores/settings';
  import { connectTimer, timerState } from '$lib/stores/timer';

  let collections = $state<Collection[]>([]);
  let items = $state<FocusItem[]>([]);
  let rounds = $state<FocusRound[]>([]);
  let collectionId = $state<number | null>(null);
  let item = $state<FocusItem | null>(null);
  let active = $state<[string, number | null] | null>(null);
  let drawer = $state(false);
  let editor = $state<Editor | null>(null);
  let saving = $state(false);
  let deleting = $state(false);
  let error = $state('');
  let hasMore = $state(false);
  let moreRounds = $state(false);
  let compact = $state(false);
  let listRequest = 0;
  let roundsRequest = 0;
  let activeRequest = 0;
  let returnFocus: HTMLElement | null = null;

  const browsingPath = $derived(collectionPath(collections, collectionId));
  const selectedCollection = $derived(browsingPath.at(-1));
  const locked = $derived(
    $timerState.is_running || $timerState.is_paused || $timerState.round_type !== 'work'
  );
  const openable = $derived(
    item === null || (item.id !== 0 && !item.archived_at && !selectedCollection?.archived_at)
  );
  const round = $derived($timerState.round_type);
  /** Selected session is also the timer's current focus item. */
  const detailsLive = $derived(
    !!item && $timerState.focus_item_id !== null && item.id === $timerState.focus_item_id
  );
  const orderedCollections = $derived(flatten(null));
  const candidates = $derived(editor?.mode === 'rename' ? [] : collectionDestinations(editor));
  const roundColor = $derived(
    round === 'work'
      ? 'var(--color-focus-round)'
      : round === 'short-break'
        ? 'var(--color-short-round)'
        : 'var(--color-long-round)'
  );
  const playDisabled = $derived(!locked && !openable);
  const stagePath = $derived(
    active && (locked || !item) ? pathLabel(active[1]) : pathLabel(collectionId)
  );
  const stageTitle = $derived(
    active && (locked || !item) ? active[0] : item ? title(item) : m.focus_new_title()
  );
  const renameActive = $derived(
    !!(
      active &&
      $timerState.focus_item_id !== null &&
      (locked || !item) &&
      item?.id !== $timerState.focus_item_id
    )
  );
  /** Idle with no selected session: the primary button opens the naming dialog. */
  const primaryLabelOverride = $derived(
    !$timerState.is_running && !$timerState.is_paused && !item ? m.focus_start_named() : undefined
  );
  const workPips = $derived(
    $settings.long_breaks_enabled
      ? { total: $timerState.work_rounds_total, current: $timerState.work_round_number }
      : null
  );

  function flatten(parent: number | null): Collection[] {
    return collections
      .filter((entry) => entry.parent_id === parent)
      .flatMap((entry) => [entry, ...flatten(entry.id)]);
  }

  function collectionDestinations(edit: Editor | null) {
    if (!edit) return [];
    const height =
      edit.kind === 'collection' && edit.id !== null
        ? Math.max(
            1,
            ...collections.map((entry) => {
              const path = collectionPath(collections, entry.id);
              const position = path.findIndex((ancestor) => ancestor.id === edit.id);
              return position < 0 ? 0 : path.length - position;
            })
          )
        : 1;
    return orderedCollections.filter((entry) => {
      if (entry.archived_at) return false;
      const path = collectionPath(collections, entry.id);
      return (
        edit.kind === 'item' ||
        (path.length + height <= 3 && !path.some((part) => part.id === edit.id))
      );
    });
  }

  function pathLabel(id: number | null) {
    return (
      collectionPath(collections, id)
        .map((entry) => entry.name)
        .join(' / ') || m.focus_uncategorized()
    );
  }

  function title(entry: FocusItem) {
    return entry.id === 0 ? m.focus_legacy() : entry.title;
  }

  function openEditor(edit: Editor) {
    returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    editor = edit;
    error = '';
    drawer = false;
  }

  function closeEditor() {
    editor = null;
    const target = returnFocus;
    returnFocus = null;
    if (target?.isConnected) target.focus();
  }

  async function run(action: () => Promise<unknown>) {
    error = '';
    try {
      await action();
    } catch (reason) {
      error = String(reason);
    }
  }

  async function loadItems(append = false) {
    const request = ++listRequest;
    const page = await listFocusItems(collectionId, append ? items.length : 0);
    if (request !== listRequest) return;
    items = append ? [...items, ...page] : page;
    hasMore = page.length === 50;
    if (item) item = items.find((entry) => entry.id === item?.id) ?? item;
  }

  async function loadRounds(append = false) {
    if (!item) return;
    const request = ++roundsRequest;
    const id = item.id;
    const page = await getFocusRounds(id, append ? rounds.length : 0);
    if (request !== roundsRequest || item?.id !== id) return;
    rounds = append ? [...rounds, ...page] : page;
    moreRounds = page.length === 50;
  }

  function selectCollection(id: number | null) {
    collectionId = id;
    item = null;
    items = [];
    hasMore = false;
    drawer = false;
    void run(() => loadItems());
  }

  function selectItem(entry: FocusItem) {
    item = entry;
    rounds = [];
    moreRounds = false;
    drawer = false;
    void run(() => loadRounds());
  }

  async function reloadContext(id: number | null) {
    const request = ++activeRequest;
    if (id === null) {
      active = null;
      return;
    }
    try {
      const context = await getFocusContext(id);
      if (request === activeRequest) active = context;
    } catch {
      // The session may have just been deleted, which leaves the timer
      // snapshot pointing at a row that no longer exists. Drop the stale
      // context instead of surfacing a raw database error; the next timer
      // event re-syncs it.
      if (request === activeRequest) active = null;
    }
  }

  async function refresh() {
    collections = await listCollections();
    await Promise.all([loadItems(), loadRounds(), reloadContext($timerState.focus_item_id)]);
  }

  async function submit(name: string, parent: number | null) {
    const edit = editor;
    if (!edit || saving) return;
    edit.name = name;
    edit.parent = parent;
    saving = true;
    await run(async () => {
      let startId: number | null = null;
      if (edit.mode === 'rename' && edit.id !== null) {
        if (edit.kind === 'collection') {
          await renameCollection(edit.id, edit.name);
        } else {
          await renameFocusItem(edit.id, edit.name);
          if (item?.id === edit.id) item = { ...item, title: edit.name.trim() };
        }
      } else if (edit.kind === 'collection') {
        collectionId = await saveCollection(edit.id, edit.parent, edit.name);
        item = null;
      } else {
        if (
          edit.mode === 'move' &&
          edit.parent !== edit.previousParent &&
          !(await ask(m.focus_move_confirmation()))
        )
          return;
        const id = await saveFocusItem(edit.id, edit.parent, edit.name);
        collectionId = edit.parent;
        await loadItems();
        const saved = items.find((entry) => entry.id === id);
        if (saved) {
          selectItem(saved);
          startId = saved.id;
        }
      }
      closeEditor();
      await refresh();
      if (edit.startAfterSave && startId !== null) {
        await startFocus(startId);
      }
    });
    saving = false;
  }

  function changeArchive(entry: Collection | undefined = selectedCollection) {
    void run(async () => {
      if (!entry) return;
      if (!entry.archived_at) {
        const [collections, items] = await collectionArchiveCount(entry.id);
        if (!(await ask(m.focus_archive_confirmation({ collections, items })))) return;
      }
      await archiveCollection(entry.id, !entry.archived_at);
      await refresh();
    });
  }

  function play() {
    if (!locked && !openable) return Promise.resolve();
    // Idle with no session selected: naming is part of starting, so open the
    // new-session dialog (and start the round right after it is saved).
    if (!locked && !item) {
      openEditor({ kind: 'item', id: null, name: '', parent: collectionId, startAfterSave: true });
      return Promise.resolve();
    }
    return run(() => (locked ? timerToggle() : item ? startFocus(item.id) : timerToggle()));
  }

  function renameItem(entry: FocusItem) {
    openEditor({
      mode: 'rename',
      kind: 'item',
      id: entry.id,
      name: entry.title,
      parent: entry.collection_id,
    });
  }

  function moveItem(entry: FocusItem) {
    openEditor({
      mode: 'move',
      kind: 'item',
      id: entry.id,
      name: entry.title,
      parent: entry.collection_id,
      previousParent: entry.collection_id,
    });
  }

  function archiveItem(entry: FocusItem) {
    void run(async () => {
      await archiveFocusItem(entry.id, !entry.archived_at);
      await refresh();
    });
  }

  let deletingCollection = $state(false);

  async function deleteItem(entry: FocusItem) {
    if (deleting) return;
    deleting = true;
    error = '';
    try {
      await deleteFocusItem(entry.id);
      if (item?.id === entry.id) {
        item = null;
        rounds = [];
        moreRounds = false;
      }
      await refresh();
    } catch (reason) {
      const message = String(reason);
      error = message.includes('current focus') ? m.focus_delete_running() : message;
    } finally {
      deleting = false;
    }
  }

  async function deleteCollectionEntry(entry: Collection) {
    if (deletingCollection) return;
    deletingCollection = true;
    error = '';
    try {
      const selectedInSubtree = collectionPath(collections, collectionId).some(
        (node) => node.id === entry.id
      );
      await deleteCollection(entry.id);
      if (selectedInSubtree) {
        collectionId = null;
        item = null;
        rounds = [];
        moreRounds = false;
      }
      await refresh();
    } catch (reason) {
      const message = String(reason);
      error = message.includes('current focus')
        ? m.focus_delete_collection_running()
        : message;
    } finally {
      deletingCollection = false;
    }
  }

  function renameActiveItem() {
    if (active && $timerState.focus_item_id !== null) {
      openEditor({
        mode: 'rename',
        kind: 'item',
        id: $timerState.focus_item_id,
        name: active[0],
        parent: active[1],
      });
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key !== 'Escape' || event.defaultPrevented) return;
    if (editor) {
      if (saving) return;
      event.preventDefault();
      closeEditor();
      return;
    }
    if (compact && drawer) {
      event.preventDefault();
      drawer = false;
    }
  }

  export const toggle = play;

  onMount(() => {
    let activeId: number | null = null;
    const timer = connectTimer(
      (snapshot) => {
        timerState.set(snapshot);
        if (snapshot.focus_item_id !== activeId) {
          activeId = snapshot.focus_item_id;
          void reloadContext(activeId).catch((reason) => (error = String(reason)));
          void loadItems().catch((reason) => (error = String(reason)));
        }
      },
      (reason) => (error = String(reason))
    );
    const listeners = [
      listen<string>('timer:save-error', ({ payload }) => {
        error = payload;
      }),
      onSessionsCleared(() => {
        void refresh().catch((reason) => (error = String(reason)));
      }),
      onRoundChange((snapshot) => {
        void refresh().catch((reason) => (error = String(reason)));
        if (!$settings.notifications_enabled) return;
        const [title, body] =
          snapshot.round_type === 'short-break'
            ? [m.notification_short_break_title(), m.notification_short_break_body()]
            : snapshot.round_type === 'long-break'
              ? [m.notification_long_break_title(), m.notification_long_break_body()]
              : snapshot.previous_round_type === 'work'
                ? [m.notification_work_start_title(), m.notification_work_start_body()]
                : [m.notification_work_title(), m.notification_work_body()];
        void notificationShow(title, body).catch(() => {});
      }),
    ];
    void run(refresh);
    return () => {
      timer.close();
      for (const listener of listeners)
        void listener.then((unlisten) => unlisten()).catch(() => {});
    };
  });

  onMount(() => {
    const query = window.matchMedia('(max-width: 760px)');
    const apply = (matches: boolean) => {
      compact = matches;
      if (!matches) drawer = false;
    };
    apply(query.matches);
    const onChange = (event: MediaQueryListEvent) => apply(event.matches);
    query.addEventListener('change', onChange);
    return () => query.removeEventListener('change', onChange);
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="workspace" class:compact style:--round-color={roundColor}>
  <button
    type="button"
    class="drawer-toggle"
    aria-expanded={drawer}
    aria-controls="workspace-sidebar"
    inert={!!editor}
    onclick={() => (drawer = !drawer)}
  >
    <Icon name="sidebar" size={15} />
    <span>{m.focus_collections()}</span>
  </button>

  <WorkspaceSidebar
    {collections}
    {collectionId}
    {items}
    itemId={item?.id ?? null}
    activeItemId={$timerState.focus_item_id}
    activeRunning={$timerState.is_running}
    activePaused={$timerState.is_paused}
    activeElapsed={$timerState.elapsed_secs}
    {round}
    {hasMore}
    {drawer}
    {compact}
    blocked={!!editor}
    onSelectCollection={selectCollection}
    onSelectItem={selectItem}
    onLoadItems={() => void run(() => loadItems(true))}
    onNewCollection={() => openEditor({ kind: 'collection', id: null, name: '', parent: null })}
    onNewItem={() => openEditor({ kind: 'item', id: null, name: '', parent: collectionId })}
    onEdit={openEditor}
    onRenameItem={renameItem}
    onMoveItem={moveItem}
    onArchiveItem={archiveItem}
    onArchiveCollection={changeArchive}
    onDeleteCollection={deleteCollectionEntry}
  />

  <button
    type="button"
    class="scrim"
    class:show={compact && drawer}
    tabindex="-1"
    aria-label={m.focus_cancel()}
    onclick={() => (drawer = false)}
  ></button>

  <main inert={(compact && drawer) || !!editor}>
    <div class="toolbar">
      <Tooltip text={m.focus_overlay()}>
        <button
          type="button"
          class="icon-btn"
          aria-label={m.focus_overlay()}
          onclick={() => void run(toggleOverlay)}
        >
          <Icon name="overlay" />
        </button>
      </Tooltip>
      <Tooltip text={m.focus_resize()}>
        <button
          type="button"
          class="icon-btn"
          aria-label={m.focus_resize()}
          onclick={() => void run(restoreWorkspaceSize)}
        >
          <Icon name="resize" />
        </button>
      </Tooltip>
    </div>

    <div class="content" class:centered={!item} class:split={!!item}>
      {#if error}
        <div class="error-banner" role="alert">
          <span class="error-indicator" aria-hidden="true"></span>
          <p>{error}</p>
          <button
            type="button"
            class="icon-btn error-dismiss"
            aria-label={m.focus_cancel()}
            onclick={() => (error = '')}
          >
            <Icon name="close" size={13} />
          </button>
        </div>
      {/if}

      <FocusStage
        title={stageTitle}
        path={stagePath}
        {round}
        elapsed={$timerState.elapsed_secs}
        total={$timerState.total_secs}
        running={$timerState.is_running}
        paused={$timerState.is_paused}
        disabled={playDisabled}
        {renameActive}
        {workPips}
        primaryLabelOverride={primaryLabelOverride}
        sessionCount={$timerState.session_work_count}
        onPlay={play}
        countUp={$timerState.count_up}
        finishDisabled={!($timerState.is_running || $timerState.is_paused)}
        cyclePaused={$timerState.cycle_paused}
        onFinish={() => void run(timerFinish)}
        onSkip={() => void run(timerSkip)}
        onRenameActive={renameActiveItem}
      />

      {#if item}
        {@const selected = item}
        <DetailsCard
          itemId={selected.id}
          title={title(selected)}
          completedSecs={selected.completed_secs}
          {rounds}
          {moreRounds}
          canRename={selected.id !== 0 && !selectedCollection?.archived_at && !selected.archived_at}
          canMove={selected.id !== 0 && !selectedCollection?.archived_at && !selected.archived_at}
          canArchive={selected.id !== 0 && !selectedCollection?.archived_at}
          canDelete={selected.id !== 0}
          archived={!!selected.archived_at}
          {deleting}
          onRename={() =>
            openEditor({
              mode: 'rename',
              kind: 'item',
              id: selected.id,
              name: selected.title,
              parent: selected.collection_id,
            })}
          onMove={() =>
            openEditor({
              mode: 'move',
              kind: 'item',
              id: selected.id,
              name: selected.title,
              parent: selected.collection_id,
              previousParent: selected.collection_id,
            })}
          onArchive={() =>
            void run(async () => {
              await archiveFocusItem(selected.id, !selected.archived_at);
              await refresh();
            })}
          onDelete={() => void deleteItem(selected)}
          onLoadMore={() => void run(() => loadRounds(true))}
          live={detailsLive}
          running={$timerState.is_running}
          paused={$timerState.is_paused}
          elapsedSecs={$timerState.elapsed_secs}
          totalSecs={$timerState.total_secs}
        />
      {/if}
    </div>
  </main>

  {#if editor}
    {#key editor}
      <EditorModal
        {editor}
        {candidates}
        {saving}
        {error}
        {pathLabel}
        onsubmit={submit}
        oncancel={closeEditor}
      />
    {/key}
  {/if}
</div>

<style>
  .workspace {
    position: relative;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: clamp(254px, 24vw, 322px) minmax(0, 1fr);
    overflow: hidden;
  }

  .workspace::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 0;
    pointer-events: none;
    background:
      radial-gradient(
        100% 70% at 60% -12%,
        color-mix(in oklch, var(--round-color) 10%, transparent),
        transparent 58%
      ),
      radial-gradient(
        60% 50% at 96% 104%,
        color-mix(in oklch, var(--color-accent) 5%, transparent),
        transparent 70%
      );
    transition: background var(--dur-slower) var(--ease-out);
  }

  .drawer-toggle {
    display: none;
  }

  .scrim {
    display: none;
  }

  main {
    position: relative;
    z-index: 1;
    min-height: 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
    padding: 8px clamp(12px, 2.8vw, 32px) 26px;
    overflow-x: hidden;
    overflow-y: auto;
  }

  .toolbar {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
    min-height: 38px;
    flex-shrink: 0;
  }

  .icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-foreground-darker);
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .icon-btn:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-1);
    transform: translateY(-1px);
  }

  .icon-btn:active {
    transform: scale(0.94);
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: clamp(12px, 2vh, 20px);
    width: 100%;
    max-width: 820px;
    min-width: 0;
    margin-inline: auto;
    flex: 1;
    /* The clock stays anchored to the top of the content area: switching
       sessions changes the height of the details card and must never move it. */
    justify-content: flex-start;
    padding-top: clamp(4px, 1.8vh, 16px);
  }

  .content.centered {
    justify-content: flex-start;
  }

  /* Wide / maximised windows: keep the clock and the session details side by
     side instead of stretching an empty column on large monitors. */
  @media (min-width: 1180px) {
    .content.split {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(280px, 32%);
      align-items: start;
      /* Keep rows anchored to the top instead of centering them: the details
         card can grow or shrink with the selected session, and centering would
         drag the clock up and down as the user switches sessions. */
      align-content: start;
      column-gap: 18px;
      row-gap: clamp(12px, 2vh, 20px);
      max-width: 1240px;
    }

    .content.split > .error-banner {
      grid-column: 1 / -1;
    }

    .content.split > :global(.stage) {
      grid-column: 1;
      align-self: start;
    }

    .content.split > :global(.details) {
      grid-column: 2;
      align-self: start;
      position: sticky;
      top: 0;
    }
  }

  .error-banner {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    padding: 9px 10px 9px 12px;
    border: 1px solid color-mix(in oklch, var(--color-focus-round) 36%, transparent);
    border-radius: var(--radius-md);
    background: color-mix(in oklch, var(--color-focus-round) 10%, var(--surface-1));
    color: var(--color-foreground);
    font-size: var(--text-sm);
    animation: banner-in var(--dur-base) var(--ease-out) both;
  }

  .error-indicator {
    width: 7px;
    height: 7px;
    margin-top: 5px;
    border-radius: 50%;
    background: var(--color-focus-round);
    box-shadow: 0 0 8px color-mix(in oklch, var(--color-focus-round) 60%, transparent);
    flex-shrink: 0;
  }

  .error-banner p {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    line-height: 1.45;
  }

  .error-dismiss {
    width: 24px;
    height: 24px;
    flex-shrink: 0;
  }

  @keyframes banner-in {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-width: 760px) {
    .workspace {
      grid-template-columns: minmax(0, 1fr);
    }

    .drawer-toggle {
      position: absolute;
      top: 10px;
      left: 12px;
      z-index: 6;
      display: inline-flex;
      align-items: center;
      gap: 6px;
      min-height: 30px;
      padding: 5px 11px 5px 9px;
      border: 1px solid var(--stroke-1);
      border-radius: var(--radius-pill);
      background: color-mix(in oklch, var(--surface-2) 88%, transparent);
      backdrop-filter: blur(14px) saturate(1.08);
      color: var(--color-foreground-darker);
      font-size: var(--text-sm);
      font-weight: 500;
      cursor: pointer;
      box-shadow: var(--shadow-1);
      transition:
        color var(--dur-quick) var(--ease-out),
        border-color var(--dur-quick) var(--ease-out),
        transform var(--dur-quick) var(--ease-out);
    }

    .drawer-toggle:hover {
      color: var(--color-foreground);
      border-color: var(--stroke-2);
      transform: translateY(-1px);
    }

    .drawer-toggle[aria-expanded='true'] {
      color: var(--color-foreground);
      border-color: color-mix(in oklch, var(--color-accent) 42%, transparent);
    }

    main {
      padding-top: 52px;
    }

    .scrim {
      position: absolute;
      inset: 0;
      z-index: 4;
      display: block;
      opacity: 0;
      visibility: hidden;
      pointer-events: none;
      padding: 0;
      border: 0;
      background: color-mix(in oklch, var(--color-background) 44%, transparent);
      backdrop-filter: blur(3px);
      cursor: default;
      transition:
        opacity var(--dur-base) var(--ease-out),
        visibility var(--dur-base) var(--ease-out);
    }

    .scrim.show {
      opacity: 1;
      visibility: visible;
      pointer-events: auto;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .error-banner {
      animation: none;
    }

    .scrim {
      transition: none;
    }
  }
</style>
