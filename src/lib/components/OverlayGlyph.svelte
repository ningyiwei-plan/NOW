<script lang="ts">
  // Leading glyph shared by the floating timer and the appearance picker.
  interface Props {
    name: string;
    imageUrl?: string | null;
    running?: boolean;
    size?: number;
  }

  let { name, imageUrl = null, running = false, size = 15 }: Props = $props();
</script>

{#if name === 'custom' && imageUrl}
  <img class="glyph-image" src={imageUrl} alt="" style:width={`${size}px`} style:height={`${size}px`} />
{:else if name === 'meter'}
  <span class="meter" class:running aria-hidden="true" style:--glyph-size={`${size}px`}>
    <i></i><i></i><i></i><i></i>
  </span>
{:else if name === 'dot'}
  <span class="glyph" aria-hidden="true" style:--glyph-size={`${size}px`}>
    <span class="dot-core"></span>
  </span>
{:else if name === 'tomato'}
  <svg class="glyph-svg" width={size} height={size} viewBox="0 0 16 16" aria-hidden="true">
    <circle cx="8" cy="9.1" r="4.6" fill="currentColor" opacity="0.9" />
    <path
      d="M8 4.8c-.2-1.3.2-2.3 1.2-3 .3.9.3 1.9-.1 2.7M8 4.8c-1-.9-2.2-1.1-3.4-.6.5.9 1.3 1.6 2.4 1.8"
      fill="none"
      stroke="currentColor"
      stroke-width="1.1"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
{:else if name === 'hourglass'}
  <svg class="glyph-svg" width={size} height={size} viewBox="0 0 16 16" aria-hidden="true">
    <path
      d="M4.2 2.4h7.6M4.2 13.6h7.6M5 2.4c0 2.3 1.2 3.5 3 4.6-1.8 1.1-3 2.3-3 4.6m6-9.2c0 2.3-1.2 3.5-3 4.6 1.8 1.1 3 2.3 3 4.6"
      fill="none"
      stroke="currentColor"
      stroke-width="1.15"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path d="M6.4 11.9c.4-.9 1-1.4 1.6-1.8.6.4 1.2.9 1.6 1.8Z" fill="currentColor" opacity="0.8" />
  </svg>
{:else if name === 'moon'}
  <svg class="glyph-svg" width={size} height={size} viewBox="0 0 16 16" aria-hidden="true">
    <path
      d="M12.4 9.6A5 5 0 0 1 6.4 3.6a5.1 5.1 0 1 0 6 6Z"
      fill="currentColor"
      opacity="0.92"
    />
  </svg>
{/if}

<style>
  .meter {
    display: inline-flex;
    align-items: flex-end;
    justify-content: center;
    gap: 1.5px;
    width: var(--glyph-size);
    height: var(--glyph-size);
    flex-shrink: 0;
  }

  .meter i {
    display: block;
    width: 2px;
    height: 42%;
    border-radius: 2px;
    background: currentColor;
    opacity: 0.85;
  }

  .meter.running i {
    animation: meter-bounce 1.1s var(--ease-out) infinite;
  }

  .meter.running i:nth-child(2) {
    animation-delay: 0.14s;
  }
  .meter.running i:nth-child(3) {
    animation-delay: 0.28s;
  }
  .meter.running i:nth-child(4) {
    animation-delay: 0.42s;
  }

  .glyph {
    display: inline-grid;
    place-items: center;
    width: var(--glyph-size);
    height: var(--glyph-size);
    flex-shrink: 0;
  }

  .dot-core {
    width: 55%;
    height: 55%;
    border-radius: 50%;
    background: currentColor;
    box-shadow: 0 0 0 2.5px color-mix(in oklch, currentColor 22%, transparent);
  }

  .glyph-svg {
    display: block;
    flex-shrink: 0;
  }

  .glyph-image {
    display: block;
    border-radius: 4px;
    object-fit: cover;
    flex-shrink: 0;
  }

  @keyframes meter-bounce {
    0%,
    100% {
      height: 30%;
      opacity: 0.55;
    }
    40% {
      height: 92%;
      opacity: 1;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .meter.running i {
      animation: none;
    }
  }
</style>
