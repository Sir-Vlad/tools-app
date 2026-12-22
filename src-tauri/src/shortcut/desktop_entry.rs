//! File `<id>.desktop` temporaneo per il portale.
//!
//! Fuori da Flatpak il portale accetta l'id dell'app solo se trova
//! `<id>.desktop` tra le applicazioni e se il suo `Exec` esiste. L'app lo
//! scrive all'avvio, puntato al proprio eseguibile, e lo toglie alla chiusura.
//! Un file con lo stesso nome non creato dall'app non viene mai toccato.

use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

/// Riga che distingue i file creati dall'app
const MARKER: &str = "X-Tools-App-Generated=true";

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().data_dir().map_err(|e| e.to_string())?;
    Ok(dir
        .join("applications")
        .join(format!("{}.desktop", app.config().identifier)))
}

fn is_ours(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| text.lines().any(|l| l.trim() == MARKER))
}

/// Scrive il file; lascia stare un file esistente non creato dall'app
pub fn install(app: &AppHandle) -> Result<(), String> {
    let path = path(app)?;
    if path.exists() && !is_ours(&path) {
        return Err(format!("{} esiste già e non è dell'app: lo lascio com'è", path.display()));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let text = contents(&app.package_info().name, &exe.to_string_lossy());

    let dir = path.parent().ok_or("percorso senza cartella")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // scrittura atomica: il portale non deve mai leggere un file a metà
    let tmp = path.with_extension("desktop.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// Toglie il file, solo se l'ha creato l'app
pub fn remove(app: &AppHandle) {
    if let Ok(path) = path(app)
        && is_ours(&path)
        && let Err(e) = fs::remove_file(&path)
    {
        eprintln!("impossibile togliere {}: {e}", path.display());
    }
}

fn contents(name: &str, exe: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={name}\n\
         Comment=Identità dell'app per i portali xdg; creato e tolto dall'app\n\
         Exec={}\n\
         Terminal=false\n\
         NoDisplay=true\n\
         {MARKER}\n",
        exec_value(exe)
    )
}

/// Percorso come valore di `Exec`, secondo la specifica Desktop Entry
fn exec_value(exe: &str) -> String {
    const RESERVED: &str = " \t\n\"'\\><~|&;$*?#()`";
    let arg = if exe.chars().any(|c| RESERVED.contains(c)) {
        let mut quoted = String::from('"');
        for c in exe.chars() {
            if matches!(c, '"' | '`' | '$' | '\\') {
                quoted.push('\\');
            }
            quoted.push(c);
        }
        quoted.push('"');
        quoted
    } else {
        exe.to_string()
    };
    // poi gli escape del valore stringa del file e dei codici di campo
    arg.replace('\\', "\\\\").replace('%', "%%")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_path_unquoted() {
        assert_eq!(exec_value("/usr/bin/tools-app"), "/usr/bin/tools-app");
    }

    #[test]
    fn reserved_chars_quoted_and_escaped() {
        assert_eq!(exec_value("/home/a b/app"), "\"/home/a b/app\"");
        assert_eq!(exec_value("/x/$y/app"), "\"/x/\\\\$y/app\"");
        assert_eq!(exec_value("/x/100%/app"), "/x/100%%/app");
    }

    #[test]
    fn contents_carry_marker_and_hidden() {
        let text = contents("tools-app", "/usr/bin/tools-app");
        assert!(text.starts_with("[Desktop Entry]\n"));
        assert!(text.contains("\nExec=/usr/bin/tools-app\n"));
        assert!(text.contains("\nNoDisplay=true\n"));
        assert!(text.lines().any(|l| l == MARKER));
    }
}
