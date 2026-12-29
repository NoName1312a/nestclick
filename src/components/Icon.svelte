<script lang="ts" module>
  // Drawn on a 20 x 20 grid with round ends, like the punched holes of the roll.
  const PATHS = {
    clicker: "M10 2.5v3M4.7 4.7l2.1 2.1M2.5 10h3M15.3 4.7l-2.1 2.1M9 9l8 3-3.4 1.6L12 17z",
    macro: "M3 6h4M10 6h1M14 6h3M3 10h1M7 10h6M16 10h1M3 14h2M8 14h1M12 14h5",
    image: "M3 6V3h3M14 3h3v3M17 14v3h-3M6 17H3v-3M7 7.5h6v5H7z",
    trigger: "M2 10s3-5 8-5 8 5 8 5-3 5-8 5-8-5-8-5zM10 8v4M8 10h4",
    script: "M7 5l-4 5 4 5M13 5l4 5-4 5",
    afk: "M3 5h6l-6 7h6M12 10h5l-5 6h5",
    clicktest: "M8 2.5h4M10 2.5V5M10 5a6.2 6.2 0 100 12.4A6.2 6.2 0 0010 5zM10 11.2l2.5-2.5",
    settings: "M3 6h8M15 6h2M3 14h2M9 14h8M11 4v4M5 12v4",
    plus: "M10 4v12M4 10h12",
    edit: "M4 16l1-4 8.5-8.5 3 3L8 15z",
    copy: "M7 7h9v9H7zM4 13V4h9",
    trash: "M4 6h12M8 6V4h4v2M6 6l1 10h6l1-10",
    undo: "M7 5L4 8l3 3M4 8h8a4 4 0 010 8H8",
    redo: "M13 5l3 3-3 3M16 8H8a4 4 0 000 8h4",
    up: "M5 12l5-5 5 5",
    down: "M5 8l5 5 5-5",
    play: "M7 4.5v11l8-5.5z",
    stop: "M6 6h8v8H6z",
    pause: "M7 5v10M13 5v10",
    record: "M10 7a3 3 0 100 6 3 3 0 000-6z",
    target: "M10 3v4M10 13v4M3 10h4M13 10h4",
    close: "M5 5l10 10M15 5L5 15",
  };
  export type IconName = keyof typeof PATHS;
  const FILLED = new Set<IconName>(["play", "stop", "record"]);
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg
  width="20"
  height="20"
  viewBox="0 0 20 20"
  fill={FILLED.has(name) ? "currentColor" : "none"}
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={PATHS[name]} />
</svg>
