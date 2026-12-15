<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { groupByText, type Notice } from "../logic/licenses";
import { tr } from "../text";

// The licence notice (logic/licenses.ts, written by scripts/gen-licenses.ts), grouped by text: one entry per licence text with the
// packages that use it. The text is shown as text, never as markup. `notice` is null in a build that was made without the file.
const props = defineProps<{ notice: Notice | null }>();
const emit = defineEmits<{ close: [] }>();

const close = ref<HTMLButtonElement | null>(null);
onMounted(() => close.value?.focus());

const groups = computed(() => (props.notice ? groupByText(props.notice) : []));
const textOf = (key: string): string => props.notice?.texts[key] ?? "";
const NAMES_IN_SUMMARY = 3;
const names = (group: (typeof groups.value)[number]): string => {
  const first = group.packages.slice(0, NAMES_IN_SUMMARY).map((p) => p.name);
  return group.packages.length > NAMES_IN_SUMMARY ? `${first.join(", ")} …` : first.join(", ");
};
</script>

<template>
  <div class="scrim" @click.self="emit('close')" @keydown.esc="emit('close')">
    <section class="dialog" role="dialog" aria-modal="true" aria-labelledby="licences-title">
      <h2 id="licences-title">{{ tr("licences.title") }}</h2>
      <p v-if="!notice" class="muted">{{ tr("licences.missing") }}</p>
      <template v-else>
        <p class="muted">{{ tr("licences.intro") }}</p>
        <div class="list" tabindex="0" :aria-label="tr('licences.title')">
          <details v-for="group in groups" :key="group.text" class="group">
            <summary>
              <span class="mono">{{ group.licenses.join(", ") }}</span>
              <span class="muted">{{ names(group) }}</span>
            </summary>
            <p class="muted">{{ tr("licences.count", { count: group.packages.length }) }}</p>
            <ul class="packages mono">
              <li v-for="pkg in group.packages" :key="`${pkg.name}@${pkg.version}`">{{ pkg.name }} {{ pkg.version }}</li>
            </ul>
            <pre v-if="group.text" class="text mono">{{ textOf(group.text) }}</pre>
            <p v-else class="muted">{{ tr("licences.noText") }}</p>
          </details>
        </div>
      </template>
      <div class="actions">
        <button ref="close" type="button" class="btn" @click="emit('close')">{{ tr("action.close") }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.list {
  flex: 1;
  min-height: 0;
  overflow: auto;
  border-top: var(--hairline) solid var(--line);
}
.group {
  border-bottom: var(--hairline) solid var(--line);
  padding: var(--s-8) 0;
}
.group summary {
  display: flex;
  gap: var(--s-12);
  align-items: baseline;
  cursor: pointer;
}
.packages {
  margin: 0;
  padding-left: var(--s-16);
  font-size: var(--fs-s);
}
.text {
  margin: var(--s-8) 0 0;
  font-size: var(--fs-s);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
