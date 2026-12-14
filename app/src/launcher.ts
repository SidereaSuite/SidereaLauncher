// The state of the window and what its buttons do: the apps as the shell reports them, the operation under way or failed per app, and
// the check for updates. Everything goes through a `Backend`, so the tests run it against a fake one.

import { reactive, ref, type Ref } from "vue";
import { toErrorInfo } from "./logic/errors";
import type { Operation } from "./logic/tile";
import type { AppInfo, Backend, ErrorInfo, Settings } from "./types";

export interface Launcher {
  apps: Ref<AppInfo[]>;
  settings: Ref<Settings | null>;
  operations: Record<string, Operation>;
  checking: Ref<boolean>;
  /** The apps could not be listed at all (the shell is not answering). */
  loadError: Ref<ErrorInfo | null>;
  start(): Promise<void>;
  check(): Promise<void>;
  install(id: string): Promise<void>;
  cancel(id: string): Promise<void>;
  uninstall(id: string): Promise<void>;
  open(id: string): Promise<void>;
  retry(id: string, what: "install" | "uninstall" | "open" | "check"): Promise<void>;
  setAutoCheck(autoCheck: boolean): Promise<void>;
  /** Stops listening for progress. */
  stop(): void;
}

export function createLauncher(backend: Backend): Launcher {
  const apps = ref<AppInfo[]>([]);
  const settings = ref<Settings | null>(null);
  const operations = reactive<Record<string, Operation>>({});
  const checking = ref(false);
  const loadError = ref<ErrorInfo | null>(null);
  let stopListening: (() => void) | null = null;

  const replaceApp = (next: AppInfo): void => {
    apps.value = apps.value.map((app) => (app.id === next.id ? next : app));
  };

  const refreshSettings = async (): Promise<void> => {
    settings.value = await backend.getSettings();
  };

  async function check(): Promise<void> {
    if (checking.value) return;
    checking.value = true;
    try {
      apps.value = await backend.checkUpdates();
      await refreshSettings();
      // A failure of an action is old news after a successful look at the feeds.
      for (const id of Object.keys(operations)) if (operations[id].failed) delete operations[id];
    } catch (error) {
      loadError.value = toErrorInfo(error);
    } finally {
      checking.value = false;
    }
  }

  async function run(id: string, type: "install" | "uninstall", work: () => Promise<AppInfo>): Promise<void> {
    if (operations[id] && !operations[id].failed) return;
    operations[id] = { type };
    try {
      replaceApp(await work());
      delete operations[id];
    } catch (error) {
      const info = toErrorInfo(error);
      // Cancelling is the user's own decision, not a failure.
      if (info.code === "cancelled") delete operations[id];
      else operations[id] = { type, failed: info };
    }
  }

  const install = (id: string): Promise<void> => run(id, "install", () => backend.installApp(id));
  const uninstall = (id: string): Promise<void> => run(id, "uninstall", () => backend.uninstallApp(id));

  async function open(id: string): Promise<void> {
    try {
      await backend.openApp(id);
      delete operations[id];
    } catch (error) {
      operations[id] = { type: "open", failed: toErrorInfo(error) };
    }
  }

  return {
    apps,
    settings,
    operations,
    checking,
    loadError,
    async start() {
      stopListening = await backend.onProgress((progress) => {
        const current = operations[progress.id];
        if (current?.failed) return;
        operations[progress.id] = { type: "install", progress };
      });
      try {
        apps.value = await backend.listApps();
        await refreshSettings();
      } catch (error) {
        loadError.value = toErrorInfo(error);
        return;
      }
      if (settings.value?.autoCheck) await check();
    },
    check,
    install,
    uninstall,
    open,
    async cancel(id) {
      await backend.cancelInstall(id);
    },
    async retry(id, what) {
      delete operations[id];
      if (what === "check") await check();
      else if (what === "open") await open(id);
      else if (what === "install") await install(id);
      else await uninstall(id);
    },
    async setAutoCheck(autoCheck) {
      settings.value = await backend.setAutoCheck(autoCheck);
    },
    stop() {
      stopListening?.();
    },
  };
}
