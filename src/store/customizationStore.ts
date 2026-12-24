import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface SystemInfo {
  distro: string;
  desktop: string;
  session: string;
}

export interface CustomizationInfo {
  id: string;
  name: string;
  description: string;
  /** perché non è adatta a questo sistema; null se lo è */
  unavailable: string | null;
  /** ha le sue scorciatoie e ciò che ha avviato */
  active: boolean;
  /** perché non si è attivata, se ci ha provato */
  error: string | null;
  /** possibili conflitti con ciò che c'è fuori dall'app: solo segnalati */
  conflicts: string[];
  /** null se non c'è niente da installare */
  install: InstallInfo | null;
}

export interface InstallInfo {
  /** la copia dell'app è installata */
  installed: boolean;
}

export type InstallStep = 'install' | 'uninstall';

const commands: Record<InstallStep, string> = {
  install: 'install_customization',
  uninstall: 'uninstall_customization',
};

export interface InstallProgress {
  id: string;
  done: number;
  total: number | null;
}

interface CustomizationList {
  system: SystemInfo;
  customizations: CustomizationInfo[];
}

export const useCustomizations = defineStore('customizations', () => {
  const system = ref<SystemInfo | null>(null);
  const customizations = ref<CustomizationInfo[]>([]);
  const isLoading = ref<boolean>(false);
  const error = ref<string | null>(null);
  /** personalizzazione con un'operazione in corso */
  const busy = ref<string | null>(null);
  /** percentuale del download in corso; null se la dimensione non è nota */
  const progress = ref<number | null>(null);

  async function fetchCustomizations() {
    isLoading.value = true;
    error.value = null;

    try {
      const list = await invoke<CustomizationList>('list_customizations');
      system.value = list.system;
      customizations.value = list.customizations;
    }
    catch (err) {
      error.value = String(err);
      console.error('Errore lettura personalizzazioni:', err);
    }
    finally {
      isLoading.value = false;
    }
  }

  /** Installa o rimuove; l'errore resta in `error` */
  async function runStep(step: InstallStep, id: string) {
    busy.value = id;
    progress.value = step === 'install' ? 0 : null;
    let failure: string | null = null;
    try {
      await invoke(commands[step], { id });
    }
    catch (err) {
      failure = String(err);
      console.error(`Errore ${step} ${id}:`, err);
    }
    finally {
      busy.value = null;
      progress.value = null;
      await fetchCustomizations();
      error.value = failure;
    }
  }

  listen<InstallProgress>('install-progress', ({ payload }) => {
    if (payload.id === busy.value) {
      // senza arrotondare: la barra si muove in modo continuo
      progress.value = payload.total ? payload.done * 100 / payload.total : null;
    }
  });
  // all'avvio si attivano in background, dopo che la finestra è comparsa
  listen('customizations-changed', fetchCustomizations);
  fetchCustomizations();

  return {
    system,
    customizations,
    isLoading,
    error,
    busy,
    progress,
    fetchCustomizations,
    runStep,
  };
});
