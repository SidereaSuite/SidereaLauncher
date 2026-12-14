<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { api } from "../api";
import { parseNotes, type Inline } from "../logic/markdown";
import { lang, tr } from "../text";
import type { AppInfo } from "../types";

const props = defineProps<{ app: AppInfo }>();
const emit = defineEmits<{ close: [] }>();

const blocks = computed(() => parseNotes(props.app.available?.notes[lang] ?? ""));
const close = ref<HTMLButtonElement | null>(null);
onMounted(() => close.value?.focus());

function openLink(href: string): void {
  void api.openUrl(href);
}

// A link is drawn as text and opened by the shell; nothing from the notes becomes markup.
const isLink = (part: Inline): part is Extract<Inline, { type: "link" }> => part.type === "link";
</script>

<template>
  <div class="scrim" @click.self="emit('close')" @keydown.esc="emit('close')">
    <section class="dialog" role="dialog" aria-modal="true" aria-labelledby="notes-title">
      <h2 id="notes-title">{{ tr("notes.title", { name: app.name, version: app.available?.version ?? "" }) }}</h2>
      <div class="notes">
        <p v-if="blocks.length === 0" class="muted">{{ tr("notes.empty") }}</p>
        <template v-for="(block, index) in blocks" :key="index">
          <h3 v-if="block.type === 'heading'">
            <template v-for="(part, i) in block.content" :key="i">{{ part.text }}</template>
          </h3>
          <ul v-else-if="block.type === 'list'">
            <li v-for="(item, i) in block.items" :key="i">
              <template v-for="(part, j) in item" :key="j">
                <strong v-if="part.type === 'strong'">{{ part.text }}</strong>
                <em v-else-if="part.type === 'em'">{{ part.text }}</em>
                <code v-else-if="part.type === 'code'" class="mono">{{ part.text }}</code>
                <a v-else-if="isLink(part)" :href="part.href" @click.prevent="openLink(part.href)">{{ part.text }}</a>
                <template v-else>{{ part.text }}</template>
              </template>
            </li>
          </ul>
          <p v-else>
            <template v-for="(part, i) in block.content" :key="i">
              <strong v-if="part.type === 'strong'">{{ part.text }}</strong>
              <em v-else-if="part.type === 'em'">{{ part.text }}</em>
              <code v-else-if="part.type === 'code'" class="mono">{{ part.text }}</code>
              <a v-else-if="isLink(part)" :href="part.href" @click.prevent="openLink(part.href)">{{ part.text }}</a>
              <template v-else>{{ part.text }}</template>
            </template>
          </p>
        </template>
      </div>
      <div class="actions">
        <button type="button" class="btn ghost" @click="openLink(app.releasesUrl)">{{ tr("action.releases") }}</button>
        <button ref="close" type="button" class="btn" @click="emit('close')">{{ tr("action.close") }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.notes {
  overflow-y: auto;
  user-select: text;
  -webkit-user-select: text;
  font-size: var(--fs-text);
  line-height: var(--lh-text);
}
.notes h3 {
  margin: var(--s-12) 0 var(--s-4);
  font-size: var(--fs);
}
.notes ul {
  margin: 0;
  padding-left: var(--s-16);
}
.notes li + li {
  margin-top: var(--s-4);
}
.notes a {
  color: var(--accent-ink);
}
.notes code {
  font-size: var(--fs-s);
}
</style>
