import type { Component } from 'vue';
import { Clapperboard, Puzzle, Search } from '@lucide/vue';

/** Icona di ogni personalizzazione nella barra laterale, per id */
const icons: Record<string, Component> = {
  'cinema-mode': Clapperboard,
  'vicinae-launcher': Search,
};

export function customizationIcon(id: string): Component {
  return icons[id] ?? Puzzle;
}
