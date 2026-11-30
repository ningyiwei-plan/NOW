<script lang="ts">
  import { onMount } from 'svelte';
  import { check, type Update } from '@tauri-apps/plugin-updater';
  import { relaunch } from '@tauri-apps/plugin-process';
  import { ask } from '@tauri-apps/plugin-dialog';

  import { openLogDir, appVersion } from '$lib/ipc';
  import * as m from '$paraglide/messages.js';

  let version = $state('…');
  type UpdateStatus =
    | 'idle'
    | 'checking'
    | 'latest'
    | 'downloading'
    | 'installing'
    | 'error';
  let updateStatus = $state<UpdateStatus>('idle');
  let updateMessage = $state('');

  onMount(async () => {
    try {
      version = await appVersion();
    } catch {
      version = '—';
    }
  });

  async function checkForUpdates() {
    if (
      updateStatus === 'checking' ||
      updateStatus === 'downloading' ||
      updateStatus === 'installing'
    ) {
      return;
    }
    updateStatus = 'checking';
    updateMessage = '';
    let update: Update | null = null;
    try {
      update = await check();
    } catch (reason) {
      updateStatus = 'error';
      updateMessage = m.about_update_error({ error: String(reason) });
      return;
    }
    if (!update) {
      updateStatus = 'latest';
      return;
    }
    const install = await ask(m.about_update_available({ version: update.version }), {
      title: m.about_check_updates(),
      kind: 'info',
    });
    if (!install) {
      updateStatus = 'idle';
      return;
    }
    updateStatus = 'downloading';
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === 'Finished') updateStatus = 'installing';
      });
      await relaunch();
    } catch (reason) {
      updateStatus = 'error';
      updateMessage = m.about_update_error({ error: String(reason) });
    }
  }
</script>

<div class="section">
  <div class="hero">
    <img class="app-icon" src="/now-icon.png" alt="Now" width="64" height="64" />
    <div>
      <h2 class="name">Now</h2>
      <p class="version">Version {version}</p>
    </div>
  </div>

  <div class="links">
    <button
      class="link-row"
      onclick={checkForUpdates}
      disabled={updateStatus === 'checking' ||
        updateStatus === 'downloading' ||
        updateStatus === 'installing'}
    >
      <span>{m.about_check_updates()}</span>
      <span class="update-hint">
        {#if updateStatus === 'checking'}
          {m.about_update_checking()}
        {:else if updateStatus === 'latest'}
          {m.about_update_latest()}
        {:else if updateStatus === 'downloading'}
          {m.about_update_downloading()}
        {:else if updateStatus === 'installing'}
          {m.about_update_installed()}
        {/if}
      </span>
    </button>
    <button class="link-row" onclick={openLogDir}>
      <span>{m.about_open_log_folder()}</span>
      <svg width="12" height="12" viewBox="0 0 12 12" fill="none">
        <path
          d="M1 3.5C1 2.67 1.67 2 2.5 2H5l1 1.5H9.5C10.33 3.5 11 4.17 11 5v4.5C11 10.33 10.33 11 9.5 11h-7C1.67 11 1 10.33 1 9.5V3.5Z"
          stroke="currentColor"
          stroke-width="1.3"
          stroke-linejoin="round"
        />
      </svg>
    </button>
  </div>

  <p class="credit">MIT License · Copyright &copy; 2026 Now contributors.</p>
  {#if updateMessage}
    <p class="update-error">{updateMessage}</p>
  {/if}
</div>

<style>
  .section {
    display: flex;
    flex-direction: column;
    padding: 32px 20px;
    gap: 24px;
  }

  .hero {
    display: flex;
    align-items: center;
    gap: 20px;
  }

  .app-icon {
    display: block;
    width: 64px;
    height: 64px;
    flex-shrink: 0;
  }

  .name {
    font-size: 1.1rem;
    font-weight: 400;
    color: var(--color-short-round);
    letter-spacing: 0.04em;
    margin-bottom: 4px;
  }

  .version {
    font-size: 0.8rem;
    color: var(--color-foreground-darker, var(--color-foreground));
    letter-spacing: 0.04em;
  }

  .links {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--color-separator);
    border-radius: 6px;
    overflow: hidden;
  }

  .link-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    background: none;
    border: none;
    border-bottom: 1px solid var(--color-separator);
    cursor: pointer;
    color: var(--color-foreground);
    font-size: 0.85rem;
    letter-spacing: 0.02em;
    text-align: left;
    transition: background 0.12s;
  }

  .link-row:last-child {
    border-bottom: none;
  }

  .link-row:hover {
    background: var(--color-hover);
    color: var(--color-accent);
  }

  .update-hint {
    font-size: 0.72rem;
    color: color-mix(in oklch, var(--color-foreground) 62%, transparent);
  }

  .update-error {
    font-size: 0.72rem;
    line-height: 1.5;
    color: var(--color-danger, #f87171);
    word-break: break-word;
  }

  .credit {    font-size: 0.72rem;
    color: var(--color-foreground-darker, var(--color-foreground));
    opacity: 0.5;
    line-height: 1.6;
  }
</style>
