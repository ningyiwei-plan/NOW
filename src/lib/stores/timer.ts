// Reactive timer state store.
// Populated by Tauri event listeners (timer:tick, timer:round-change, etc.).

import { writable } from 'svelte/store';
import type { TimerState } from '$lib/types';
import { listen } from '@tauri-apps/api/event';
import { getTimerState } from '$lib/ipc';

const initial: TimerState = {
  focus_item_id: null,
  round_type: 'work',
  previous_round_type: '',
  elapsed_secs: 0,
  total_secs: 25 * 60,
  count_up: false,
  is_running: false,
  is_paused: false,
  work_round_number: 1,
  work_rounds_total: 4,
  session_work_count: 1,
  cycle_work_done: 0,
  cycle_break_done: 0,
  cycle_work_total: 2,
  cycle_break_total: 2,
  cycle_paused: false,
};

export const timerState = writable<TimerState>(initial);

export function connectTimer(
  receive: (snapshot: TimerState) => void,
  onError: (error: unknown) => void
) {
  let closed = false;
  let revision = 0;
  const subscription = listen<TimerState>('timer:snapshot', ({ payload }) => {
    revision++;
    if (!closed) receive(payload);
  });
  async function sync() {
    await subscription;
    const before = revision;
    const snapshot = await getTimerState();
    if (!closed && before === revision) receive(snapshot);
  }
  const refresh = () => void sync().catch(onError);
  refresh();
  return {
    refresh,
    close() {
      closed = true;
      void subscription.then((unlisten) => unlisten()).catch(() => {});
    },
  };
}

export function formatClock(seconds: number) {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor(seconds / 60) % 60;
  const s = String(seconds % 60).padStart(2, '0');
  return h ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${String(m).padStart(2, '0')}:${s}`;
}
