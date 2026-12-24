# Test end-to-end

Test dell'app vera: il backend Rust, la webview e la UI insieme. Il test apre
tools-app con [`tauri-driver`](https://v2.tauri.app/develop/tests/webdriver/)
e la comanda come farebbe un utente: clic, testi, attese.

```
test (node --test) ──HTTP 4444──▶ tauri-driver ──4445──▶ WebKitWebDriver ──▶ tools-app
```

Su Linux Tauri usa la webview di sistema, WebKitGTK. Per questo si usa
WebDriver e non Playwright: Playwright non riesce a collegarsi a quella webview.

## Cosa serve

| Cosa | Come si installa | Dove finisce |
|---|---|---|
| `WebKitWebDriver` | `sudo apt install webkitgtk-webdriver` | `/usr/bin/WebKitWebDriver` |
| `tauri-driver` | `cargo install tauri-driver --locked` | `~/.cargo/bin/tauri-driver` (serve `~/.cargo/bin` nel `PATH`) |
| Node 24 o più recente | già presente per il frontend | esegue i `.ts` togliendo i tipi |

Il client WebDriver (`webdriver.ts`) è scritto qui. Non usa né WebdriverIO né
Selenium, quindi non aggiunge dipendenze npm.

## Come si lanciano

```sh
pnpm build:e2e   # l'app di debug con il frontend incluso e l'id di test
pnpm test:e2e    # tsc -p e2e, poi node --test
```

- **Build di test**: `build:e2e` crea `target/debug/tools-app` con
  il frontend dentro. Un `cargo build` semplice non basta, perché quella build
  cerca il server di Vite su `localhost:1420`.
- **Id di test**: la build usa `io.github.sirvlad.tools-app-test`. È un'app
  diversa da quella normale, che può restare aperta. Per la build normale
  rilancia poi `pnpm tauri build`.
- **Nessuna scorciatoia di troppo**: i test registrano le scorciatoie come
  l'app normale, ma solo per la loro durata.

## Sistema pulito

Ogni esecuzione dà all'app cartelle temporanee nuove per i dati e la
configurazione (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`), che poi cancella. In
questo modo l'app parte senza niente installato e non tocca le cartelle vere
dell'utente.

I conflitti con ciò che c'è fuori dall'app (un altro `vicinae` nel `PATH`,
un server già attivo) si segnalano soltanto: Vicinae resta "Attiva" anche
così, e i test lo verificano.

## Scorciatoie su Wayland

Il portale cerca il file `.desktop` nelle cartelle vere dell'utente, non in
quelle temporanee. `portal.ts` ci scrive quello della versione di test e lo
toglie alla fine. In KDE registra anche le scorciatoie con
Meta+Ctrl+Alt+Shift+F11 e F12, così non compare la richiesta di conferma; poi le
toglie. Su altri desktop Wayland la conferma va data a mano.

## Limiti

- **Conferma di KDE**: i test non provano la finestra di conferma né la
  pressione dei tasti, solo che il portale assegni la combinazione.
- **Elementi dati per invisibili**: WebKitWebDriver considera non visibili, e
  con testo vuoto, gli elementi con `line-clamp` o `overflow: hidden`, come i
  titoli degli avvisi e i badge, anche quando si vedono (lo confermano gli
  screenshot). Gli avvisi si cercano dal loro contenitore
  (`data-slot="alert"`), i badge dalla loro presenza nel DOM (`exists`).
- **Log dell'app**: il log del test finisce nella cartella temporanea
  (`<XDG_DATA_HOME>/io.github.sirvlad.tools-app-test/logs/`), che viene cancellata
  alla fine.

## Cosa provano

- **Navigazione**: l'app si apre su Generale, con le sezioni Avvio e Sistema;
  Vicinae ha la sua pagina e non sta nella home.
- **Installazione di Vicinae**:
  - parte da installare e senza scorciatoie;
  - se annulli la conferma non si installa niente;
  - l'installazione scarica davvero da GitHub circa 100 MB, con la barra di
    avanzamento;
  - alla fine Vicinae è "Attiva", anche se c'è un altro server;
  - compare la scorciatoia e, su Wayland, il portale le assegna i tasti;
  - "Rimuovi" riporta allo stato iniziale.

## File

- `webdriver.ts`: il client WebDriver minimo (sessione, ricerca per XPath,
  clic, testo, attese).
- `portal.ts`: registra la versione di test al portale e la toglie.
- `app.test.ts`: i test, con `node:test`.
- `tsconfig.json`: i tipi si controllano con `tsc -p e2e`; Node poi li toglie
  senza compilare.
- `package.json`: dice a Node che i file di questa cartella sono moduli ES.
