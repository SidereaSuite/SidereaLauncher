<script setup lang="ts">
// The symbols of the window (docs/design.md, Symbole): stroke icons on a 16 grid, never filled. Size, stroke width, round caps and
// the colour of the text around them come from the class `ic` (styles/base.css), so a symbol carries nothing but its paths.

const ICONS = {
  refresh: ["M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v2.4h-2.4"],
  settings: [
    "M8 5.8a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4z",
    "M8 1.8v1.7M8 12.5v1.7M1.8 8h1.7M12.5 8h1.7M3.6 3.6l1.2 1.2M11.2 11.2l1.2 1.2M12.4 3.6l-1.2 1.2M4.8 11.2l-1.2 1.2",
  ],
  download: ["M8 2.5v8M4.5 7.5L8 11l3.5-3.5M3 13.5h10"],
  check: ["M3 8.5l3.2 3.2L13 4.8"],
  notInstalled: ["M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z"],
  warning: ["M8 2.5l6 10.5H2z", "M8 6.8v3M8 11.6v.1"],
  phone: ["M5.3 1.5h5.4a.8.8 0 0 1 .8.8v11.4a.8.8 0 0 1-.8.8H5.3a.8.8 0 0 1-.8-.8V2.3a.8.8 0 0 1 .8-.8z", "M7.2 12.3h1.6"],
  package: ["M8 1.8l5.5 2.7v7L8 14.2l-5.5-2.7v-7z", "M2.5 4.5L8 7.2l5.5-2.7M8 7.2v7"],
  block: ["M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z", "M4.1 11.9l7.8-7.8"],
  clock: ["M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z", "M8 5v3.2l2.1 1.3"],
  working: ["M8 2.5a5.5 5.5 0 1 0 5.5 5.5"],
} as const;

export type IconName = keyof typeof ICONS;

defineProps<{ name: IconName }>();

// The "not installed" circle is dashed (the geometry of the symbol, in the units of its 16 grid).
const DASHED: ReadonlySet<IconName> = new Set<IconName>(["notInstalled"]);
</script>

<template>
  <svg class="ic" viewBox="0 0 16 16" aria-hidden="true" :stroke-dasharray="DASHED.has(name) ? '2.4 2.4' : undefined">
    <path v-for="d in ICONS[name]" :key="d" :d="d" />
  </svg>
</template>
