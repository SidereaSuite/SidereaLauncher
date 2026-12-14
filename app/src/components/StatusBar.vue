<script setup lang="ts">
defineProps<{ parts: string[] }>();
</script>

<template>
  <footer class="status" role="status">
    <span v-for="part in parts.slice(0, -1)" :key="part">{{ part }}</span>
    <span class="grow"></span>
    <span>{{ parts[parts.length - 1] }}</span>
  </footer>
</template>

<style scoped>
.status {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--s-4) var(--s-16);
  min-height: var(--status);
  padding: var(--s-4) var(--s-12);
  font: var(--fs-s) var(--font-mono);
  color: var(--muted);
  background: var(--chrome);
  border-top: var(--hairline) solid var(--line);
}
</style>
