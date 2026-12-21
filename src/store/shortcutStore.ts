import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export interface ShortcutInfo {
  name: string;
  /** formato del plugin: "shift+super+KeyC" */
  keys: string;
}

interface ShortcutList {
  available: boolean;
  actions: ShortcutInfo[];
}

export const useShortcuts = defineStore('shortcuts', () => {
  const available = ref<boolean>(true);
  const actions = ref<ShortcutInfo[]>([]);
  const isLoading = ref<boolean>(false);
  const error = ref<string | null>(null);

  async function fetchShortcuts() {
    isLoading.value = true;
    error.value = null;

    try {
      const list = await invoke<ShortcutList>('list_shortcuts');
      available.value = list.available;
      actions.value = list.actions;
    }
    catch (err) {
      error.value = String(err);
      console.error('Errore lettura scorciatoie:', err);
    }
    finally {
      isLoading.value = false;
    }
  }

  /** Lancia l'errore del backend, che il chiamante mostra */
  async function setShortcut(name: string, keys: string) {
    await invoke('set_shortcut', { name, keys });
    await fetchShortcuts();
  }

  fetchShortcuts();

  return {
    available,
    actions,
    isLoading,
    error,
    fetchShortcuts,
    setShortcut,
  };
});
