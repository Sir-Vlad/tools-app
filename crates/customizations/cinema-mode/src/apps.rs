//! App installate, dai file `.desktop`.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct App {
    /// Nome del file `.desktop` senza estensione: così KDE identifica l'app
    pub id: String,
    pub name: String,
    /// Può notificare durante cinema mode
    pub allowed: bool,
}

/// In ordine alfabetico
pub(crate) fn list(allowed: &[String]) -> Vec<App> {
    let lang = language();
    // la prima cartella vince: quella dell'utente nasconde quelle del sistema
    let mut found: HashMap<String, Option<String>> = HashMap::new();
    for dir in data_dirs() {
        let root = dir.join("applications");
        scan(&root, &root, &lang, &mut found);
    }
    let mut apps: Vec<_> = found
        .into_iter()
        .filter_map(|(id, name)| {
            Some(App {
                allowed: allowed.contains(&id),
                name: name?,
                id,
            })
        })
        .collect();
    apps.sort_by_cached_key(|a| (a.name.to_lowercase(), a.id.clone()));
    apps
}

fn data_dirs() -> Vec<PathBuf> {
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|h| h.join(".local/share")));
    let system = env::var_os("XDG_DATA_DIRS")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    home.into_iter().chain(env::split_paths(&system)).collect()
}

/// `it` da `it_IT.UTF-8`; vuota se non impostata
fn language() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|v| env::var(v).ok().filter(|v| !v.is_empty()))
        .and_then(|v| v.split(['_', '.', '@']).next().map(str::to_owned))
        .unwrap_or_default()
}

fn scan(root: &Path, dir: &Path, lang: &str, found: &mut HashMap<String, Option<String>>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        // `is_dir` segue i collegamenti: non si scende in quelli, che possono
        // formare un ciclo
        if path.is_dir() && !path.is_symlink() {
            scan(root, &path, lang, found);
        } else if path.extension().is_some_and(|e| e == "desktop")
            && let Ok(relative) = path.strip_prefix(root)
            && let Ok(text) = fs::read_to_string(&path)
        {
            // `kde/foo.desktop` ha id `kde-foo`
            let id = relative
                .with_extension("")
                .to_string_lossy()
                .replace('/', "-");
            found.entry(id).or_insert_with(|| visible_name(&text, lang));
        }
    }
}

/// Il nome da mostrare, o `None` se il file non è un'app visibile nei menu
fn visible_name(text: &str, lang: &str) -> Option<String> {
    let localized = format!("Name[{lang}]");
    let mut names = (None, None);
    let mut application = false;
    let entry = text
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "[Desktop Entry]")
        .skip(1)
        .take_while(|l| !l.starts_with('['));
    for (key, value) in entry.filter_map(|l| l.split_once('=')) {
        let (key, value) = (key.trim(), value.trim());
        match key {
            "Type" => application = value == "Application",
            "NoDisplay" | "Hidden" if value == "true" => return None,
            "Name" => names.1 = Some(value),
            _ if key == localized => names.0 = Some(value),
            _ => {}
        }
    }
    names
        .0
        .or(names.1)
        .filter(|_| application)
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KONSOLE: &str = "[Desktop Entry]\nType=Application\nName=Terminal\nName[it]=Terminale\n\n[Desktop Action new]\nName=New window\n";

    #[test]
    fn name_follows_the_language() {
        assert_eq!(visible_name(KONSOLE, "it").as_deref(), Some("Terminale"));
        assert_eq!(visible_name(KONSOLE, "fr").as_deref(), Some("Terminal"));
    }

    #[test]
    fn hidden_entries_and_links_are_skipped() {
        let hidden = KONSOLE.replace("Name=Terminal", "Name=Terminal\nNoDisplay=true");
        assert_eq!(visible_name(&hidden, "it"), None);
        assert_eq!(
            visible_name("[Desktop Entry]\nType=Link\nName=Sito\n", "it"),
            None
        );
    }
}
