# 0010. Cinema mode con layer-shell e inibizioni D-Bus

- Stato: Accettata
- Data: 2026-12-24

## Contesto

Mentre si guarda un film gli altri schermi devono restare neri, le notifiche
non urgenti non devono comparire e lo schermo non deve bloccarsi. Alla fine
tutto torna com'era (ADR 0002).

## Decisione

- **Schermi**: una finestra nera layer-shell (`Overlay`) per ogni schermo da
  oscurare. Non si usano la luminosità, che non arriva al nero e non funziona
  con tutti i monitor, né lo spegnimento, che finisce al primo movimento.
- **Schermo del mouse**: Wayland non dice dov'è il puntatore. All'accensione si
  mettono finestre trasparenti su tutti gli schermi e si guarda in quale entra.
  Se non entra in 300 ms decide `activeOutputName` di KWin, che da solo non
  basta perché cambia anche attivando una finestra da tastiera.
- **Notifiche, blocco, sospensione**: inibizioni D-Bus, legate alla
  connessione. Se l'app muore, il desktop le toglie da solo.
- **App ammesse**: l'elenco sta in `cinema-mode.json`. All'accensione diventa
  l'eccezione di KDE `ShowPopupsInDndMode`, tolta allo spegnimento. Il file
  tiene anche ciò che resta da togliere, per ripulire dopo una chiusura forzata.
  Le eccezioni messe dall'utente in KDE non si toccano.
- Un solo thread possiede tutto lo stato e riceve comandi ed eventi.

## Conseguenze

- Solo KDE Plasma su Wayland.
- La finestra nera copre anche le notifiche: se lo schermo su cui KDE le mostra
  è oscurato, quelle ammesse si trovano solo nella cronologia.
- La pagina ha una sezione propria nel frontend, con una mappa degli schermi.

La spiegazione estesa è nel
[README del crate](../../crates/customizations/cinema-mode/README.md).
