// Date formatting helpers shared by the workspace sidebar and details card.
// Dates are stored by the backend as unix seconds.

/** Compact "last started" stamp for dense sidebar rows, e.g. "11/29 18:52". */
export function formatShortStamp(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toLocaleString(undefined, {
    month: 'numeric',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

/** Full locale stamp for the rounds timeline. */
export function formatFullStamp(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toLocaleString();
}

/** ISO timestamp for the <time datetime> attribute. */
export function isoStamp(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toISOString();
}
