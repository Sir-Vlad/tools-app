# 0001. Solo Linux

- Stato: Accettata
- Data: 2026-12-24

## Contesto

Le personalizzazioni da portare riguardano il desktop Linux: KDE Plasma 6 su
Wayland (Kubuntu), D-Bus, i portali xdg e KWin. Su Windows e macOS non hanno un
equivalente. Tenere la compatibilità costerebbe codice condizionale e test che
nessuno userebbe.

## Decisione

- L'app supporta solo Linux. `src-tauri/src/lib.rs` ha un `compile_error!`
  fuori da `target_os = "linux"`.
- I bundle sono solo `appimage` e `deb`, e le icone sono solo PNG.
- Le dipendenze per altre piattaforme restano dichiarate in `Cargo.toml`, per
  non chiudere la strada a usi futuri.

## Conseguenze

- Si possono usare direttamente le API Unix (`std::os::unix`, segnali, D-Bus).
- Per portare l'app su un'altra piattaforma servirà un nuovo ADR.
