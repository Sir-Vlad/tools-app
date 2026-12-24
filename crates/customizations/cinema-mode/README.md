# Cinema mode

Oscura gli schermi che non stai guardando, silenzia le notifiche e impedisce blocco dello schermo e sospensione. Si accende e si spegne con `Ctrl+Alt+C` o dalla pagina in Tools. Funziona solo in KDE Plasma su Wayland.

Qui sotto c'è il percorso completo del codice: cosa succede quando premi la scorciatoia, quali protocolli entrano in gioco e perché ogni pezzo è fatto così. Conviene leggerlo con i sorgenti aperti accanto.

## Il vincolo da cui parte tutto

Quando cinema mode si spegne il desktop deve tornare com'era, anche se l'app muore con `SIGKILL` e nessun codice di pulizia può girare. Per questo quasi tutto lo stato è legato a una connessione. Alla fine del processo il kernel chiude i suoi socket, l'altro capo se ne accorge e butta via quello che apparteneva a quel client.

| Cosa cambia | Chi lo tiene | Se l'app muore |
|---|---|---|
| Finestre nere | KWin, per la connessione Wayland | spariscono subito |
| Notifiche, blocco, sospensione | tre servizi di KDE, per la connessione D-Bus | tornano normali subito |
| App che possono notificare | `plasmanotifyrc`, un file | si puliscono al prossimo avvio di Tools |

La terza riga è l'eccezione, e spiega perché `exceptions.rs` è il file con più precauzioni.

## I file

| File | Contenuto |
|---|---|
| `lib.rs` | funzioni pubbliche, stato condiviso, `Customization` e `Action` |
| `worker.rs` | il thread, la coda dei comandi, l'accensione e lo spegnimento |
| `screens.rs` | client Wayland: schermi, finestre, puntatore |
| `quiet.rs` | client D-Bus: le tre inibizioni e la domanda a KWin |
| `exceptions.rs` | impostazioni su disco ed eccezioni di KDE |
| `apps.rs` | lettura dei file `.desktop` |

Fuori dal crate ci sono `src-tauri/src/cinema.rs` (comandi Tauri), `src/store/cinemaStore.ts` (stato nel frontend) e `src/components/cinema/` (la pagina). Il crate non dipende da Tauri.

## Dalla scorciatoia agli schermi neri

```mermaid
sequenceDiagram
    participant U as Scorciatoia o pagina
    participant W as Thread cinema-mode
    participant D as Servizi D-Bus
    participant K as KWin (Wayland)
    U->>W: Request { Toggle, reply }
    W->>D: tre inibizioni
    W->>W: eccezioni in plasmanotifyrc
    W->>K: finestra trasparente su ogni schermo
    K-->>W: configure (dimensioni)
    W->>K: disegna il pixel trasparente
    K-->>W: pointer enter su una finestra
    W->>K: toglie quella, colora di nero le altre
    W-->>U: publish(State), poi reply
```

La scorciatoia arriva a `Toggle::run`, la pagina al comando `cinema_toggle`. Tutte e due chiamano `toggle()` in `lib.rs`, che manda un `Command::Toggle` al thread e aspetta l'esito. L'attesa blocca chi chiama, quindi entrambe passano da `spawn_blocking` e non fermano né l'interfaccia né il runtime asincrono.

## Il thread

`CinemaMode::start` viene chiamata quando la personalizzazione si attiva, e lancia un thread di nome `cinema-mode`. Tutto lo stato mutabile sta nella struct `Cinema`, che nasce e muore lì dentro:

```rust
struct Cinema {
    event_loop: EventLoop<'static, Events>,
    events: Events,                 // schermi e richieste in coda
    exceptions: Exceptions<Plasma>,
    quiet: Option<Quiet>,           // presente quando è accesa
}
```

Non c'è un booleano `on`. Cinema mode è accesa se `quiet` è `Some`, così lo stato dichiarato e le inibizioni attive non possono divergere.

Con un solo proprietario non servono lock attorno a schermi ed eccezioni, e due comandi non si sovrappongono: se premi la scorciatoia mentre un clic è in corso, il secondo aspetta in coda.

### Avvio

`worker::start` crea il thread e resta in attesa su un canale `ready`. Il thread costruisce `Cinema` e manda `Ok` o l'errore. Solo dopo l'`Ok` il `Sender` finisce nella variabile globale `WORKER`. Se manca un protocollo Wayland o le impostazioni sono illeggibili, `start` restituisce l'errore e Tools mostra la personalizzazione come non attiva.

Prima di entrare nel ciclo si fanno due `roundtrip`. Ognuno manda le richieste e aspetta che KWin le abbia elaborate tutte: il primo fa arrivare gli schermi, il secondo i loro nomi, che passano da un oggetto creato durante il primo.

### Il ciclo di eventi

Il thread deve ascoltare due fonti insieme, il socket di Wayland e il canale dei comandi. `calloop` le registra entrambe e `dispatch(None, …)` dorme finché una delle due ha qualcosa. A riposo il consumo di CPU è nullo.

Il callback del canale non esegue il comando: lo mette in `events.requests`. Mentre `dispatch` è in corso `event_loop` ed `events` sono già presi in prestito, e un comando come `Toggle` deve poter richiamare `dispatch` a sua volta per aspettare il mouse. Si raccoglie dentro il callback e si esegue fuori:

```rust
loop {
    self.event_loop.dispatch(None, &mut self.events)?;
    while let Some(Request { command, reply }) = self.events.requests.pop_front() {
        let result = match command { /* … */ };
        self.publish();
        let _ = reply.send(result);
    }
    if self.events.screens.all_dark() { self.turn_off_logged(); }
    self.publish();
}
```

`publish` viene prima di `reply`: chi riceve la risposta trova già lo stato nuovo. Il controllo `all_dark` gira dopo ogni risveglio, e copre il caso in cui stacchi l'unico schermo illuminato.

Il rovescio è che le chiamate D-Bus sono bloccanti e girano su questo stesso thread. Mentre aspetta KDE, il thread non elabora altro. Ogni chiamata ha un limite di 5 secondi, quindi l'attesa resta finita.

### Arresto

`start` restituisce un `Worker`, che Tools conserva finché la personalizzazione è attiva. La pulizia sta nel suo `Drop`: toglie l'`Handle` da `WORKER`, così nessuno può più mandare comandi, invia `Command::Stop` e fa `join` del thread. Alla chiusura normale di Tools succede questo.

## Accensione e spegnimento

```rust
fn turn_on(&mut self) -> Result<()> {
    self.begin()?;                       // inibizioni ed eccezioni
    let result = self.darken_others();   // mouse e schermi
    if result.is_err() {
        self.turn_off_logged();
    }
    result
}
```

Se un passo fallisce si torna a spenta e l'errore arriva a chi ha chiesto: la pagina lo mostra in un avviso, la scorciatoia in una notifica. Dentro `begin`, `quiet` resta una variabile locale finché le eccezioni non sono scritte. Se la scrittura fallisce esce dallo scope e il suo `Drop` chiude la connessione D-Bus.

`set_screen` serve ai clic sulla mappa. Oscurare uno schermo da spenta chiama `begin` e poi copre solo quello. Se il comando viene rifiutato e cinema mode era spenta, torna spenta.

`turn_off` toglie le finestre, mette `quiet` a `None` e rimuove le eccezioni. In quest'ordine perché solo l'ultimo passo può fallire, e quando accade schermi e notifiche sono già a posto.

## Le finestre nere

### Perché layer-shell

Abbassare la luminosità non arriva al nero e non funziona con tutti i monitor. Uno schermo spento si riaccende al primo movimento. Una finestra normale non può scegliere dove stare e potrebbe finire sotto un pannello o un video a schermo intero.

`wlr-layer-shell` è il protocollo per i pezzi del desktop, come pannelli e sfondi. Tauri non lo espone, quindi `screens.rs` è un client Wayland a sé, scritto con `smithay-client-toolkit`. Ogni finestra è una `Cover`, creata così:

| Impostazione | Effetto |
|---|---|
| `Layer::Overlay` | il livello più alto, sopra anche alle finestre a schermo intero |
| `Some(&output)` | lo schermo lo decide Tools |
| `Anchor::all()` | attaccata ai quattro bordi, quindi grande quanto lo schermo |
| `set_exclusive_zone(-1)` | ignora lo spazio riservato dai pannelli e li copre senza spostarli |
| `KeyboardInteractivity::None` | non prende mai la tastiera: lo spazio mette ancora in pausa il film |

### Quando si disegna

In Wayland una finestra layer-shell non può mostrare niente appena creata. Il primo `commit` è vuoto e significa "sono pronta". KWin risponde con un evento `configure` che contiene le dimensioni, e solo allora si può allegare un'immagine. Per questo `Cover` ha `size: Option<(i32, i32)>`, e `draw` esce subito finché è `None`.

Ne segue che cambiare `black` prima del `configure` è sicuro: `draw` non fa nulla, e quando il `configure` arriva disegna con il colore aggiornato.

### Un pixel solo

Un'immagine a 4K con 4 byte per pixel occupa circa 32 MB. `draw` ne crea una di 1×1 e usa `wp_viewporter`, che dice al compositor di mostrarla con altre dimensioni:

```rust
let argb: u32 = if cover.black { 0xff00_0000 } else { 0 };
cover.viewport.set_destination(width, height);
buffer.attach_to(surface)?;
surface.damage_buffer(0, 0, 1, 1);
cover.layer.commit();
```

Il colore è ARGB: `0xff000000` è nero opaco, `0` è del tutto trasparente. Le modifiche a una superficie Wayland restano in sospeso fino al `commit`, che le applica insieme.

L'immagine sta in memoria condivisa (`wl_shm`). `SlotPool` arrotonda gli spazi che assegna, quindi il `canvas` è più lungo dei 4 byte richiesti e il codice scrive solo il primo pixel.

### Clic e puntatore

Una superficie riceve i clic su tutta la sua area, se non chiede altro. Per i neri va bene: il clic arriva a Tools, che lo ignora, e non raggiunge la finestra coperta. Quando il puntatore entra, `set_cursor(serial, None, 0, 0)` gli assegna un'immagine vuota e lo nasconde.

## Dove si trova il mouse

Wayland non ha una richiesta per leggere la posizione del puntatore. Un client riceve però un evento `enter` quando il puntatore si trova su una sua superficie, anche se è la superficie a comparire sotto un mouse fermo.

1. `look_for_pointer` azzera `pointed` e crea una `Cover` trasparente su ogni schermo.
2. `pointer_screen` richiama `dispatch` con il tempo rimasto, finché `pointer_frame` scrive in `pointed` lo schermo della superficie toccata.
3. `darken_except` toglie la `Cover` di quello schermo e ridisegna le altre in nero.

Le finestre trasparenti diventano quelle nere, senza crearne di nuove. Nelle prove tutto questo ha richiesto circa 35 ms.

Durante un trascinamento KWin può non mandare l'`enter`, perché il puntatore appartiene a chi sta trascinando. Dopo 300 ms si passa a `quiet::active_screen`, che chiede a KWin `activeOutputName` via D-Bus. Resta una riserva perché lo schermo attivo cambia anche quando passi a una finestra con la tastiera, e allora il mouse può essere altrove.

Con meno di due schermi `darken_others` esce prima di tutto questo.

## Schermi collegati e scollegati

Dopo l'avvio gli eventi degli schermi arrivano nello stesso ciclo. `output_destroyed` elimina la `Cover` di uno schermo staccato, e se lo ricolleghi per Wayland è un oggetto nuovo, senza `Cover`: riparte illuminato. Per gli schermi nuovi non c'è codice apposta, basta il `publish` a fine ciclo.

`all_dark` richiede almeno una `Cover` e che tutti gli schermi rimasti siano neri. La prima condizione serve quando non c'è nessuno schermo: "tutti neri" su un elenco vuoto sarebbe vero.

`set` conta gli schermi illuminati e rifiuta di oscurare l'ultimo. La pagina disattiva già quel pulsante, ma tra il disegno della pagina e il clic uno schermo può essere stato staccato, quindi la regola deve valere qui.

## Notifiche, blocco e sospensione

`Quiet::start` apre una connessione D-Bus nuova, usata solo per questo, e fa tre chiamate:

| Servizio | Metodo | Effetto |
|---|---|---|
| `org.freedesktop.Notifications` | `Inhibit` | attiva "Non disturbare" |
| `org.freedesktop.ScreenSaver` | `Inhibit` | niente blocco automatico |
| `org.kde.Solid.PowerManagement.PolicyAgent` | `AddInhibition` con `1` | niente sospensione automatica |

Ogni chiamata restituisce un numero con cui annullarla, che il codice ignora. I servizi seguono il client che ha fatto la richiesta e la cancellano quando sparisce dal bus, quindi `Drop` chiude la connessione e le tre inibizioni cadono insieme. Con tre annullamenti separati uno potrebbe fallire. La stessa strada copre il `SIGKILL`.

La connessione deve essere dedicata: se fosse condivisa con altre parti dell'app, chiuderla romperebbe anche quelle.

È KDE a conservare le notifiche nella cronologia e a decidere se mostrare quelle critiche, secondo la tua impostazione.

## App che possono notificare

KDE ha un'eccezione per app, la chiave `ShowPopupsInDndMode` in `plasmanotifyrc`:

```ini
[Applications][org.kde.konsole]
ShowPopupsInDndMode=true
```

Essendo un file, nessuno la toglie se l'app muore. `cinema-mode.json`, nella cartella dei dati di Tools, contiene quindi due elenchi. `allowed` sono le app scelte da te, `applied` le eccezioni scritte in KDE da Tools e ancora da togliere.

L'ordine delle scritture in `apply_one` conta:

```rust
if self.settings.applied.contains(&app) || self.store.is_set(&app)? {
    return Ok(());
}
self.settings.applied.push(app);
self.settings.save(&self.path)?;   // prima il registro
// … poi self.store.set(app)
```

Se il processo muore tra le due scritture, il registro nomina un'eccezione mai creata, e toglierla non fa danni. Nell'ordine inverso ne resterebbe una in KDE che Tools non sa di dover togliere. `remove` fa il contrario per lo stesso motivo: prima toglie da KDE, poi dal registro.

`is_set` protegge le eccezioni messe da te. Se la chiave è già `true`, l'app non entra in `applied` e quindi non verrà rimossa.

`Exceptions::load` chiama subito `remove`. In un avvio normale `applied` è vuoto e non succede niente, dopo una chiusura forzata contiene gli avanzi.

`save` scrive un file temporaneo e lo rinomina. Nello stesso filesystem `rename` è atomico: chi legge trova il file vecchio o quello nuovo, mai uno a metà. Se il JSON è comunque illeggibile, `load` restituisce un errore invece di ripartire da vuoto, perché così perderebbe il registro.

Le scritture in KDE passano da `kwriteconfig6`, un processo per ogni app. `--notify` avvisa Plasma del cambio, che altrimenti vedrebbe solo al riavvio.

L'accesso a KDE sta dietro il trait `Store`, con due implementazioni: `Plasma` e, nei test, un insieme in memoria. Così i test del registro girano senza toccare la configurazione vera.

## L'elenco delle app

`apps::list` legge i file `.desktop` in `$XDG_DATA_HOME` e poi in `$XDG_DATA_DIRS`. L'id è il percorso relativo senza estensione, con `/` sostituito da `-`: `kde/foo.desktop` diventa `kde-foo`. È anche l'id che usa KDE nelle eccezioni.

La mappa dei risultati è `HashMap<String, Option<String>>`, dove `None` vuol dire "trovata ma nascosta". Serve perché vince la prima cartella: se nascondi un'app con un file nella tua cartella, quel `None` impedisce che ricompaia dalla copia di sistema.

`visible_name` legge solo la sezione `[Desktop Entry]`, scarta le voci con `NoDisplay` o `Hidden` e quelle che non sono `Application`, e preferisce `Name[it]` a `Name` secondo la lingua del sistema. La scansione scende nelle sottocartelle ma non nei collegamenti a cartelle, che potrebbero formare un ciclo.

## Lo stato condiviso e la pagina

`lib.rs` ha tre variabili globali:

| Variabile | Tipo | Uso |
|---|---|---|
| `WORKER` | `Mutex<Option<Handle>>` | il canale verso il thread, `None` se non attiva |
| `STATE` | `Mutex<State>` | copia dell'ultimo stato pubblicato |
| `LISTENER` | `OnceLock<Box<dyn Fn()>>` | funzione da chiamare a ogni cambio |

Il resto del progetto evita le globali ([ADR 0005](../../../docs/adr/0005-registro-come-stato-dell-app.md)). Qui servono perché `Action::run` riceve solo un `Context` generico, che non può portare lo stato di una singola personalizzazione, e anche i comandi della pagina devono raggiungere lo stesso thread.

`STATE` permette di leggere lo stato senza passare dalla coda. `publish` la confronta con il valore nuovo e chiama `LISTENER` solo se è cambiata, dopo aver rilasciato il lock, così la funzione può richiamare `state()` senza bloccarsi.

`src-tauri/src/cinema.rs` registra come listener l'invio dell'evento `cinema-changed`. L'evento non contiene dati: lo store del frontend lo riceve e richiede `cinema_state`. Anche dopo un clic la pagina non si aggiorna da sola ma aspetta quell'evento, quindi scorciatoia, clic e monitor staccati seguono la stessa strada.

`ScreenMap.vue` calcola il rettangolo che contiene tutti gli schermi e converte posizione e dimensioni di ognuno in percentuali. Le proporzioni della mappa sono quelle del rettangolo, quindi il disegno corrisponde alla disposizione vera. Gli schermi con connettore `eDP` o `LVDS` sono quelli integrati e si chiamano "Portatile", gli altri usano marca e modello.

## Compilazione

Cinema mode è una feature di Cargo, `cinema-mode`, inclusa nel profilo `kubuntu`. Senza la feature il crate non viene compilato e i comandi Tauri non esistono. Durante l'esecuzione `requires()` chiede KDE, una sessione Wayland e i programmi `kreadconfig6` e `kwriteconfig6`.

## Limiti

- La finestra nera copre anche le notifiche. Se KDE le mostra su uno schermo oscurato, quelle ammesse si leggono solo nella cronologia.
- Se in KDE un'app è impostata in modo esplicito su "non mostrare" e la ammetti in Tools, allo spegnimento la chiave viene cancellata. Vale allora il valore predefinito di KDE, che ha lo stesso effetto.
- Dopo una chiusura forzata le eccezioni restano in KDE fino al prossimo avvio di Tools.
## Cosa è stato provato

In un KWin virtuale con due schermi, con i servizi di KDE simulati, sono stati provati accensione, colore dei pixel, schermi scollegati e ricollegati e chiusura forzata. I test del crate (`cargo test -p tools-cinema-mode`) coprono il registro delle eccezioni e la lettura dei file `.desktop`.

Restano da provare una sessione Plasma vera, i monitor fisici, il puntatore nascosto e i clic sul nero.

La versione breve di queste decisioni è nell'[ADR 0010](../../../docs/adr/0010-cinema-mode.md).
