use std::env;
use std::path::{Path, PathBuf};

/// Percorso di un programma cercato nel `PATH`, se c'è ed è eseguibile
#[must_use]
pub fn find_program(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|p| is_executable(p))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sh() {
        assert!(find_program("sh").is_some());
    }

    #[test]
    fn missing_program_is_none() {
        assert_eq!(find_program("tools-app-programma-che-non-esiste"), None);
    }
}
