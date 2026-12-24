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
  la build di AppImage e deb. Il job `branch` fallisce se una pull request
  verso `master` non arriva da `prerelease`.
- **Release**: un tag `vX.Y.Z` crea la release su GitHub con i pacchetti. Un
  tag con un suffisso, come `v1.2.0-rc.1`, crea una pre-release.
- **Versione**: sta solo in `Cargo.toml` (`[workspace.package]`). Se il tag non
  corrisponde la CI si ferma.
- **Aggiornamento**: `tauri-plugin-updater`. All'avvio l'app legge
  `latest.json` dall'ultima release e, se c'è una versione più recente, mostra
  una notifica e il pulsante "Aggiorna" in Generale. Installa solo se l'utente
  lo chiede, poi si riavvia. Le pre-release non si segnalano.
- **Firma**: i pacchetti delle release si firmano nella CI con la chiave
  privata nel segreto `TAURI_SIGNING_PRIVATE_KEY`; quella pubblica sta in
  `tauri.conf.json`. L'app rifiuta un pacchetto con una firma diversa.

## Come si pubblica

1. In un branch di lavoro cambia `version` in `Cargo.toml`, poi
   `cargo check` per aggiornare `Cargo.lock`; pull request in `prerelease`.
2. Pull request da `prerelease` a `master`.
3. `git tag vX.Y.Z` sul commit di `master`, poi `git push origin vX.Y.Z`.

## Conseguenze

- Il repository deve restare pubblico: l'app legge le release senza
  credenziali.
- Se si perde la chiave privata, chi ha già l'app non può più aggiornarsi e
  deve reinstallarla a mano. Va tenuta anche fuori da GitHub.
- Con il deb ogni aggiornamento chiede la password di amministratore; con
  l'AppImage no.
- Gli e2e non girano nella CI: servono una sessione grafica e KDE.
