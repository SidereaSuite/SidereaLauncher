<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { api } from "./api";
import { demoStartupInstalls } from "./demo";
import { scenario } from "./api";
import { createLauncher } from "./launcher";
import { errorMessage } from "./logic/errors";
import { appsForThisSystem, countApps, filterApps, type Filter } from "./logic/filter";
import { statusParts, summaryLine } from "./logic/summary";
import { deriveTile, type ActionId } from "./logic/tile";
import { lang, tr } from "./text";
import type { AppInfo } from "./types";
import AppTile from "./components/AppTile.vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";
import NotesDialog from "./components/NotesDialog.vue";
import SettingsDialog from "./components/SettingsDialog.vue";
import StatusBar from "./components/StatusBar.vue";
import Toolbar from "./components/Toolbar.vue";

const launcher = createLauncher(api);
const filter = ref<Filter>("all");
const showSettings = ref(false);
const notesFor = ref<AppInfo | null>(null);
const confirmUninstall = ref<AppInfo | null>(null);

const here = computed(() => appsForThisSystem(launcher.apps.value));
const counts = computed(() => countApps(here.value));
const shown = computed(() => filterApps(here.value, filter.value));
const summary = computed(() => summaryLine(counts.value, lang));
const status = computed(() =>
  statusParts(counts.value, launcher.settings.value?.lastChecked ?? null, launcher.checking.value, lang),
);
const system = computed(() => tr(`platform.${launcher.settings.value?.os ?? "macos"}`));
const emptyText = computed(() => (filter.value === "installed" ? tr("empty.installed") : tr("empty.updates")));

const tileOf = (app: AppInfo) => deriveTile(app, launcher.operations[app.id]);

function onAction(app: AppInfo, action: ActionId): void {
  switch (action) {
    case "install":
    case "update":
      void launcher.install(app.id);
      break;
    case "open":
      void launcher.open(app.id);
      break;
    case "uninstall":
      confirmUninstall.value = app;
      break;
    case "cancel":
      void launcher.cancel(app.id);
      break;
    case "whatsNew":
      notesFor.value = app;
      break;
    case "retry": {
      const tile = tileOf(app);
      if (tile.kind === "error") void launcher.retry(app.id, tile.retry);
      break;
    }
  }
}

function onUninstall(): void {
  const app = confirmUninstall.value;
  confirmUninstall.value = null;
  if (app) void launcher.uninstall(app.id);
}

onMounted(async () => {
  document.documentElement.lang = lang;
  await launcher.start();
  for (const id of demoStartupInstalls(scenario)) void launcher.install(id);
});
onUnmounted(() => launcher.stop());
</script>

<template>
  <div class="window">
    <Toolbar :filter="filter" :checking="launcher.checking.value" @filter="filter = $event" @check="launcher.check()" @settings="showSettings = true" />

    <main class="page">
      <div class="heading">
        <h1>{{ tr("page.title") }}</h1>
        <p class="muted">{{ summary }}</p>
      </div>

      <div v-if="launcher.loadError.value" class="empty" role="alert">
        <p>{{ errorMessage(launcher.loadError.value, "", lang) }}</p>
        <button type="button" class="btn" @click="launcher.start()">{{ tr("action.retry") }}</button>
      </div>
      <p v-else-if="shown.length === 0 && launcher.apps.value.length > 0" class="muted empty">{{ emptyText }}</p>
      <div v-else class="shelf">
        <AppTile v-for="app in shown" :key="app.id" :app="app" :tile="tileOf(app)" :system="system" @action="onAction(app, $event)" />
      </div>
    </main>

    <StatusBar :parts="status" />

    <NotesDialog v-if="notesFor" :app="notesFor" @close="notesFor = null" />
    <ConfirmDialog
      v-if="confirmUninstall"
      :title="tr('confirm.uninstall.title', { name: confirmUninstall.name })"
      :body="tr(launcher.settings.value?.os === 'windows' ? 'confirm.uninstall.installer' : 'confirm.uninstall.trash', { name: confirmUninstall.name })"
      :confirm="tr('action.uninstall')"
      @confirm="onUninstall"
      @cancel="confirmUninstall = null"
    />
    <SettingsDialog
      v-if="showSettings && launcher.settings.value"
      :settings="launcher.settings.value"
      @close="showSettings = false"
      @auto-check="launcher.setAutoCheck($event)"
    />
  </div>
</template>

<style scoped>
.window {
  display: flex;
  flex-direction: column;
  height: 100%;
}
.page {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: var(--s-16);
  padding: var(--s-24);
  overflow-y: auto;
}
.heading {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
}
.heading h1 {
  margin: 0;
  font-size: var(--fs-xl);
  line-height: 1.2;
}
.heading p {
  margin: 0;
}
/* Three tiles in a row; fewer tiles keep their width instead of stretching over the window. */
.shelf {
  display: grid;
  grid-template-columns: repeat(var(--shelf-columns), minmax(0, 1fr));
  gap: var(--s-12);
  align-items: stretch;
}
.empty {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--s-12);
  margin: 0;
}
</style>
