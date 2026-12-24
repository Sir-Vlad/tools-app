<script setup lang="ts">
import type { ShortcutInfo } from '@/store/shortcutStore';
import { CircleAlert, Keyboard, Pencil, TriangleAlert } from '@lucide/vue';
import { computed, ref } from 'vue';
import ShortcutDialog from '@/components/shortcut/ShortcutDialog.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Item, ItemActions, ItemContent, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { shortcutLabels } from '@/lib/shortcut';
import { useShortcuts } from '@/store/shortcutStore';

const props = defineProps<{
  /** id della personalizzazione di cui mostrare le scorciatoie */
  customization: string;
  /** testo quando non ce ne sono (per esempio perché non è attiva) */
  emptyText: string;
}>();

const shortcuts = useShortcuts();
const actions = computed(() => shortcuts.actions.filter(a => a.customization === props.customization));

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
    // l'ultimo "+" può essere il tasto stesso: "Ctrl++"
    return shortcuts.backend === 'x11' ? shortcutLabels(trigger) : trigger.split(/\+(?=.)/);
  };
  return new Map(actions.value.map(a => [a.name, toLabels(a.trigger)]));
});
</script>

<template>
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

    <Empty v-if="!shortcuts.isLoading && actions.length === 0" class="border">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Keyboard />
        </EmptyMedia>
        <EmptyTitle>Nessuna scorciatoia</EmptyTitle>
        <EmptyDescription>{{ emptyText }}</EmptyDescription>
      </EmptyHeader>
    </Empty>

    <Item v-for="action in actions" :key="action.name" variant="card">
      <ItemMedia>
        <Keyboard />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>{{ action.label }}</ItemTitle>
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
