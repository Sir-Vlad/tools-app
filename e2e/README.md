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
pnpm tauri build --debug --no-bundle   # l'app di debug con il frontend incluso
pnpm test:e2e                          # tsc -p e2e, poi node --test
```

- **Build di debug**: `--debug --no-bundle` crea `target/debug/tools-app` con
  il frontend dentro. Un `cargo build` semplice non basta, perché quella build
  cerca il server di Vite su `localhost:1420`.
- **Chiudi tools-app prima di lanciarli**: l'app consente una sola istanza.
  Se un'altra copia è già aperta, quella del test passa la mano e si chiude.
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

## Limiti

- **Scorciatoie su Wayland**: con le cartelle temporanee il portale non trova
  il file `.desktop` dell'app, perché lo cerca nelle cartelle vere dell'utente.
  La registrazione fallisce con "App info not found" e le scorciatoie non
  vengono registrate. Il test controlla quindi che la scorciatoia compaia
  nell'elenco, non che il tasto funzioni.
- **Elementi dati per invisibili**: WebKitWebDriver considera non visibili, e
  con testo vuoto, gli elementi con `line-clamp` o `overflow: hidden`, come i
  titoli degli avvisi e i badge, anche quando si vedono (lo confermano gli
  screenshot). Gli avvisi si cercano dal loro contenitore
  (`data-slot="alert"`), i badge dalla loro presenza nel DOM (`exists`).
- **Log dell'app**: il log del test finisce nella cartella temporanea
  (`<XDG_DATA_HOME>/io.github.sirvlad.tools-app/logs/`), che viene cancellata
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
  - compare la scorciatoia;
  - "Rimuovi" riporta allo stato iniziale.

## File

- `webdriver.ts`: il client WebDriver minimo (sessione, ricerca per XPath,
  clic, testo, attese).
- `app.test.ts`: i test, con `node:test`.
- `tsconfig.json`: i tipi si controllano con `tsc -p e2e`; Node poi li toglie
  senza compilare.
- `package.json`: dice a Node che i file di questa cartella sono moduli ES.
