<script setup lang="ts">
// The symbols of the window (docs/design.md, Symbole): stroke icons on a 16 grid, never filled. Size, stroke width, round caps and
// the colour of the text around them come from the class `ic` (styles/base.css), so a symbol carries nothing but its paths (logic/icons.ts).

import { ICONS, type IconName } from "../logic/icons";

defineProps<{ name: IconName }>();

// The "not installed" circle is dashed (the geometry of the symbol, in the units of its 16 grid).
const DASHED: ReadonlySet<IconName> = new Set<IconName>(["notInstalled"]);
</script>

<template>
  <svg class="ic" viewBox="0 0 16 16" aria-hidden="true" :stroke-dasharray="DASHED.has(name) ? '2.4 2.4' : undefined">
    <path v-for="d in ICONS[name]" :key="d" :d="d" />
  </svg>
</template>
