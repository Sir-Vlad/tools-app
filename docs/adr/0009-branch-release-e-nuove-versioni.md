# 0009. Branch, release con tag e avviso di nuove versioni

- Stato: Accettata
- Data: 2026-12-24

## Contesto

Serve un percorso unico dal codice alla release, e chi usa l'app deve sapere
quando ce n'è una nuova.

## Decisione

- **Branch**: i branch di lavoro si uniscono solo in `prerelease`, con una pull
  request. `master` accetta solo pull request da `prerelease`.
- **Commit**: l'hook `.githooks/pre-commit` esegue `pnpm check`: lint, tipi,
  formato, clippy e test Rust. Se qualcosa fallisce il commit si ferma.
  `pnpm install` attiva l'hook.
- **CI** (`.github/workflows/ci.yml`): ogni pull request esegue `pnpm check` e
  la build di AppImage e deb. Il job `branch` (`pr.yml`) fallisce se una pull
  request verso `master` non arriva da `prerelease`, o se una verso
  `prerelease` non ha una sola etichetta `release:major`, `release:minor` o
  `release:patch`.
- **Tag e release**: li crea la CI al merge. In `prerelease` nasce una
  pre-release `vX.Y.Z-rc.N`; in `master` la release `vX.Y.Z`, con la versione
  dell'ultima rc. Tra le pull request dopo l'ultima release vince il livello
  più alto. Il calcolo sta in `.github/next-version.sh`.
- **Versione**: è il tag, passato a `tauri build`. Quella in `Cargo.toml` è un
  segnaposto: la CI non può scrivere nei branch protetti.
- **Aggiornamento**: `tauri-plugin-updater`. All'avvio l'app legge
  `latest.json` dall'ultima release e, se c'è una versione più recente, mostra
  una notifica e il pulsante "Aggiorna" in Generale. Installa solo se l'utente
  lo chiede, poi si riavvia. Le pre-release non si segnalano.
- **Firma**: i pacchetti delle release si firmano nella CI con la chiave
  privata nel segreto `TAURI_SIGNING_PRIVATE_KEY`; quella pubblica sta in
  `tauri.conf.json`. L'app rifiuta un pacchetto con una firma diversa.

## Come si pubblica

1. Pull request in `prerelease` con l'etichetta del livello: al merge esce la rc.
2. Pull request da `prerelease` a `master`: al merge esce la release.

## Conseguenze

- Il repository deve restare pubblico: l'app legge le release senza
  credenziali.
- Se si perde la chiave privata, chi ha già l'app non può più aggiornarsi e
  deve reinstallarla a mano. Va tenuta anche fuori da GitHub.
- Con il deb ogni aggiornamento chiede la password di amministratore; con
  l'AppImage no.
- Gli e2e non girano nella CI: servono una sessione grafica e KDE.
