import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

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

  fetchCustomizations();

  return {
    system,
    customizations,
    isLoading,
    error,
    fetchCustomizations,
  };
});
