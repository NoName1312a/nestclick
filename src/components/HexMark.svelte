<script lang="ts">
  // The hexagon of GameNest with a pointer in it, drawn like src-tauri/icon.svg.
  let { size = 24 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="4 2 24 28" fill="none" aria-hidden="true">
  <path d="M16 3 27 9.3v13.4L16 29 5 22.7V9.3z" stroke-width="2" stroke-linejoin="round" />
  <circle cx="14.4" cy="13.6" r="5.2" stroke-opacity="0.6" stroke-width="1.3" />
  <path class="pointer" d="M14.4 13.6 22.4 17 18.8 18.5 17.2 22z" stroke-width="2.2" stroke-linejoin="round" />
</svg>

<style>
  svg {
    flex: none;
    stroke: var(--hole);
  }

  .pointer {
    fill: var(--ink);
    stroke: var(--chassis);
    paint-order: stroke;
  }
</style>
