<template>
  <!-- The four-pointed star of the suite. -->
  <svg class="star" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 1Q8 8 15 8Q8 8 8 15Q8 8 1 8Q8 8 8 1Z" /></svg>
</template>

<style scoped>
.star {
  flex: none;
  width: calc(var(--icon-size) + var(--s-4));
  height: calc(var(--icon-size) + var(--s-4));
  fill: var(--accent);
}
</style>
