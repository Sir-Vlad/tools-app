# 0005. Registro e ciclo di vita come stato dell'app, senza globali

- Stato: Accettata
- Data: 2026-12-24

## Contesto

All'inizio le personalizzazioni erano `static` e il registro un `OnceLock`
globale, inizializzato alla prima chiamata, qualunque fosse. Il momento in cui
si rilevava il sistema non era definito, e lo stato globale era difficile da
seguire.

## Decisione

- **Niente `static` per personalizzazioni e registro.** Le personalizzazioni
  sono struct unitarie (`&tools_vicinae_launcher::VicinaeLauncher`).
- **Il registro è stato di Tauri.** `Registry::detect()` crea il registro
  dentro `setup`, prima di tutto il resto, e lo inserisce con `app.manage`.
  Lo si legge tramite l'`AppHandle`.
- **Personalizzazione attiva** vuol dire adatta al sistema e, se serve un
  programma, installata. Per ognuna il registro tiene:
  - `active`, con il `Running` lasciato da `start`;
  - `failed`, l'errore di avvio, se c'è;
  - `conflicts`, i conflitti segnalati da `start`.
- **Ciclo di vita.**
  - All'avvio `start_all` attiva le personalizzazioni in background, per non
    ritardare la finestra, poi registra le scorciatoie. Alla fine l'evento
    `customizations-changed` aggiorna il frontend.
  - Dopo un'installazione o una rimozione `sync` attiva o disattiva.
  - Alla chiusura (`RunEvent::Exit`) `stop_all` lascia tutti i `Running`.
    Prima aspetta l'attivazione in corso e blocca le successive: nessun server
    resta acceso se si esce durante l'avvio.
- **`Running = Box<dyn Send>`.** Ciò che una personalizzazione ha avviato si
  ferma nel suo `Drop`, per esempio il server di Vicinae con `SIGTERM`.
- **Lock.** Il lock condiviso `lock()` recupera i `Mutex` avvelenati da un
  panico, perché le mappe che proteggono restano sempre coerenti.

## Conseguenze

- Una personalizzazione non deve sapere niente di Tauri. Riceve un `Context`
  con `notify` e `data_dir`.
- Fermare qualcosa significa toglierlo dalla mappa e lasciarlo, fuori dal
  lock, perché può richiedere qualche secondo.
