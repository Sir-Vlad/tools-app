<script setup lang="ts">
import type { ShortcutInfo } from '@/store/shortcutStore';
import { CircleAlert, Keyboard, Pencil, Power, TriangleAlert } from '@lucide/vue';
import { ref } from 'vue';
import ShortcutDialog from '@/components/shortcut/ShortcutDialog.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { Switch } from '@/components/ui/switch';
import { shortcutLabels } from '@/lib/shortcut';
import { useAutostart } from '@/store/autostartStore';
import { useShortcuts } from '@/store/shortcutStore';

const autostart = useAutostart();
const shortcuts = useShortcuts();

const editing = ref<ShortcutInfo | null>(null);
const dialogOpen = ref(false);

function edit(action: ShortcutInfo) {
  editing.value = action;
  dialogOpen.value = true;
}

// Aspetto delle card di PowerToys, applicato agli Item di shadcn
const card = 'min-h-[68px] bg-card hover:bg-card-hover';
</script>

<template>
  <h2 class="mt-6 mb-2 text-sm font-semibold">
    Avvio
  </h2>
  <ItemGroup class="gap-1">
    <Item variant="outline" :class="card">
      <ItemMedia>
        <Power class="size-5" />
      </ItemMedia>
      <ItemContent>
        <ItemTitle class="font-normal">
          Avvia all'accesso
        </ItemTitle>
        <ItemDescription class="text-xs">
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
    Scorciatoie
  </h2>
  <ItemGroup class="gap-1">
    <Alert v-if="!shortcuts.available" class="bg-[#433519]">
      <TriangleAlert class="text-warning" />
      <AlertTitle>Scorciatoie non disponibili</AlertTitle>
      <AlertDescription>
        In questa sessione le scorciatoie globali non funzionano: oggi sono supportate solo su X11.
      </AlertDescription>
    </Alert>
    <Alert v-if="shortcuts.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Errore</AlertTitle>
      <AlertDescription>{{ shortcuts.error }}</AlertDescription>
    </Alert>

    <Item
      v-if="!shortcuts.isLoading && shortcuts.actions.length === 0"
      variant="outline"
      :class="card"
    >
      <ItemMedia>
        <Keyboard class="size-5" />
      </ItemMedia>
      <ItemContent>
        <ItemTitle class="font-normal">
          Nessuna scorciatoia
        </ItemTitle>
        <ItemDescription class="text-xs">
          Le scorciatoie compariranno qui quando saranno aggiunte le personalizzazioni.
        </ItemDescription>
      </ItemContent>
    </Item>

    <Item
      v-for="action in shortcuts.actions"
      :key="action.name"
      variant="outline"
      :class="card"
    >
      <ItemMedia>
        <Keyboard class="size-5" />
      </ItemMedia>
      <ItemContent>
        <ItemTitle class="font-normal">
          {{ action.name }}
        </ItemTitle>
      </ItemContent>
      <ItemActions>
        <KbdGroup>
          <Kbd
            v-for="label in shortcutLabels(action.keys)"
            :key="label"
            class="h-6 min-w-8 rounded-md bg-primary px-2 font-semibold text-primary-foreground"
          >
            {{ label }}
          </Kbd>
        </KbdGroup>
        <Button
          variant="ghost"
          size="icon-sm"
          :disabled="!shortcuts.available"
          :aria-label="`Modifica scorciatoia ${action.name}`"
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
    :name="editing.name"
    :keys="editing.keys"
    :save="keys => shortcuts.setShortcut(editing!.name, keys)"
  />
</template>
