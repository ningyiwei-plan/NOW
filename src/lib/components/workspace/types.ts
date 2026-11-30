// Shared types for the Now view.
//
// `Editor` describes the state of the create / rename / move dialog. It is kept
// intentionally identical to the shape the workspace logic already used so the
// submit handler can stay behaviourally untouched.

export type Editor = {
  kind: 'collection' | 'item';
  id: number | null;
  name: string;
  parent: number | null;
  mode?: 'rename' | 'move';
  previousParent?: number | null;
  /** New session created from the hero Start button: begin the round after saving. */
  startAfterSave?: boolean;
};
