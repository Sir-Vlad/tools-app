<script setup lang="ts">
import type { CustomizationInfo } from '@/store/customizationStore';
import { CircleAlert, TriangleAlert } from '@lucide/vue';
import { computed } from 'vue';
import CinemaSection from '@/components/cinema/CinemaSection.vue';
import CustomizationItem from '@/components/customization/CustomizationItem.vue';
import ShortcutSection from '@/components/shortcut/ShortcutSection.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { ItemGroup } from '@/components/ui/item';
import { useCustomizations } from '@/store/customizationStore';

const props = defineProps<{
  customization: CustomizationInfo;
}>();

const customizations = useCustomizations();
const busy = computed(() => customizations.busy === props.customization.id);
const conflicts = computed(() => props.customization.conflicts);

const emptyText = computed(() => {
  const c = props.customization;
  if (c.unavailable) return 'Questa personalizzazione non è adatta al sistema.';
  if (c.install && !c.install.installed) return 'Le scorciatoie compariranno dopo l\'installazione.';
  if (!c.active) return 'Le scorciatoie compariranno quando la personalizzazione sarà attiva.';
  return 'Questa personalizzazione non ha scorciatoie.';
});
</script>

<template>
  <CinemaSection v-if="customization.id === 'cinema-mode' && customization.active" />
  <h2 v-else class="mt-6 mb-2 text-sm font-semibold">
    Stato
  </h2>
  <ItemGroup class="gap-1">
    <Alert v-if="customizations.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Errore</AlertTitle>
      <AlertDescription>{{ customizations.error }}</AlertDescription>
    </Alert>
    <Alert v-if="customization.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Non attiva</AlertTitle>
      <AlertDescription>{{ customization.error }}</AlertDescription>
    </Alert>
    <Alert v-if="conflicts.length > 0" variant="warning">
      <TriangleAlert />
      <AlertTitle>Possibili conflitti</AlertTitle>
      <AlertDescription>
        <p v-for="conflict in conflicts" :key="conflict">
          {{ conflict }}
        </p>
      </AlertDescription>
    </Alert>
    <CustomizationItem
      v-if="customization.id !== 'cinema-mode' || !customization.active"
      :customization="customization"
      :busy="busy"
      :progress="busy ? customizations.progress : null"
      @run="step => customizations.runStep(step, customization.id)"
    />
  </ItemGroup>

  <h2 class="mt-6 mb-2 text-sm font-semibold">
    Scorciatoie
  </h2>
  <ShortcutSection :customization="customization.id" :empty-text="emptyText" />
</template>
