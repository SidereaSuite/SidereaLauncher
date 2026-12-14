<script setup lang="ts">
import { onMounted, ref } from "vue";
import { api } from "../api";
import { lang, tr } from "../text";
import type { AppInfo } from "../types";
import NotesBody from "./NotesBody.vue";

defineProps<{ app: AppInfo }>();
const emit = defineEmits<{ close: [] }>();

const close = ref<HTMLButtonElement | null>(null);
const openReleases = (url: string): void => void api.openUrl(url);
onMounted(() => close.value?.focus());
</script>

<template>
  <div class="scrim" @click.self="emit('close')" @keydown.esc="emit('close')">
    <section class="dialog" role="dialog" aria-modal="true" aria-labelledby="notes-title">
      <h2 id="notes-title">{{ tr("notes.title", { name: app.name, version: app.available?.version ?? "" }) }}</h2>
      <NotesBody :text="app.available?.notes[lang] ?? ''" :empty="tr('notes.empty')" />
      <div class="actions">
        <button type="button" class="btn ghost" @click="openReleases(app.releasesUrl)">{{ tr("action.releases") }}</button>
        <button ref="close" type="button" class="btn" @click="emit('close')">{{ tr("action.close") }}</button>
      </div>
    </section>
  </div>
</template>
