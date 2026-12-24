# Architecture Decision Records

Una decisione per file: il contesto, la scelta e le sue conseguenze. Una
decisione superata non si cancella: si scrive un nuovo ADR e in quello vecchio
si mette lo stato "Sostituita da NNNN".

| # | Decisione | Stato |
|---|---|---|
| [0001](0001-solo-linux.md) | Solo Linux | Accettata |
| [0002](0002-modifiche-temporanee-e-sistema-pulito.md) | Modifiche temporanee, sistema pulito, conflitti solo segnalati | Accettata |
| [0003](0003-workspace-cargo-e-feature.md) | Workspace Cargo, un crate per personalizzazione, scelta con le feature | Accettata |
| [0004](0004-scorciatoie-x11-e-portale.md) | Scorciatoie: plugin su X11, portale su Wayland, impostate nell'app | Accettata |
| [0005](0005-registro-come-stato-dell-app.md) | Registro e ciclo di vita come stato dell'app, senza globali | Accettata |
| [0006](0006-vicinae-nella-cartella-dei-dati.md) | Vicinae: AppImage nella cartella dei dati, server solo con l'app | Accettata |
| [0007](0007-componenti-shadcn-modificati.md) | Solo componenti shadcn-vue; quelli modificati non si sovrascrivono | Accettata |
| [0008](0008-test-e2e-con-tauri-driver.md) | Test end-to-end con tauri-driver e un client WebDriver in TypeScript | Accettata |
| [0009](0009-branch-release-e-nuove-versioni.md) | Branch, release con tag e avviso di nuove versioni | Accettata |
| [0010](0010-cinema-mode.md) | Cinema mode con layer-shell e inibizioni D-Bus | Accettata |

## Modello

```markdown
# NNNN. Titolo

- Stato: Proposta | Accettata | Sostituita da NNNN
- Data: AAAA-MM-GG

## Contesto
Il problema e i vincoli.

## Decisione
Cosa si fa.

## Conseguenze
Cosa diventa più facile, cosa più difficile, cosa resta aperto.
```
