<script setup lang="ts">
import type { CapturedShortcut } from '@/lib/shortcut';
import { CircleAlert } from '@lucide/vue';
import { useEventListener } from '@vueuse/core';
import { computed, ref, watch } from 'vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { Spinner } from '@/components/ui/spinner';
import { captureShortcut } from '@/lib/shortcut';

const props = defineProps<{
  name: string;
  /** combinazione attuale, già pronta da mostrare */
  current: string[];
  /** il desktop chiederà conferma dopo il salvataggio (portale) */
  needsConfirmation?: boolean;
  save: (keys: string) => Promise<void>;
}>();

const open = defineModel<boolean>('open', { required: true });

const captured = ref<CapturedShortcut | null>(null);
const error = ref<string | null>(null);
const saving = ref(false);

const labels = computed(() => captured.value?.labels ?? props.current);
const canSave = computed(() => !!captured.value?.keys && !saving.value);

watch(open, (value) => {
  if (value) {
    captured.value = null;
    error.value = null;
  }
});

// Esc, Invio e Tab da soli restano al dialogo (chiudi, salva, focus)
const RESERVED = ['Escape', 'Enter', 'Tab'];

useEventListener(window, 'keydown', (e: KeyboardEvent) => {
  if (!open.value) return;
  const plain = !e.shiftKey && !e.ctrlKey && !e.altKey && !e.metaKey;
  if (plain && RESERVED.includes(e.code)) {
    if (e.code === 'Enter' && canSave.value) {
      e.preventDefault();
      submit();
    }
    return;
  }
  e.preventDefault();
  e.stopPropagation();
  captured.value = captureShortcut(e);
  error.value = null;
}, { capture: true });

async function submit() {
  const keys = captured.value?.keys;
  if (!keys) return;
  saving.value = true;
  error.value = null;
  try {
    await props.save(keys);
    open.value = false;
  }
  catch (err) {
    error.value = String(err);
  }
  finally {
    saving.value = false;
  }
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent :show-close-button="false">
      <DialogHeader>
        <DialogTitle class="text-xl">
          Attiva scorciatoia
        </DialogTitle>
        <DialogDescription>
          {{ name }}: premi una combinazione di tasti per cambiarla.
        </DialogDescription>
      </DialogHeader>

      <div class="flex min-h-28 items-center justify-center rounded-md border bg-card">
        <KbdGroup>
          <Kbd
            v-for="label in labels"
            :key="label"
            variant="accent"
            size="lg"
          >
            {{ label }}
          </Kbd>
        </KbdGroup>
      </div>

      <p class="text-xs text-muted-foreground">
        Serve almeno un modificatore (Meta, Ctrl, Alt o Shift) e un tasto.
        <template v-if="needsConfirmation">
          Dopo il salvataggio il sistema ti chiederà di confermarla.
        </template>
      </p>
      <Alert v-if="error" variant="destructive">
        <CircleAlert />
        <AlertTitle>Errore</AlertTitle>
        <AlertDescription>{{ error }}</AlertDescription>
      </Alert>

      <DialogFooter>
        <Button class="min-w-28" :disabled="!canSave" @click="submit">
          <Spinner v-if="saving" aria-label="Salvataggio in corso" />
          {{ saving && needsConfirmation ? 'In attesa di conferma…' : 'Salva' }}
        </Button>
        <Button variant="secondary" class="min-w-28" @click="open = false">
          Annulla
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
