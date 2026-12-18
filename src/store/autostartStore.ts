import { defineStore } from 'pinia';
import { ref } from 'vue';
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';

export const useAutostart = defineStore('autostart', () => {
  const autostart = ref<boolean>(false);
  const isLoading = ref<boolean>(false);
  const error = ref<string | null>(null);

  async function fetchAutostart() {
    isLoading.value = true;
    error.value = null;

    try {
      autostart.value = await isEnabled();
    }
    catch (err) {
      error.value = String(err);
      console.error('Errore lettura autostart:', err);
    }
    finally {
      isLoading.value = false;
    }
  }

  async function toggle() {
    const next = !autostart.value;
    error.value = null;

    try {
      if (next) {
        await enable();
      }
      else {
        await disable();
      }
      autostart.value = next;
    }
    catch (err) {
      error.value = String(err);
      console.error('Errore impostazione autostart:', err);
    }
  }

  fetchAutostart();

  return {
    autostart,
    isLoading,
    error,
    fetchAutostart,
    toggle,
  };
});
