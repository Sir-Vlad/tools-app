# 0003. Workspace Cargo, un crate per personalizzazione, scelta con le feature

- Stato: Accettata
- Data: 2026-12-24

## Contesto

Le personalizzazioni dipendono dalla distro e dal desktop. Si vuole scegliere
a compilazione quali includere, come con dei `define`, e controllare
all'avvio se il sistema le supporta.

## Decisione

- Il workspace sta alla radice del repository. I membri sono `src-tauri`,
  `crates/core` (`tools-core`), `crates/platform` (`tools-platform`) e
  `crates/customizations/*`. `Cargo.lock`, `clippy.toml` e `target/` stanno
  alla radice.
- Ogni personalizzazione è un crate `tools-<id>` e non dipende da
  Tauri: usa solo `tools-core`, `tools-platform` e il `Context` che le dà
  l'app.
- Le feature di `src-tauri` decidono quali personalizzazioni includere. I
  profili prendono il nome dalla distro: `default = ["kubuntu"]`,
  `kubuntu = ["cinema-mode", "vicinae-launcher"]`.
- All'avvio `tools-platform::detect()` legge la distro da `os-release`, il
  desktop da `XDG_CURRENT_DESKTOP` e la sessione da `XDG_SESSION_TYPE`. Ogni
  personalizzazione dichiara i suoi `Requirements`.
- Una personalizzazione non adatta al sistema si mostra disattivata, con il
  motivo.
- Lint comuni in `[workspace.lints.clippy]`: `all`, `pedantic`, `unwrap_used`,
  `expect_used` e `allow_attributes`. Al posto di `allow` si usa
  `#[expect(..., reason)]`.

## Conseguenze

- Aggiungere una personalizzazione vuol dire creare un crate, aggiungere una
  feature e una riga in `compiled()`. Il frontend genera la sua pagina da solo.
- Il crate `kde` è previsto come crate a parte, ma non esiste ancora.
