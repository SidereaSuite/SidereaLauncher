<script setup lang="ts">
import { FILTERS, type Filter } from "../logic/filter";
import { tr } from "../text";
import Icon from "./Icon.vue";
import StarMark from "./StarMark.vue";

defineProps<{ filter: Filter; checking: boolean }>();
defineEmits<{ filter: [value: Filter]; check: []; settings: [] }>();
</script>

<template>
  <header class="toolbar" role="toolbar" :aria-label="tr('app.name')">
    <StarMark />
    <span class="name">{{ tr("app.name") }}</span>
    <div class="seg" role="group" :aria-label="tr('filter.label')">
      <button v-for="value in FILTERS" :key="value" type="button" :aria-pressed="filter === value" @click="$emit('filter', value)">
        {{ tr(`filter.${value}`) }}
      </button>
    </div>
    <span class="grow"></span>
    <button type="button" class="btn" :disabled="checking" @click="$emit('check')">
      <Icon name="refresh" />
      {{ checking ? tr("toolbar.checking") : tr("toolbar.check") }}
    </button>
    <button type="button" class="btn icon ghost" :aria-label="tr('toolbar.settings')" :title="tr('toolbar.settings')" @click="$emit('settings')">
      <Icon name="settings" />
    </button>
  </header>
</template>

<style scoped>
.toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--s-8);
  min-height: var(--toolbar);
  padding: var(--s-8) var(--s-12);
  background: var(--chrome);
  border-bottom: var(--hairline) solid var(--line);
}
.name {
  font-weight: var(--fw-strong);
}
.seg {
  margin-left: var(--s-12);
}
</style>
