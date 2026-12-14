<script setup lang="ts">
import { onMounted, ref } from "vue";
import { tr } from "../text";
import type { Settings } from "../types";

defineProps<{ settings: Settings }>();
const emit = defineEmits<{ close: []; autoCheck: [value: boolean] }>();

const version = __APP_VERSION__;
const close = ref<HTMLButtonElement | null>(null);
onMounted(() => close.value?.focus());

function onAutoCheck(event: Event): void {
  emit("autoCheck", (event.target as HTMLInputElement).checked);
}
</script>

<template>
  <div class="scrim" @click.self="emit('close')" @keydown.esc="emit('close')">
    <section class="dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title">
      <h2 id="settings-title">{{ tr("settings.title") }}</h2>
      <label class="line">
        <input type="checkbox" class="switch" :checked="settings.autoCheck" @change="onAutoCheck" />
        {{ tr("settings.autoCheck") }}
      </label>
      <dl class="facts">
        <div v-if="settings.installFolder" class="fact">
          <dt>{{ tr("settings.installFolder") }}</dt>
          <dd class="mono muted">{{ settings.installFolder }}</dd>
        </div>
        <div class="fact">
          <dt>{{ tr("settings.version") }}</dt>
          <dd class="mono muted">{{ version }}</dd>
        </div>
      </dl>
      <p class="muted">{{ tr("settings.licence") }}</p>
      <div class="actions">
        <button ref="close" type="button" class="btn" @click="emit('close')">{{ tr("action.close") }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.line {
  display: flex;
  align-items: center;
  gap: var(--s-8);
  min-height: var(--h-row);
}
.facts {
  display: flex;
  flex-direction: column;
  margin: 0;
  border-top: var(--hairline) solid var(--line);
}
.fact {
  display: flex;
  align-items: center;
  gap: var(--s-8);
  min-height: var(--h-row);
}
.fact + .fact {
  border-top: var(--hairline) solid var(--line);
}
.fact dt {
  margin: 0;
}
.fact dd {
  margin: 0 0 0 auto;
}
</style>
