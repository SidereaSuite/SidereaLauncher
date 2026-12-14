<script setup lang="ts">
import { computed } from "vue";
import { api } from "../api";
import { parseNotes, type Inline } from "../logic/markdown";

// Release notes drawn as text blocks (logic/markdown.ts); nothing from the notes becomes markup. A link is opened by the shell.
const props = defineProps<{ text: string; empty: string; label?: string }>();

const blocks = computed(() => parseNotes(props.text));

function openLink(href: string): void {
  void api.openUrl(href);
}

const isLink = (part: Inline): part is Extract<Inline, { type: "link" }> => part.type === "link";
</script>

<template>
  <div class="notes" tabindex="0" :aria-label="label">
    <p v-if="blocks.length === 0" class="muted">{{ empty }}</p>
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
