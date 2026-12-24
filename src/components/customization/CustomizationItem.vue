<script setup lang="ts">
import type { CustomizationInfo, InstallStep } from '@/store/customizationStore';
import { Download, Puzzle, Trash2 } from '@lucide/vue';
import { computed, ref } from 'vue';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Progress } from '@/components/ui/progress';
import { Spinner } from '@/components/ui/spinner';

const props = defineProps<{
  customization: CustomizationInfo;
  /** un'operazione è in corso su questa personalizzazione */
  busy: boolean;
  /** percentuale del download; null se non c'è o non si conosce */
  progress: number | null;
}>();

const emit = defineEmits<{
  run: [step: InstallStep];
}>();

const install = computed(() => props.customization.unavailable ? null : props.customization.install);

/** Cosa chiede ogni conferma */
const confirmations: Record<InstallStep, { title: string; description: string; action: string }> = {
  install: {
    title: 'Installare il programma?',
    description: 'Viene scaricato da GitHub nella cartella dei dati di Tools e verificato. '
      + 'Nel sistema non si installa niente: si toglie con «Rimuovi».',
    action: 'Installa',
  },
  uninstall: {
    title: 'Rimuovere il programma?',
    description: 'Viene cancellato dalla cartella dei dati di Tools e la personalizzazione si disattiva. '
      + 'Le sue impostazioni restano.',
    action: 'Rimuovi',
  },
};

const pending = ref<InstallStep | null>(null);
const confirmOpen = ref(false);
const confirmation = computed(() => pending.value ? confirmations[pending.value] : null);

function ask(step: InstallStep) {
  pending.value = step;
  confirmOpen.value = true;
}

function confirm() {
  if (pending.value) emit('run', pending.value);
}
</script>

<template>
  <!-- quelle non adatte al sistema restano visibili, disattivate, con il motivo -->
  <Item variant="card" :aria-disabled="customization.unavailable ? true : undefined">
    <ItemMedia>
      <Puzzle />
    </ItemMedia>
    <ItemContent>
      <ItemTitle>{{ customization.name }}</ItemTitle>
      <ItemDescription>{{ customization.description }}</ItemDescription>
    </ItemContent>
    <ItemActions>
      <Badge v-if="customization.unavailable" variant="outline">
        {{ customization.unavailable }}
      </Badge>
      <template v-else-if="busy">
        <Progress v-if="progress !== null" :model-value="progress" class="w-32" />
        <Spinner v-else />
      </template>
      <template v-else>
        <Badge v-if="customization.active" variant="secondary">
          Attiva
        </Badge>
        <Button v-if="install && !install.installed" size="sm" @click="ask('install')">
          <Download />
          Installa
        </Button>
        <Button
          v-if="install?.installed"
          variant="outline"
          size="sm"
          @click="ask('uninstall')"
        >
          <Trash2 />
          Rimuovi
        </Button>
      </template>
    </ItemActions>
  </Item>

  <AlertDialog v-model:open="confirmOpen">
    <AlertDialogContent v-if="confirmation">
      <AlertDialogHeader>
        <AlertDialogTitle>{{ confirmation.title }}</AlertDialogTitle>
        <AlertDialogDescription>{{ confirmation.description }}</AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Annulla</AlertDialogCancel>
        <AlertDialogAction @click="confirm">
          {{ confirmation.action }}
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
