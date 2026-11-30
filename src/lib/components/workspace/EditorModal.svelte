<script lang="ts">
  import { onMount } from 'svelte';
  import * as m from '$paraglide/messages.js';
  import Icon from '$lib/components/workspace/Icon.svelte';
  import type { Editor } from '$lib/components/workspace/types';
  import type { Collection } from '$lib/ipc/focus';

  interface Props {
    editor: Editor;
    candidates: Collection[];
    saving: boolean;
    error: string;
    pathLabel: (id: number | null) => string;
    onsubmit: (name: string, parent: number | null) => void;
    oncancel: () => void;
  }

  let { editor, candidates, saving, error, pathLabel, onsubmit, oncancel }: Props = $props();

  const titleId = 'workspace-editor-title';
  const showName = $derived(editor.mode !== 'move');
  const showDestination = $derived(editor.mode !== 'rename');
  const submitLabel = $derived(editor.startAfterSave ? m.focus_save_and_start() : m.focus_save());
  const heading = $derived(
    editor.mode === 'rename'
      ? m.focus_rename()
      : editor.mode === 'move'
        ? m.focus_move()
        : editor.kind === 'collection'
          ? editor.parent === null
            ? m.focus_new_collection()
            : m.focus_new_child()
          : m.focus_new_item()
  );

  // Local field state; committed to the workspace only when the form submits so
  // a cancelled edit never mutates the underlying panel state. The modal is
  // mounted fresh for every edit, so these initial reads are intentional.
  // svelte-ignore state_referenced_locally
  let name = $state(editor.name);
  // svelte-ignore state_referenced_locally
  let parent = $state<number | null>(editor.parent);
  let inputEl = $state<HTMLInputElement | undefined>(undefined);
  let selectEl = $state<HTMLSelectElement | undefined>(undefined);
  let cardEl = $state<HTMLDivElement | undefined>(undefined);

  onMount(() => {
    if (showName) {
      inputEl?.focus();
      inputEl?.select();
    } else {
      selectEl?.focus();
    }
  });

  // Minimal focus trap: while the dialog is open, Tab cycles through the
  // controls of the card instead of escaping into the (inert) workspace chrome.
  function handleTab(event: KeyboardEvent) {
    if (event.key !== 'Tab' || !cardEl) return;
    const focusable = Array.from(
      cardEl.querySelectorAll<HTMLElement>(
        'button:not([disabled]):not([tabindex="-1"]), input:not([disabled]), select:not([disabled]), [href], [tabindex]:not([tabindex="-1"])'
      )
    );
    if (focusable.length === 0) return;
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    const current = document.activeElement;
    if (event.shiftKey && (current === first || !cardEl.contains(current))) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && (current === last || !cardEl.contains(current))) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

<svelte:window onkeydown={handleTab} />

<div class="modal-layer">
  <button
    type="button"
    class="scrim"
    tabindex="-1"
    aria-label={m.focus_cancel()}
    onclick={() => oncancel()}
  ></button>

  <div
    class="modal-card"
    role="dialog"
    aria-modal="true"
    aria-labelledby={titleId}
    bind:this={cardEl}
  >
    <header class="modal-head">
      <h2 id={titleId}>{heading}</h2>
      <button
        type="button"
        class="icon-btn"
        aria-label={m.focus_cancel()}
        onclick={() => oncancel()}
      >
        <Icon name="close" size={13} />
      </button>
    </header>

    <form
      onsubmit={(event) => {
        event.preventDefault();
        onsubmit(name, parent);
      }}
    >
      {#if showName}
        <label class="field">
          <span class="field-label">{m.focus_name()}</span>
          <input
            bind:this={inputEl}
            bind:value={name}
            required
            maxlength="80"
            autocomplete="off"
            spellcheck="false"
          />
        </label>
      {/if}

      {#if showDestination}
        <label class="field">
          <span class="field-label">{m.focus_destination()}</span>
          <select bind:this={selectEl} bind:value={parent}>
            <option value={null}
              >{editor.kind === 'collection' ? m.focus_root() : m.focus_uncategorized()}</option
            >
            {#each candidates as entry (entry.id)}
              <option value={entry.id}>{pathLabel(entry.id)}</option>
            {/each}
          </select>
        </label>
      {/if}

      {#if error}
        <p class="form-error" role="alert">{error}</p>
      {/if}

      <div class="modal-actions">
        <button type="button" class="ghost" onclick={() => oncancel()}>{m.focus_cancel()}</button>
        <button type="submit" class="primary" disabled={saving}>{submitLabel}</button>
      </div>
    </form>
  </div>
</div>

<style>
  .modal-layer {
    position: absolute;
    inset: 0;
    z-index: 30;
    display: grid;
    place-items: center;
    padding: 20px;
    animation: backdrop-in var(--dur-base) var(--ease-out) both;
  }

  .scrim {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    background: color-mix(in oklch, var(--color-background) 52%, transparent);
    backdrop-filter: blur(10px) saturate(1.05);
    cursor: default;
  }

  .modal-card {
    position: relative;
    z-index: 1;
    width: min(430px, 100%);
    max-height: 100%;
    overflow-y: auto;
    padding: 18px 20px 20px;
    border: 1px solid var(--stroke-2);
    border-radius: var(--radius-lg);
    background: linear-gradient(180deg, var(--surface-2), var(--surface-1));
    box-shadow: var(--shadow-pop);
    animation: modal-pop 340ms var(--ease-spring) both;
  }

  .modal-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 14px;
  }

  .modal-head h2 {
    min-width: 0;
    font-size: var(--text-lg);
    font-weight: 600;
    letter-spacing: -0.012em;
    overflow-wrap: anywhere;
  }

  .icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-foreground-darker);
    cursor: pointer;
    flex-shrink: 0;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  .icon-btn:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .field-label {
    font-size: var(--text-2xs);
    font-weight: 600;
    letter-spacing: var(--tracking-caps);
    text-transform: uppercase;
    color: var(--color-foreground-darker);
  }

  input,
  select {
    width: 100%;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid var(--stroke-2);
    border-radius: 9px;
    background: var(--surface-inset);
    color: var(--color-foreground);
    font: inherit;
    font-size: var(--text-md);
    transition:
      border-color var(--dur-quick) var(--ease-out),
      box-shadow var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out);
  }

  input:hover,
  select:hover {
    border-color: var(--stroke-3);
  }

  input:focus,
  select:focus {
    outline: none;
    border-color: color-mix(in oklch, var(--color-accent) 55%, transparent);
    box-shadow: 0 0 0 3px color-mix(in oklch, var(--color-accent) 16%, transparent);
  }

  select {
    cursor: pointer;
  }

  .form-error {
    padding: 7px 10px;
    border: 1px solid color-mix(in oklch, var(--color-focus-round) 38%, transparent);
    border-radius: 8px;
    background: color-mix(in oklch, var(--color-focus-round) 10%, transparent);
    color: var(--color-foreground);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
    animation: row-in var(--dur-base) var(--ease-out) both;
  }

  .modal-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }

  .ghost {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 34px;
    padding: 7px 16px;
    border: 1px solid var(--stroke-1);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-foreground-darker);
    font-size: var(--text-sm);
    font-weight: 500;
    cursor: pointer;
    transition:
      color var(--dur-quick) var(--ease-out),
      background-color var(--dur-quick) var(--ease-out),
      border-color var(--dur-quick) var(--ease-out),
      transform var(--dur-quick) var(--ease-out);
  }

  .ghost:hover {
    color: var(--color-foreground);
    background: var(--color-hover);
    border-color: var(--stroke-2);
    transform: translateY(-1px);
  }

  .primary {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 34px;
    padding: 7px 20px;
    border: 1px solid color-mix(in oklch, var(--color-accent) 46%, transparent);
    border-radius: var(--radius-pill);
    background: linear-gradient(
      180deg,
      color-mix(in oklch, var(--color-accent) 26%, var(--surface-3)),
      color-mix(in oklch, var(--color-accent) 15%, var(--surface-2))
    );
    color: var(--color-foreground);
    font-size: var(--text-sm);
    font-weight: 600;
    cursor: pointer;
    box-shadow: 0 6px 18px color-mix(in oklch, var(--color-accent) 20%, transparent);
    transition:
      transform var(--dur-quick) var(--ease-out),
      box-shadow var(--dur-base) var(--ease-out),
      filter var(--dur-quick) var(--ease-out);
  }

  .primary:hover:not(:disabled) {
    transform: translateY(-1px);
    filter: brightness(1.05);
    box-shadow: 0 10px 24px color-mix(in oklch, var(--color-accent) 28%, transparent);
  }

  .primary:active:not(:disabled) {
    transform: scale(0.97);
  }

  .primary:disabled {
    opacity: 0.5;
    cursor: default;
    box-shadow: none;
  }

  @keyframes backdrop-in {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  @keyframes modal-pop {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.965);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @keyframes row-in {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .modal-layer,
    .modal-card,
    .form-error {
      animation: none;
    }
  }
</style>
