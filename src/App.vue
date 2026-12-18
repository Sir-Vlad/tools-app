<script setup lang="ts">
import Button from '@/components/ui/button/Button.vue';
import Toggle from '@/components/ui/toggle/Toggle.vue';
import { useAutostart } from '@/store/autostartStore';

const autostart = useAutostart();
</script>

<template>
  <main class="container">
    <h1>Welcome to Tauri!</h1>
    <Toggle v-model="autostart.autostart" @click="autostart.toggle()">
      Startup
    </Toggle>
    <Button>Button shadcn</Button>
  </main>
</template>
