<script setup lang="ts">
import { onMounted, ref } from "vue";
import { tr } from "../text";

defineProps<{ title: string; body: string; confirm: string }>();
const emit = defineEmits<{ confirm: []; cancel: [] }>();

const cancel = ref<HTMLButtonElement | null>(null);
// The safe answer has the focus.
onMounted(() => cancel.value?.focus());
</script>

<template>
  <div class="scrim" @click.self="emit('cancel')" @keydown.esc="emit('cancel')">
    <section class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="confirm-title" aria-describedby="confirm-body">
      <h2 id="confirm-title">{{ title }}</h2>
      <p id="confirm-body" class="muted">{{ body }}</p>
      <div class="actions">
        <button ref="cancel" type="button" class="btn" @click="emit('cancel')">{{ tr("action.cancel") }}</button>
        <button type="button" class="btn danger" @click="emit('confirm')">{{ confirm }}</button>
      </div>
    </section>
  </div>
</template>
