# 0008. Test end-to-end con tauri-driver e un client WebDriver in TypeScript

- Stato: Accettata
- Data: 2026-12-24 (uso in `e2e/README.md`)

## Contesto

Si vuole provare l'app vera: backend, webview e UI insieme. Su Linux Tauri usa
WebKitGTK. Playwright non riesce a collegarsi a quella webview, che non offre
CDP.

## Decisione

- I test usano [`tauri-driver`](https://v2.tauri.app/develop/tests/webdriver/),
  installato con `cargo install`, insieme a `WebKitWebDriver`, dal pacchetto
  apt `webkitgtk-webdriver`.
- Il client WebDriver è scritto nel progetto (`e2e/webdriver.ts`), con `fetch`.
  Non si usano WebdriverIO o Selenium, quindi niente dipendenze npm nuove.
- I test sono in TypeScript con `node:test`. Node 24 toglie i tipi senza
  compilare; `tsc -p e2e` controlla i tipi prima dell'esecuzione.
- Ogni esecuzione dà all'app `XDG_DATA_HOME` e `XDG_CONFIG_HOME` temporanee:
  si parte da un sistema pulito (ADR 0002) senza toccare i dati dell'utente.
- Gli elementi con `line-clamp` o `overflow: hidden`, come i titoli degli
  avvisi e i badge, si cercano nel DOM: WebKitWebDriver li dà per non visibili
  anche quando si vedono.

## Conseguenze

- Prima dei test serve una build di debug con il frontend incluso
  (`pnpm build:e2e`), con un id di test diverso da quello dell'app.
- Su Wayland i test registrano la versione di test al portale: scrivono il suo
  file `.desktop` nelle cartelle vere dell'utente e la sua scorciatoia in KDE,
  e alla fine li tolgono. Le scorciatoie dell'app normale non si toccano.
