<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { api } from "../api";
import { installBlock, RELEASES_URL, splitNotes } from "../logic/updates";
import type { createSelfUpdate } from "../selfUpdate";
import NotesBody from "./NotesBody.vue";
import { lang, tr } from "../text";

// The dialog of a new launcher: what is new (the notes in the language of the window, drawn as text, never as HTML), then Install and
// restart, Later or Skip this version. Esc means Later. The flow is selfUpdate.ts; this only shows its state.
const props = defineProps<{ flow: ReturnType<typeof createSelfUpdate>; busy: boolean }>();

const state = props.flow.state;
const update = computed(() => state.update);
const block = computed(() => (update.value ? installBlock(update.value.canInstall, props.busy) : null));
const notes = computed(() => (update.value ? splitNotes(update.value.notes, lang) : ""));
const progressText = computed(() => {
  if (state.progress === null) return tr("update.downloading");
  return state.progress >= 1 ? tr("update.installing") : tr("update.downloadingPercent", { percent: Math.round(state.progress * 100) });
});
const version = __APP_VERSION__;

const primary = ref<HTMLButtonElement | null>(null);
const later = ref<HTMLButtonElement | null>(null);
// The focus goes to Install and restart when that works, else to Later.
onMounted(() => (primary.value && !primary.value.disabled ? primary.value : later.value)?.focus());

const openReleases = (): void => void api.openUrl(RELEASES_URL);
</script>

<template>
  <div v-if="update" class="scrim" @keydown.esc="props.flow.later()">
    <section class="dialog" role="dialog" aria-modal="true" aria-labelledby="self-update-title">
      <h2 id="self-update-title">{{ tr("update.title", { version: update.version }) }}</h2>
      <p class="muted">{{ tr("update.current", { version }) }}</p>

      <div class="cap">{{ tr("update.notes") }}</div>
      <NotesBody class="box" :text="notes" :empty="tr('update.noNotes')" :label="tr('update.notes')" />

      <p v-if="block === 'unsupported'" class="hint" role="note">
        {{ tr("update.unsupported") }}
        <button type="button" class="link" @click="openReleases">{{ tr("update.releasePage") }}</button>
      </p>
      <p v-else-if="block === 'busy'" class="hint" role="note">{{ tr("update.busy") }}</p>
      <p v-if="state.error" class="hint" role="alert">{{ tr("update.failed", { detail: state.error }) }}</p>

      <div v-if="state.installing" class="prog" role="status">
        <span>{{ progressText }}</span>
        <div class="bar"><i :style="{ width: `${(state.progress ?? 0) * 100}%` }" /></div>
      </div>

      <div class="actions">
        <button type="button" class="btn ghost skip" :disabled="state.installing" @click="props.flow.skip()">{{ tr("update.skip") }}</button>
        <button ref="later" type="button" class="btn" :disabled="state.installing" @click="props.flow.later()">{{ tr("update.later") }}</button>
        <button
          ref="primary"
          type="button"
          class="btn primary"
          :disabled="state.installing || block !== null"
          @click="props.flow.install(props.busy)"
        >
          {{ tr("update.install") }}
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.cap {
  margin-top: var(--s-4);
  font-size: var(--fs-s);
  color: var(--muted);
}
.box {
  min-height: var(--notes-min-h);
  max-height: var(--notes-max-h);
  padding: var(--s-8);
  background: var(--field);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r);
}
.hint {
  padding: var(--s-8) var(--s-8) var(--s-8) var(--s-12);
  font-size: var(--fs-s);
  line-height: var(--lh);
  overflow-wrap: anywhere;
  background: linear-gradient(to right, var(--accent) var(--s-4), var(--accent-soft) var(--s-4));
  border-radius: var(--r);
}
.link {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent-ink);
  text-decoration: underline;
  cursor: default;
}
.prog {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
  font-size: var(--fs-s);
  color: var(--muted);
}
.bar {
  height: var(--meter-h);
  overflow: hidden;
  background: var(--raised);
  border-radius: var(--r);
}
.bar i {
  display: block;
  height: 100%;
  background: var(--accent);
  border-radius: var(--r);
}
/* The three answers do not always fit one row in a language with longer words; Skip this version then stays on the left, in a row of its own. */
.actions {
  flex-wrap: wrap;
}
.skip {
  margin-right: auto;
}
</style>
