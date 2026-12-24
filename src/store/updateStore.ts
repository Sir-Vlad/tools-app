import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { InstallProgress } from '@/store/customizationStore';

export const useUpdate = defineStore('update', () => {
  /** versione nuova; null se non c'è */
  const version = ref<string | null>(null);
  const busy = ref<boolean>(false);
  /** percentuale del download in corso; null se la dimensione non è nota */
  const progress = ref<number | null>(null);
  const error = ref<string | null>(null);

  async function fetchUpdate() {
    try {
      version.value = await invoke<string | null>('available_update');
    }
    catch (err) {
      console.error('Errore lettura aggiornamento:', err);
    }
  }

  /** Se riesce l'app si riavvia; se no l'errore resta in `error` */
  async function install() {
    busy.value = true;
    progress.value = 0;
    error.value = null;
    try {
      await invoke('install_update');
    }
    catch (err) {
      error.value = String(err);
      busy.value = false;
      console.error('Errore aggiornamento:', err);
    }
  }

  listen<InstallProgress>('install-progress', ({ payload }) => {
    if (payload.id === 'update') {
      progress.value = payload.total ? payload.done * 100 / payload.total : null;
    }
  });
  // il controllo gira in background, dopo che la finestra è comparsa
  listen('update-available', fetchUpdate);
  fetchUpdate();

  return {
    version,
    busy,
    progress,
    error,
    install,
  };
});
