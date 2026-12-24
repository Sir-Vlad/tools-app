# 0004. Scorciatoie: plugin su X11, portale su Wayland, impostate nell'app

- Stato: Accettata
- Data: 2026-12-24

## Contesto

Su Wayland un'app non può catturare i tasti globali da sola. Il plugin
`global-shortcut` di Tauri funziona solo su X11. L'utente vuole scegliere i
tasti nell'app. La conferma del desktop va bene; aprire le impostazioni di
sistema no.

## Decisione

- **X11**: plugin `tauri-plugin-global-shortcut`. Le combinazioni scelte si
  salvano in `shortcuts.json`, con scrittura atomica.
- **Wayland**: portale `GlobalShortcuts` tramite `ashpd`.
  - L'app si registra con `register_host_app`. Serve il file
    `<identifier>.desktop` in `~/.local/share/applications`, che l'app scrive
    all'avvio e cancella alla chiusura.
  - Se il portale non trova ancora il file ("App info not found"), l'app
    riprova.
  - Per cambiare un tasto l'app scollega l'azione e la ricollega con il tasto
    scelto. KDE chiede conferma.
  - Mentre il desktop chiede conferma la sessione è già disponibile: gli altri
    cambi aspettano la risposta e poi ricollegano le azioni aggiornate. Se la
    conferma si annulla, l'app non la ripropone da sola.
  - Se la sessione del portale si chiude, l'app la riapre con un ritardo
    crescente, da 1 a 60 secondi.
- I tasti predefiniti sono tipizzati, `Keys { mods, code }` con
  `keyboard-types` 0.7, non stringhe.
- Si registrano solo le azioni delle personalizzazioni *attive*. Dopo
  un'installazione o una rimozione, `shortcut::refresh` le registra di nuovo.

## Conseguenze

- Le scorciatoie spariscono alla chiusura dell'app (ADR 0002).
- L'identificatore `io.github.sirvlad.tools-app` deve essere valido sia come
  id del bundle sia come id del portale. Lo controlla un test.
