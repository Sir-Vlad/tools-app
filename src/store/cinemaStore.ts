import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface CinemaScreen {
  /** nome del connettore, per esempio `HDMI-A-1` */
  id: string;
  label: string;
  dark: boolean;
  /** angolo in alto a sinistra, nello spazio di tutti gli schermi */
  position: [number, number];
  size: [number, number];
}

export interface CinemaApp {
  id: string;
  name: string;
  /** può notificare durante cinema mode */
  allowed: boolean;
}

export const useCinema = defineStore('cinema', () => {
  const on = ref<boolean>(false);
  const screens = ref<CinemaScreen[]>([]);
  const apps = ref<CinemaApp[]>([]);
  const error = ref<string | null>(null);

  async function fetchState() {
    const state = await invoke<{ on: boolean; screens: CinemaScreen[] }>('cinema_state');
    on.value = state.on;
    screens.value = state.screens;
  }

  /** Esegue un comando; l'errore resta in `error` */
  async function run(action: () => Promise<unknown>) {
    error.value = null;
    try {
      await action();
    }
    catch (err) {
      error.value = String(err);
      console.error('Errore cinema mode:', err);
    }
  }

  const toggle = () => run(() => invoke('cinema_toggle'));
  const setScreen = (id: string, dark: boolean) => run(() => invoke('cinema_set_screen', { id, dark }));
  const fetchApps = () => run(async () => {
    apps.value = await invoke<CinemaApp[]>('cinema_apps');
  });
  const setApp = (app: CinemaApp, allowed: boolean) => run(async () => {
    await invoke('cinema_set_app', { id: app.id, allowed });
    app.allowed = allowed;
  });

  // anche con la scorciatoia, o quando si collega uno schermo
  listen('cinema-changed', () => run(fetchState));
  run(fetchState);

  return {
    on,
    screens,
    apps,
    error,
    toggle,
    setScreen,
    fetchApps,
    setApp,
  };
});
