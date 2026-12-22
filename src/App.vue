<script setup lang="ts">
import type { Component } from 'vue';
import { Settings, Wrench } from '@lucide/vue';
import { computed, ref } from 'vue';
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from '@/components/ui/sidebar';
import GeneralPage from '@/pages/GeneralPage.vue';

interface Page {
  id: string;
  label: string;
  icon: Component;
  component: Component;
}

// Le pagine delle personalizzazioni si aggiungeranno qui
const pages: Page[] = [
  { id: 'general', label: 'Generale', icon: Settings, component: GeneralPage },
];

const currentId = ref(pages[0].id);
const current = computed(() => pages.find(p => p.id === currentId.value) ?? pages[0]);
</script>

<template>
  <SidebarProvider class="h-full min-h-0" :style="{ '--sidebar-width': '14rem' }">
    <!-- Riquadro di navigazione come in PowerToys: chiuso resta la colonna delle icone -->
    <Sidebar collapsible="icon">
      <SidebarHeader class="flex-row items-center gap-3 px-2 py-3">
        <SidebarTrigger class="size-8" />
        <Wrench class="size-4 text-primary group-data-[collapsible=icon]:hidden" />
        <span class="text-xs group-data-[collapsible=icon]:hidden">Tools</span>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              <SidebarMenuItem v-for="page in pages" :key="page.id">
                <SidebarMenuButton
                  variant="pill"
                  size="nav"
                  :is-active="page.id === currentId"
                  :tooltip="page.label"
                  @click="currentId = page.id"
                >
                  <component :is="page.icon" />
                  <span>{{ page.label }}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
    </Sidebar>

    <SidebarInset class="min-h-0 overflow-hidden rounded-tl-lg border-t border-l border-content-border bg-content">
      <div class="overflow-y-auto px-10 pt-8 pb-10">
        <div class="mx-auto max-w-[1000px]">
          <h1 class="text-[28px] font-semibold">
            {{ current.label }}
          </h1>
          <component :is="current.component" />
        </div>
      </div>
    </SidebarInset>
  </SidebarProvider>
</template>
