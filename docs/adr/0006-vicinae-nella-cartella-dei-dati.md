# 0006. Vicinae: AppImage nella cartella dei dati, server solo con l'app

- Stato: Accettata
- Data: 2026-12-24

## Contesto

La ricerca globale usa [Vicinae](https://github.com/vicinaehq/vicinae).
L'utente ha chiesto Ctrl+Spazio, che apre e chiude la finestra
(`vicinae toggle`), e un'installazione gestita dall'app, nel rispetto
dell'ADR 0002.

## Decisione

- **Dove**: `<data_dir>/vicinae/<versione>/Vicinae-<arch>.AppImage`. Nessun
  wrapper, file desktop, icona o servizio nel sistema. L'app usa solo questa
  copia; un `vicinae` nel `PATH` è solo un conflitto.
- **Versione e verifica**:
  - la versione è fissata nel codice (`v0.29.1`), insieme allo SHA-256
    pubblicato da GitHub per x86_64 e aarch64;
  - per aggiornare si cambiano entrambi;
  - all'installazione le versioni precedenti si cancellano.
- **Download**: `ureq` 3 con rustls, in `tools-platform::download`.
  - L'app scrive su `<file>.part`, controlla l'hash, rende il file eseguibile
    e lo rinomina.
  - Se il download si interrompe o l'hash non corrisponde, non resta niente.
- **Avanzamento**: un evento `install-progress` ogni 100 ms, più quello finale.
  La barra si anima in modo lineare per lo stesso tempo.
- **Server**:
  - l'app lancia `vicinae server` quando la personalizzazione si attiva e lo
    ferma con `SIGTERM`; dopo 3 secondi lo forza;
  - se `vicinae ping` risponde già, l'app non ne avvia un altro e non tocca
    quello. Lo segnala come conflitto e la scorciatoia usa quel server.
- **UI**: "Installa" e "Rimuovi" nella pagina della personalizzazione, con una
  conferma (`AlertDialog`).
- **Configurazione**: `close_on_focus_loss` e la tastiera `on_demand` sono
  impostazioni di Vicinae dell'utente, non dell'app.

## Conseguenze

- Dipendenze dirette nuove: `ureq`, che porta rustls e aws-lc-rs, poi `sha2` e
  `rustix`.
- Serve la rete al momento dell'installazione. Dopo, l'app scarica solo il
  font Roboto da Google Fonts, l'unico sito esterno ammesso dalla CSP
  (`tauri.conf.json`), e legge l'ultima versione da GitHub (ADR 0009). Senza
  rete funziona lo stesso.
