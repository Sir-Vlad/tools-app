# 0007. Solo componenti shadcn-vue; quelli modificati non si sovrascrivono

- Stato: Accettata
- Data: 2026-12-24

## Contesto

La UI è in stile PowerToys, solo con tema scuro, e usa solo componenti
shadcn-vue dove esistono. I componenti stanno nel repository come codice
sorgente (`src/components/ui/`), e alcuni sono stati adattati con varianti e
classi base. Il CLI `shadcn-vue add` può sovrascriverli: quando un componente
che si aggiunge dipende da uno già presente, il CLI chiede se rimpiazzarlo.
Inoltre a ogni `add` aggiunge un secondo blocco `@layer base` a
`src/style.css`.

## Decisione

**I componenti modificati non si sovrascrivono mai** con un'altra
installazione: niente `--overwrite`, e si risponde "no" quando il CLI chiede
di rimpiazzarli. Per aggiornarli si guarda prima `shadcn-vue diff` e poi si
portano le modifiche a mano.

I componenti modificati sono questi:

| Componente | Modifica |
|---|---|
| `alert/index.ts` | variante `warning` |
| `dialog/DialogContent.vue` | `bg-popover`, `border-popover-border` |
| `item/index.ts` | variante `card`, `aria-disabled:opacity-60`, svg di `ItemMedia` a `size-5` |
| `item/ItemTitle.vue` | `font-normal` |
| `item/ItemDescription.vue` | `text-xs` |
| `kbd/Kbd.vue`, `kbd/index.ts` | varianti (`accent`) e dimensioni (`md`, `lg`) |
| `sidebar/index.ts` | varianti di `SidebarMenuButton` (`pill`, `nav`) |
| `progress/Progress.vue` | `transition-transform duration-100 ease-linear` (ADR 0006) |
| `src/style.css` | token `--content`, `--content-border`, `--popover-border`, `--warning-muted` |

Come si aggiunge un componente:

1. `pnpm dlx shadcn-vue@latest add <nome>`, rispondendo "no" a ogni richiesta
   di sovrascrivere un file esistente (per esempio `yes n | pnpm dlx ...`).
2. `git checkout src/style.css` per togliere il blocco `@layer base`
   duplicato.
3. `pnpm exec eslint --fix src/components/ui/<nome>` per lo stile del
   progetto. L'import `import { cn } from 'cn'` è giusto: `cn` è un pacchetto
   del progetto.
4. Se il nuovo componente va adattato, aggiungi una riga alla tabella qui sopra.

## Conseguenze

- I componenti adattati vanno tenuti allineati a mano con le versioni nuove di
  shadcn-vue.
- Per un adattamento si aggiunge una variante al componente invece di
  sovrascrivere le classi dall'esterno (`class` serve per il layout).
