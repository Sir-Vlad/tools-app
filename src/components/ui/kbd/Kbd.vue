<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import type { KbdVariants } from '.';
import { cn } from 'cn';
import { kbdVariants } from '.';

const props = defineProps<{
  class?: HTMLAttributes['class'];
  variant?: KbdVariants['variant'];
  size?: KbdVariants['size'];
}>();
</script>

<template>
  <kbd :class="cn(kbdVariants({ variant, size }), props.class)">
    <slot />
  </kbd>
</template>
