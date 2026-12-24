import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

/** x11: plugin global-shortcut; portal: portale GlobalShortcuts (Wayland) */
export type ShortcutBackend = 'x11' | 'portal' | 'none';

export interface ShortcutInfo {
  /** id dell'azione */
  name: string;
  /** id della personalizzazione a cui appartiene */
  customization: string;
  label: string;
  /** x11: "shift+super+KeyC"; portal: descrizione del desktop, vuota se non assegnata */
  trigger: string;
}

interface ShortcutList {
  backend: ShortcutBackend;
  actions: ShortcutInfo[];
}

export const useShortcuts = defineStore('shortcuts', () => {
  const backend = ref<ShortcutBackend>('none');
  const actions = ref<ShortcutInfo[]>([]);
  const isLoading = ref<boolean>(false);
  const error = ref<string | null>(null);

  async function fetchShortcuts() {
    isLoading.value = true;
    error.value = null;

    try {
      const list = await invoke<ShortcutList>('list_shortcuts');
      backend.value = list.backend;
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

  /**
   * Con il portale il desktop chiede conferma: ritorna quando l'utente ha risposto.
   * Lancia l'errore del backend, che il chiamante mostra.
   */
  async function setShortcut(name: string, keys: string) {
    await invoke('set_shortcut', { name, keys });
    await fetchShortcuts();
  }

  // il portale si apre in background e il desktop può cambiare i tasti in ogni momento
  listen('shortcuts-changed', fetchShortcuts);
  fetchShortcuts();

  return {
    backend,
    actions,
    isLoading,
    error,
    fetchShortcuts,
    setShortcut,
  };
});
