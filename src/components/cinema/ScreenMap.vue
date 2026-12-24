<script setup lang="ts">
import type { CinemaScreen } from '@/store/cinemaStore';
import { computed } from 'vue';
import { Toggle } from '@/components/ui/toggle';

const props = defineProps<{
  screens: CinemaScreen[];
  /** cinema mode è accesa: gli schermi illuminati risaltano */
  on: boolean;
}>();

const emit = defineEmits<{
  darken: [id: string, dark: boolean];
}>();

/** Altezza massima della mappa, in rem */
const MAX_HEIGHT = 11;

/** Il rettangolo che contiene tutti gli schermi */
const bounds = computed(() => {
  const left = Math.min(...props.screens.map(s => s.position[0]));
  const top = Math.min(...props.screens.map(s => s.position[1]));
  const right = Math.max(...props.screens.map(s => s.position[0] + s.size[0]));
  const bottom = Math.max(...props.screens.map(s => s.position[1] + s.size[1]));
  return { left, top, width: right - left, height: bottom - top };
});

const litCount = computed(() => props.screens.filter(s => !s.dark).length);

const mapStyle = computed(() => {
  const ratio = bounds.value.width / bounds.value.height;
  return { aspectRatio: ratio, width: `min(100%, ${MAX_HEIGHT * ratio}rem)` };
});

function place(screen: CinemaScreen) {
  const { left, top, width, height } = bounds.value;
  return {
    left: `${(screen.position[0] - left) * 100 / width}%`,
    top: `${(screen.position[1] - top) * 100 / height}%`,
    width: `${screen.size[0] * 100 / width}%`,
    height: `${screen.size[1] * 100 / height}%`,
  };
}

/** i connettori eDP e LVDS sono sempre quelli dello schermo integrato */
const label = (screen: CinemaScreen) => /^(?:eDP|LVDS)/.test(screen.id) ? 'Portatile' : screen.label;

function look(screen: CinemaScreen): string {
  if (screen.dark) return 'border-white/25 hover:bg-black hover:text-white data-[state=on]:bg-black data-[state=on]:text-white/80';
  if (props.on) {
    return 'border-transparent bg-linear-to-b from-white to-[#c4ebff] text-black shadow-[0_0_3.5rem_-0.25rem_#60cdff80] hover:text-black';
  }
  return 'border-white/15 bg-[#33505e] text-white hover:bg-[#3c5d6d] hover:text-white';
}
</script>

<template>
  <div v-if="screens.length > 0" class="relative mx-auto" :style="mapStyle">
    <!-- il margine separa gli schermi vicini, che nella realtà si toccano -->
    <div
      v-for="screen in screens"
      :key="screen.id"
      class="absolute p-1"
      :style="place(screen)"
    >
      <Toggle
        class="size-full min-w-0 flex-col gap-0.5 overflow-hidden rounded-sm border px-2 whitespace-normal transition-all duration-500 disabled:opacity-100 motion-reduce:transition-none"
        :class="look(screen)"
        :model-value="screen.dark"
        :disabled="!screen.dark && litCount === 1"
        :aria-label="`Oscura ${label(screen)}`"
        @update:model-value="dark => emit('darken', screen.id, dark)"
      >
        <span class="max-w-full truncate font-semibold">{{ label(screen) }}</span>
        <span class="text-xs font-normal">{{ screen.dark ? 'Nero' : 'Illuminato' }}</span>
      </Toggle>
    </div>
  </div>
</template>
