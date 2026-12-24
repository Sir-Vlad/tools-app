import type { Component } from 'vue';
import { Puzzle, Search } from '@lucide/vue';

/** Icona di ogni personalizzazione nella barra laterale, per id */
const icons: Record<string, Component> = {
  'vicinae-launcher': Search,
};

export function customizationIcon(id: string): Component {
  return icons[id] ?? Puzzle;
}
