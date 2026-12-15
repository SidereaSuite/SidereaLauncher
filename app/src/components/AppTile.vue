<script setup lang="ts">
import { computed } from "vue";
import { errorMessage } from "../logic/errors";
import { versionWithDate } from "../logic/format";
import type { ActionId, Tile } from "../logic/tile";
import { lang, tr } from "../text";
import type { AppInfo } from "../types";
import Icon from "./Icon.vue";
import type { IconName } from "../logic/icons";
import StarMark from "./StarMark.vue";

const props = defineProps<{ app: AppInfo; tile: Tile; system: string }>();
defineEmits<{ action: [id: ActionId] }>();

// The icons of the apps: one SVG per app id in assets/app-icons; an app without one gets the star of the suite.
const icons = import.meta.glob<string>("../assets/app-icons/*.svg", { eager: true, query: "?url", import: "default" });
const iconUrl = computed(() => icons[`../assets/app-icons/${props.app.id}.svg`]);


interface StateLine {
  icon: IconName;
  tone: "ok" | "accent" | "danger" | "muted";
  text: string;
}

const stateLine = computed<StateLine>(() => {
  const tile = props.tile;
  switch (tile.kind) {
    case "notInstalled":
      return { icon: "notInstalled", tone: "muted", text: tr("state.notInstalled") };
    case "upToDate":
      return { icon: "check", tone: "ok", text: tr("state.upToDate") };
    case "installed":
      return { icon: "check", tone: "muted", text: tr("state.installed") };
    case "updateAvailable":
      return { icon: "download", tone: "accent", text: tr("state.updateAvailable") };
    case "working":
      return { icon: "working", tone: "accent", text: tr(`state.${tile.phase}`) };
    case "removing":
      return { icon: "working", tone: "accent", text: tr("state.removing") };
    case "error":
      return { icon: "warning", tone: "danger", text: tr(tile.source === "check" ? "state.checkFailed" : "state.failed") };
    case "iphoneOnly":
      return { icon: "phone", tone: "muted", text: tr("state.iphoneOnly") };
    case "notForSystem":
      return { icon: "block", tone: "muted", text: tr("state.notForSystem", { system: props.system }) };
    case "systemPackage":
      return { icon: "package", tone: "muted", text: tr("state.systemPackage") };
    case "noBuild":
      return { icon: "block", tone: "muted", text: tr("state.noBuild") };
    case "comingSoon":
      return { icon: "clock", tone: "muted", text: tr("state.comingSoon") };
  }
});

const percent = computed(() => (props.tile.kind === "working" ? props.tile.percent : null));
const message = computed(() => (props.tile.kind === "error" ? errorMessage(props.tile.error, props.app.name, lang) : null));
// An app that is coming soon has nothing available; its installed row shows only for a copy that is already on the machine.
const showInstalledRow = computed(() => props.app.supportedHere && (!props.app.comingSoon || props.app.installed !== null));
const showAvailableRow = computed(() => props.app.supportedHere && !props.app.comingSoon);
const installedText = computed(() => props.app.installed?.version ?? "–");
const availableText = computed(() => {
  const available = props.app.available;
  return available ? versionWithDate(available.version, available.pubDate, lang) : "–";
});
const description = computed(() => props.app.description[lang]);
</script>

<template>
  <article class="tile" :aria-labelledby="`tile-${app.id}`" :data-state="tile.kind">
    <div class="head">
      <img v-if="iconUrl" class="icon" :src="iconUrl" alt="" />
      <span v-else class="icon fallback"><StarMark /></span>
      <div class="title">
        <h2 :id="`tile-${app.id}`">{{ app.name }}</h2>
      </div>
    </div>

    <p class="desc muted">{{ description }}</p>

    <div class="state" :class="stateLine.tone" role="status">
      <Icon :name="stateLine.icon" />
      {{ stateLine.text }}
      <span v-if="percent !== null" class="mono">{{ percent }} %</span>
    </div>
    <div
      v-if="tile.kind === 'working'"
      class="meter"
      role="progressbar"
      :aria-label="stateLine.text"
      aria-valuemin="0"
      aria-valuemax="100"
      :aria-valuenow="percent ?? undefined"
    >
      <div class="fill" :class="{ unknown: percent === null }" :style="{ width: `${percent ?? 100}%` }"></div>
    </div>
    <p v-if="message" class="note">{{ message }}</p>
    <p v-else-if="tile.kind === 'systemPackage'" class="note muted">{{ tr("hint.systemPackage") }}</p>
    <p v-else-if="tile.kind === 'comingSoon'" class="note muted">{{ tr("hint.comingSoon", { name: app.name }) }}</p>
    <p v-else-if="tile.kind === 'iphoneOnly' && app.comingSoon" class="note muted">{{ tr("hint.iphoneSoon", { name: app.name }) }}</p>

    <dl v-if="showInstalledRow" class="rows">
      <div class="row">
        <dt>{{ tr("row.installed") }}</dt>
        <dd class="mono muted">{{ installedText }}</dd>
      </div>
      <div v-if="showAvailableRow" class="row">
        <dt>{{ tr("row.available") }}</dt>
        <dd class="mono" :class="tile.kind === 'updateAvailable' ? 'strong' : 'muted'">{{ availableText }}</dd>
      </div>
    </dl>

    <div class="actions">
      <button
        v-for="action in tile.actions"
        :key="action.id"
        type="button"
        class="btn"
        :class="{ primary: action.primary }"
        @click="$emit('action', action.id)"
      >
        {{ tr(`action.${action.id}`) }}
      </button>
    </div>
    <div v-if="tile.extras.length > 0" class="extras">
      <button
        v-for="action in tile.extras"
        :key="action.id"
        type="button"
        class="btn ghost small"
        :class="{ danger: action.id === 'uninstall' }"
        @click="$emit('action', action.id)"
      >
        {{ tr(`action.${action.id}`) }}
      </button>
    </div>
  </article>
</template>

<style scoped>
.tile {
  display: flex;
  flex-direction: column;
  gap: var(--s-12);
  padding: var(--s-16);
  background: var(--panel);
  border: var(--hairline) solid var(--line);
  border-radius: var(--r-l);
}
.head {
  display: flex;
  align-items: center;
  gap: var(--s-12);
}
.icon {
  flex: none;
  width: var(--icon-tile);
  height: var(--icon-tile);
}
.icon.fallback {
  display: grid;
  place-items: center;
  background: var(--raised);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
}
.title {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
  min-width: 0;
}
.title h2 {
  margin: 0;
  font-size: var(--fs-l);
}
.tile[data-state="comingSoon"] .title h2 {
  color: var(--muted);
}
.desc {
  margin: 0;
  /* two lines of the description keep the tiles of a shelf level with each other */
  min-height: calc(2 * 1em * var(--lh));
}
.note {
  margin: 0;
  font-size: var(--fs-s);
}
.meter {
  height: var(--meter-h);
  background: var(--field);
  border: var(--hairline) solid var(--line);
  border-radius: var(--r);
  overflow: hidden;
}
.fill {
  height: 100%;
  background: var(--accent);
}
.fill.unknown {
  opacity: var(--o-disabled);
}
@media (prefers-reduced-motion: no-preference) {
  .fill {
    transition: width var(--dur) var(--ease);
  }
}
.rows {
  display: flex;
  flex-direction: column;
  margin: 0;
  border-top: var(--hairline) solid var(--line);
}
.row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--s-8);
  min-height: var(--h-row);
}
.row + .row {
  border-top: var(--hairline) solid var(--line);
}
.row dt {
  margin: 0;
  white-space: nowrap;
}
.row dd {
  margin: 0 0 0 auto;
  font-size: var(--fs-s);
  white-space: nowrap;
}
.row dd.strong {
  color: var(--text);
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--s-8);
  margin-top: auto;
}
.extras {
  display: flex;
  flex-wrap: wrap;
  gap: var(--s-4);
  margin: calc(-1 * var(--s-4)) calc(-1 * var(--s-8)) 0;
}
.btn.small {
  padding: 0 var(--s-8);
  font-weight: var(--fw);
  color: var(--muted);
}
.btn.small.danger {
  color: var(--danger);
}
</style>
