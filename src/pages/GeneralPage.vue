<script setup lang="ts">
import { CircleAlert, Monitor, Power, Puzzle } from '@lucide/vue';
import { computed } from 'vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Switch } from '@/components/ui/switch';
import { useAutostart } from '@/store/autostartStore';
import { useCustomizations } from '@/store/customizationStore';

const autostart = useAutostart();
const customizations = useCustomizations();

const systemLabel = computed(() => {
  const s = customizations.system;
  return s ? [s.distro, s.desktop, s.session].filter(Boolean).join(' · ') : '';
});
</script>

<template>
  <h2 class="mt-6 mb-2 text-sm font-semibold">
    Avvio
  </h2>
  <ItemGroup class="gap-1">
    <Item variant="card">
      <ItemMedia>
        <Power />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>
          Avvia all'accesso
        </ItemTitle>
        <ItemDescription>
          Avvia Tools quando entri nella sessione
        </ItemDescription>
      </ItemContent>
      <ItemActions>
        <span class="text-muted-foreground">{{ autostart.autostart ? 'Attivato' : 'Disattivato' }}</span>
        <Switch
          :model-value="autostart.autostart"
          :disabled="autostart.isLoading"
          aria-label="Avvia all'accesso"
          @update:model-value="autostart.toggle()"
        />
      </ItemActions>
    </Item>
    <Alert v-if="autostart.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Errore</AlertTitle>
      <AlertDescription>{{ autostart.error }}</AlertDescription>
    </Alert>
  </ItemGroup>

  <h2 class="mt-6 mb-2 text-sm font-semibold">
    Sistema
  </h2>
  <ItemGroup class="gap-1">
    <Item v-if="systemLabel" variant="card">
      <ItemMedia>
        <Monitor />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>{{ systemLabel }}</ItemTitle>
        <ItemDescription>
          Ogni personalizzazione ha la sua pagina; quelle non adatte a questo sistema restano disattivate
        </ItemDescription>
      </ItemContent>
    </Item>
    <Empty
      v-if="!customizations.isLoading && customizations.customizations.length === 0"
      class="border"
    >
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Puzzle />
        </EmptyMedia>
        <EmptyTitle>Nessuna personalizzazione</EmptyTitle>
        <EmptyDescription>
          Questa build non ne include: si scelgono con le feature di Cargo.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>
  </ItemGroup>
</template>
