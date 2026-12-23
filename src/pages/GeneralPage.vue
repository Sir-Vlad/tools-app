<script setup lang="ts">
import type { ShortcutInfo } from '@/store/shortcutStore';
import { CircleAlert, Keyboard, Pencil, Power, Puzzle, TriangleAlert } from '@lucide/vue';
import { computed, ref } from 'vue';
import ShortcutDialog from '@/components/shortcut/ShortcutDialog.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { Switch } from '@/components/ui/switch';
import { shortcutLabels } from '@/lib/shortcut';
import { useAutostart } from '@/store/autostartStore';
import { useCustomizations } from '@/store/customizationStore';
import { useShortcuts } from '@/store/shortcutStore';

const autostart = useAutostart();
const shortcuts = useShortcuts();
const customizations = useCustomizations();

const systemLabel = computed(() => {
  const s = customizations.system;
  return s ? [s.distro, s.desktop, s.session].filter(Boolean).join(' · ') : '';
});

const editing = ref<ShortcutInfo | null>(null);
const dialogOpen = ref(false);

function edit(action: ShortcutInfo) {
  editing.value = action;
  dialogOpen.value = true;
}

async function save(keys: string) {
  const action = editing.value;
  if (!action) throw new Error('Nessuna scorciatoia in modifica');
  await shortcuts.setShortcut(action.name, keys);
}

/** x11: formato del plugin; portal: descrizione del desktop, per esempio "Meta+Shift+C" */
const labels = computed(() => {
  const toLabels = (trigger: string) => {
    if (!trigger) return ['Non assegnata'];
    return shortcuts.backend === 'x11' ? shortcutLabels(trigger) : trigger.split('+');
  };
  return new Map(shortcuts.actions.map(a => [a.name, toLabels(a.trigger)]));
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
    Personalizzazioni
  </h2>
  <p v-if="systemLabel" class="mb-2 text-xs text-muted-foreground">
    Sistema: {{ systemLabel }}
  </p>
  <ItemGroup class="gap-1">
    <Alert v-if="customizations.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Errore</AlertTitle>
      <AlertDescription>{{ customizations.error }}</AlertDescription>
    </Alert>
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
    <!-- quelle non adatte al sistema restano visibili, disattivate, con il motivo -->
    <Item
      v-for="c in customizations.customizations"
      :key="c.id"
      variant="card"
      :aria-disabled="c.unavailable ? true : undefined"
    >
      <ItemMedia>
        <Puzzle />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>{{ c.name }}</ItemTitle>
        <ItemDescription>{{ c.description }}</ItemDescription>
      </ItemContent>
      <ItemActions v-if="c.unavailable">
        <Badge variant="outline">
          {{ c.unavailable }}
        </Badge>
      </ItemActions>
    </Item>
  </ItemGroup>

  <h2 class="mt-6 mb-2 text-sm font-semibold">
    Scorciatoie
  </h2>
  <ItemGroup class="gap-1">
    <Alert v-if="!shortcuts.isLoading && shortcuts.backend === 'none'" variant="warning">
      <TriangleAlert />
      <AlertTitle>Scorciatoie non disponibili</AlertTitle>
      <AlertDescription>
        Le scorciatoie globali funzionano su X11 e su Wayland; questa sessione non è nessuna delle due.
      </AlertDescription>
    </Alert>
    <Alert v-if="shortcuts.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Errore</AlertTitle>
      <AlertDescription>{{ shortcuts.error }}</AlertDescription>
    </Alert>

    <Empty v-if="!shortcuts.isLoading && shortcuts.actions.length === 0" class="border">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Keyboard />
        </EmptyMedia>
        <EmptyTitle>Nessuna scorciatoia</EmptyTitle>
        <EmptyDescription>
          Le scorciatoie compariranno qui quando saranno aggiunte le personalizzazioni.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <Item
      v-for="action in shortcuts.actions"
      :key="action.name"
      variant="card"
    >
      <ItemMedia>
        <Keyboard />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>
          {{ action.label }}
        </ItemTitle>
      </ItemContent>
      <ItemActions>
        <KbdGroup>
          <Kbd
            v-for="label in labels.get(action.name)"
            :key="label"
            variant="accent"
            size="md"
          >
            {{ label }}
          </Kbd>
        </KbdGroup>
        <Button
          variant="ghost"
          size="icon-sm"
          :disabled="shortcuts.backend === 'none'"
          :aria-label="`Modifica scorciatoia ${action.label}`"
          @click="edit(action)"
        >
          <Pencil />
        </Button>
      </ItemActions>
    </Item>
  </ItemGroup>

  <ShortcutDialog
    v-if="editing"
    v-model:open="dialogOpen"
    :name="editing.label"
    :current="labels.get(editing.name) ?? []"
    :needs-confirmation="shortcuts.backend === 'portal'"
    :save="save"
  />
</template>
