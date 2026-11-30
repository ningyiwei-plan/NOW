import { invoke } from '@tauri-apps/api/core';

export interface Collection {
  id: number;
  parent_id: number | null;
  name: string;
  archived_at: number | null;
}

export interface FocusItem {
  id: number;
  collection_id: number | null;
  title: string;
  archived_at: number | null;
  last_started_at: number | null;
  completed_secs: number;
}

export interface FocusRound {
  started_at: number;
  duration_secs: number;
  completed: boolean;
}

export interface CollectionStats {
  total_seconds: number;
  groups: { id: number | null; name: string | null; seconds: number; rounds: number }[];
  /** Individual focus sessions directly inside the selected collection. */
  items: { id: number; title: string; seconds: number; rounds: number }[];
}

export const listCollections = () => invoke<Collection[]>('collection_list');
export const saveCollection = (id: number | null, parentId: number | null, name: string) =>
  invoke<number>('collection_save', { id, parentId, name });
export const renameCollection = (id: number, name: string) =>
  invoke<void>('collection_rename', { id, name });
export const archiveCollection = (id: number, archive: boolean) =>
  invoke<void>('collection_archive', { id, archive });
export const collectionArchiveCount = (id: number) =>
  invoke<[number, number]>('collection_archive_count', { id });
export const listFocusItems = (collectionId: number | null, offset: number) =>
  invoke<FocusItem[]>('focus_item_list', { collectionId, offset });
export const saveFocusItem = (id: number | null, collectionId: number | null, title: string) =>
  invoke<number>('focus_item_save', { id, collectionId, title });
export const renameFocusItem = (id: number, title: string) =>
  invoke<void>('focus_item_rename', { id, title });
export const archiveFocusItem = (id: number, archive: boolean) =>
  invoke<void>('focus_item_archive', { id, archive });
/** Permanently delete a focus session and all of its recorded rounds. */
export const deleteFocusItem = (id: number) => invoke<void>('focus_item_delete', { id });

/** Permanently delete a collection, its nested collections, items and history. */
export const deleteCollection = (id: number) => invoke<void>('collection_delete', { id });
export const getFocusContext = (id: number) =>
  invoke<[string, number | null]>('focus_item_context', { id });
export const getFocusRounds = (id: number, offset: number) =>
  invoke<FocusRound[]>('focus_item_rounds', { id, offset });
export const startFocus = (itemId: number) => invoke<void>('start_focus', { itemId });
export const toggleOverlay = () => invoke<void>('focus_overlay_toggle');
export const showMain = () => invoke<void>('focus_overlay_return');
export const restoreWorkspaceSize = () => invoke<void>('focus_workspace_resize');

/** Floating-timer layout mode, mirrored from the Rust window controller. */
export interface OverlayMode {
  docked: boolean;
  edge: string | null;
  expanded: boolean;
}

export const overlayState = () => invoke<OverlayMode>('focus_overlay_state');
/** Ask the Rust controller to grow/shrink a docked overlay for hover controls. */
export const setOverlayHover = (expanded: boolean) =>
  invoke<OverlayMode>('focus_overlay_hover', { expanded });
export const statsByCollection = (from: number, to: number, parentId: number | null) =>
  invoke<CollectionStats>('stats_by_collection', { from, to, parentId });

export function collectionPath(collections: Collection[], id: number | null): Collection[] {
  const path: Collection[] = [];
  while (id !== null) {
    const collection = collections.find((entry) => entry.id === id);
    if (!collection) break;
    path.unshift(collection);
    id = collection.parent_id;
  }
  return path;
}
