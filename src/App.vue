<script setup lang="ts">
import type { Component } from 'vue';
import { Settings, Wrench } from '@lucide/vue';
import { computed, ref } from 'vue';
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from '@/components/ui/sidebar';
import { customizationIcon } from '@/lib/customizationIcons';
import CustomizationPage from '@/pages/CustomizationPage.vue';
import GeneralPage from '@/pages/GeneralPage.vue';
import { useCustomizations } from '@/store/customizationStore';

interface Page {
  id: string;
  label: string;
  /** sotto il titolo */
  description?: string;
  icon: Component;
  component: Component;
  props?: Record<string, unknown>;
}

const general: Page = { id: 'general', label: 'Generale', icon: Settings, component: GeneralPage };

const customizations = useCustomizations();

/** una pagina per ogni personalizzazione compilata */
const customizationPages = computed<Page[]>(() => customizations.customizations.map(c => ({
  id: c.id,
  label: c.name,
  description: c.description,
  icon: customizationIcon(c.id),
  component: CustomizationPage,
  props: { customization: c },
})));

const currentId = ref(general.id);
const current = computed(() => customizationPages.value.find(p => p.id === currentId.value) ?? general);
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
              <SidebarMenuItem>
                <SidebarMenuButton
                  variant="pill"
                  size="nav"
                  :is-active="currentId === general.id"
                  :tooltip="general.label"
                  @click="currentId = general.id"
                >
                  <component :is="general.icon" />
                  <span>{{ general.label }}</span>
                </SidebarMenuButton>
              </SidebarMenuItem>
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
        <SidebarGroup v-if="customizationPages.length > 0">
          <SidebarGroupLabel>Personalizzazioni</SidebarGroupLabel>
          <SidebarGroupContent>
            <SidebarMenu>
              <SidebarMenuItem v-for="page in customizationPages" :key="page.id">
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
        <div class="mx-auto max-w-250">
          <h1 class="text-[28px] font-semibold">
            {{ current.label }}
          </h1>
          <p v-if="current.description" class="mt-1 text-sm text-muted-foreground">
            {{ current.description }}
          </p>
          <component :is="current.component" :key="current.id" v-bind="current.props" />
        </div>
      </div>
    </SidebarInset>
  </SidebarProvider>
</template>
