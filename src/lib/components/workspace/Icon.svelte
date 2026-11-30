<script lang="ts">
  // Crisp 16px inline icon set. Every glyph is drawn on a 16-unit grid with a
  // 1.35–1.5 stroke so it stays sharp at 13–18px and inherits the theme colour
  // through currentColor.

  type IconName =
    | 'plus'
    | 'pencil'
    | 'move'
    | 'child'
    | 'archive'
    | 'restore'
    | 'trash'
    | 'play'
    | 'pause'
    | 'stop'
    | 'skip'
    | 'overlay'
    | 'resize'
    | 'close'
    | 'chevron'
    | 'folder'
    | 'clock'
    | 'check'
    | 'sidebar'
    | 'inbox';

  interface Props {
    name: IconName;
    size?: number;
  }

  let { name, size = 16 }: Props = $props();
</script>

<svg
  class="icon"
  width={size}
  height={size}
  viewBox="0 0 16 16"
  fill="none"
  aria-hidden="true"
  focusable="false"
>
  {#if name === 'plus'}
    <path
      d="M8 3.3v9.4M3.3 8h9.4"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
    />
  {:else if name === 'pencil'}
    <path
      d="M10.7 2.7l2.6 2.6-7.5 7.5-3.1.6.6-3.1 7.4-7.6z"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linejoin="round"
    />
  {:else if name === 'move'}
    <path
      d="M2.6 13.4V6.1a1 1 0 0 1 1-1h3.9"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M7.3 8.7l5.5-5.5M9 3.2h3.8v3.8"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if name === 'child'}
    <path
      d="M3 2.9v5.3a2.6 2.6 0 0 0 2.6 2.6h3"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M11.4 8v4.6M9.1 10.3h4.6"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linecap="round"
    />
  {:else if name === 'archive'}
    <rect
      x="2.2"
      y="3"
      width="11.6"
      height="2.9"
      rx="1.1"
      stroke="currentColor"
      stroke-width="1.35"
    />
    <path
      d="M3.5 5.9v5.5A1.7 1.7 0 0 0 5.2 13h5.6a1.7 1.7 0 0 0 1.7-1.6V5.9M6.4 8.6h3.2"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if name === 'restore'}
    <path
      d="M3.1 3.1v3.8h3.8"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M3.7 6.9A5.2 5.2 0 1 1 8 13.1"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
    />
  {:else if name === 'trash'}
    <path
      d="M2.9 4.4h10.2M6.3 4.4V3.2h3.4v1.2"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M4.3 4.4l.6 8a1.3 1.3 0 0 0 1.3 1.2h3.6a1.3 1.3 0 0 0 1.3-1.2l.6-8"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path d="M6.8 7v4M9.2 7v4" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
  {:else if name === 'play'}
    <path
      d="M5.4 3.4 12.7 8l-7.3 4.6V3.4Z"
      fill="currentColor"
      stroke="currentColor"
      stroke-width="1.3"
      stroke-linejoin="round"
    />
  {:else if name === 'pause'}
    <rect x="4.5" y="3.2" width="2.4" height="9.6" rx="1.15" fill="currentColor" />
    <rect x="9.1" y="3.2" width="2.4" height="9.6" rx="1.15" fill="currentColor" />
  {:else if name === 'stop'}
    <rect x="4.1" y="4.1" width="7.8" height="7.8" rx="2.1" fill="currentColor" />
  {:else if name === 'skip'}
    <path
      d="M4 3.5 10.4 8 4 12.5v-9Z"
      fill="currentColor"
      stroke="currentColor"
      stroke-width="1.2"
      stroke-linejoin="round"
    />
    <rect x="11.4" y="3.5" width="1.6" height="9" rx="0.8" fill="currentColor" />
  {:else if name === 'overlay'}
    <rect x="2" y="3.2" width="12" height="9.6" rx="2" stroke="currentColor" stroke-width="1.35" />
    <rect x="8.1" y="6.6" width="4.5" height="3.7" rx="1.1" fill="currentColor" />
  {:else if name === 'resize'}
    <path
      d="M9.6 2.8h3.6v3.6M6.4 13.2H2.8V9.6M13.2 2.8 9.4 6.6M2.8 13.2l3.8-3.8"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if name === 'close'}
    <path
      d="M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
    />
  {:else if name === 'chevron'}
    <path
      d="M4.2 6.2 8 10l3.8-3.8"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if name === 'folder'}
    <path
      d="M2.2 4.7A1.5 1.5 0 0 1 3.7 3.2h2L7.2 5h5.1a1.5 1.5 0 0 1 1.5 1.5v5a1.5 1.5 0 0 1-1.5 1.5H3.7a1.5 1.5 0 0 1-1.5-1.5v-6.8Z"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linejoin="round"
    />
  {:else if name === 'clock'}
    <circle cx="8" cy="8" r="5.6" stroke="currentColor" stroke-width="1.35" />
    <path
      d="M8 4.8v3.4l2.4 1.4"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if name === 'check'}
    <path
      d="M3.4 8.4l3.1 3.1 6.1-6.6"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  {:else if name === 'sidebar'}
    <rect
      x="2.1"
      y="3.2"
      width="11.8"
      height="9.6"
      rx="2"
      stroke="currentColor"
      stroke-width="1.35"
    />
    <path d="M6.6 3.4v9.2" stroke="currentColor" stroke-width="1.35" />
  {:else if name === 'inbox'}
    <path
      d="M2.4 9.2 4.2 4.4a1 1 0 0 1 .9-.65h5.8a1 1 0 0 1 .9.65l1.8 4.8"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M2.4 9.2h3l.9 1.5h3.4l.9-1.5h3v3a1.2 1.2 0 0 1-1.2 1.2H3.6a1.2 1.2 0 0 1-1.2-1.2v-3Z"
      stroke="currentColor"
      stroke-width="1.35"
      stroke-linejoin="round"
    />
  {/if}
</svg>

<style>
  .icon {
    display: block;
    flex-shrink: 0;
  }
</style>
