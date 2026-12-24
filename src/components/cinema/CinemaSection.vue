<script setup lang="ts">
import { CircleAlert, TriangleAlert, X } from '@lucide/vue';
import { computed, ref } from 'vue';
import ScreenMap from '@/components/cinema/ScreenMap.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Item, ItemActions, ItemContent, ItemGroup, ItemTitle } from '@/components/ui/item';
import { useCinema } from '@/store/cinemaStore';

const cinema = useCinema();
cinema.fetchApps();

const single = computed(() => cinema.screens.length === 1);

const hint = computed(() => {
  if (cinema.on) {
    return single.value
      ? 'Notifiche silenziate, niente blocco né sospensione.'
      : 'Notifiche silenziate, niente blocco né sospensione. Fai clic su uno schermo per cambiarlo.';
  }
  return single.value
    ? 'Silenzia le notifiche e impedisce blocco e sospensione.'
    : 'Accendila e resta illuminato solo lo schermo con il mouse, oppure fai clic sullo schermo da oscurare.';
});

const search = ref('');
const query = computed(() => search.value.trim().toLowerCase());
const allowed = computed(() => cinema.apps.filter(a => a.allowed));
const found = computed(() => query.value ? cinema.apps.filter(a => a.name.toLowerCase().includes(query.value)) : []);
</script>

<template>
  <div class="mt-6 grid gap-1">
    <Alert v-if="cinema.error" variant="destructive">
      <CircleAlert />
      <AlertTitle>Errore</AlertTitle>
      <AlertDescription>{{ cinema.error }}</AlertDescription>
    </Alert>

    <!-- la sala: si fa buia quando cinema mode è accesa -->
    <section
      class="overflow-hidden rounded-lg border transition-colors duration-500 motion-reduce:transition-none"
      :class="cinema.on ? 'bg-[#101010]' : 'bg-card'"
      aria-label="Schermi e accensione"
    >
      <div class="px-6 pt-8 pb-7">
        <ScreenMap :screens="cinema.screens" :on="cinema.on" @darken="cinema.setScreen" />
      </div>
      <div class="flex items-center gap-6 px-6 pb-5">
        <div class="min-w-0 flex-1" aria-live="polite">
          <p class="text-lg font-semibold">
            {{ cinema.on ? 'Accesa' : 'Spenta' }}
          </p>
          <p class="text-muted-foreground">
            {{ hint }}
          </p>
        </div>
        <Button :variant="cinema.on ? 'secondary' : 'default'" @click="cinema.toggle()">
          {{ cinema.on ? 'Spegni' : 'Accendi' }}
        </Button>
      </div>
    </section>

    <Alert v-if="single" variant="warning">
      <TriangleAlert />
      <AlertTitle>Un solo schermo collegato</AlertTitle>
      <AlertDescription>
        Non può essere oscurato: serve almeno un altro schermo.
      </AlertDescription>
    </Alert>
  </div>

  <h2 class="mt-8 text-sm font-semibold">
    App che possono notificare
  </h2>
  <p class="mt-1 mb-3 text-muted-foreground">
    Oltre alle notifiche critiche, che passano se KDE le mostra in «Non disturbare».
  </p>
  <div v-if="allowed.length > 0" class="mb-3 flex flex-wrap gap-1.5">
    <Button
      v-for="app in allowed"
      :key="app.id"
      variant="secondary"
      size="sm"
      :aria-label="`Togli ${app.name}`"
      @click="cinema.setApp(app, false)"
    >
      {{ app.name }}
      <X />
    </Button>
  </div>
  <Input
    v-model="search"
    type="search"
    placeholder="Cerca un'app da aggiungere"
    aria-label="Cerca un'app da aggiungere"
  />
  <p v-if="query && found.length === 0" class="mt-3 text-muted-foreground">
    Nessuna app installata si chiama così.
  </p>
  <ItemGroup v-else-if="query" class="mt-1 max-h-64 overflow-y-auto rounded-md border bg-card">
    <Item
      v-for="app in found"
      :key="app.id"
      size="sm"
      class="py-1.5"
    >
      <ItemContent>
        <ItemTitle>{{ app.name }}</ItemTitle>
      </ItemContent>
      <ItemActions>
        <Button variant="ghost" size="sm" @click="cinema.setApp(app, !app.allowed)">
          {{ app.allowed ? 'Togli' : 'Aggiungi' }}
        </Button>
      </ItemActions>
    </Item>
  </ItemGroup>
</template>
