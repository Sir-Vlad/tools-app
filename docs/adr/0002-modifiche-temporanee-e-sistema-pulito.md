# 0002. Modifiche temporanee, sistema pulito, conflitti solo segnalati

- Stato: Accettata
- Data: 2026-12-24

## Contesto

Le personalizzazioni di partenza erano script bash
(`/mnt/data/customizzations/*.sh`) che cambiavano il sistema in modo
permanente: servizi systemd, file in `~/.local`, scorciatoie di KDE.
L'app deve ottenere lo stesso risultato senza lasciare tracce.

## Decisione

1. **Solo Rust.** Degli script si tiene *cosa* ottengono; il *come* si
   riprogetta (D-Bus, protocolli Wayland, file gestiti dal programma).
2. **Scorciatoie solo con l'app attiva.** Quando l'app si chiude, spariscono.
3. **Modifiche temporanee.** Ogni modifica al sistema vale finché l'app la
   tiene attiva. Alla disattivazione o alla chiusura il sistema torna com'era.
4. **Sistema pulito.** L'app è progettata per un sistema pulito. Non considera
   gli script e non cerca, non usa e non rimuove ciò che hanno installato.
5. **Solo i dati dell'app.** L'app usa solo i propri file, nella sua cartella
   dei dati (`~/.local/share/io.github.sirvlad.tools-app`), e i programmi che
   ha installato lei.
6. **Conflitti solo segnalati, mai bloccanti.** Se nel sistema c'è altro dello
   stesso tipo (un'altra installazione nel `PATH`, un server già attivo),
   l'app non lo usa e non lo tocca. Lo segnala come "possibile conflitto" e la
   personalizzazione resta attiva.

## Conseguenze

- Nel modello (`tools-core`):
  - `Installer::conflicts` elenca i possibili conflitti;
  - se `Customization::start` restituisce `Error::Conflict`, la
    personalizzazione si attiva lo stesso e il conflitto si mostra nella sua
    pagina;
  - gli altri errori di `start` impediscono l'attivazione.
- Le installazioni stanno nella cartella dei dati e si tolgono dall'app con
  "Rimuovi".
- Se l'app viene chiusa con `SIGKILL`, ciò che ha avviato resta attivo. Lo
  risolverà un journal di ripristino, non ancora fatto.
