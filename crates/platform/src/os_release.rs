//! Distro da `os-release` (specifica systemd): coppie `CHIAVE=valore`,
//! valori eventualmente tra virgolette.

use std::fs;

use tools_core::Distro;

/// I percorsi della specifica, in ordine
const PATHS: [&str; 2] = ["/etc/os-release", "/usr/lib/os-release"];

/// Distro attuale; vuota se nessun file `os-release` è leggibile
#[must_use]
pub fn distro() -> Distro {
    PATHS
        .iter()
        .find_map(|p| fs::read_to_string(p).ok())
        .map_or_else(Distro::default, |text| parse(&text))
}

fn parse(text: &str) -> Distro {
    let mut distro = Distro::default();
    let mut name = None;
    let mut pretty = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = unquote(value.trim());
        match key.trim() {
            "ID" => distro.id = value,
            "ID_LIKE" => distro.id_like = value.split_whitespace().map(Into::into).collect(),
            "VERSION_ID" => distro.version_id = Some(value),
            "NAME" => name = Some(value),
            "PRETTY_NAME" => pretty = Some(value),
            _ => {}
        }
    }
    distro.name = pretty.or(name).unwrap_or_else(|| distro.id.clone());
    distro
}

/// Toglie le virgolette e gli escape della shell (`\"`, `\\`, `\$`, `` \` ``)
fn unquote(value: &str) -> String {
    let inner = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(value);
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(next) = chars.next()
        {
            out.push(next);
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const KUBUNTU: &str = r#"
PRETTY_NAME="Ubuntu 25.10"
NAME="Ubuntu"
VERSION_ID="25.10"
ID=ubuntu
ID_LIKE=debian
# commento
"#;

    #[test]
    fn kubuntu_fields() {
        let d = parse(KUBUNTU);
        assert_eq!(d.id, "ubuntu");
        assert_eq!(d.id_like, ["debian"]);
        assert_eq!(d.version_id.as_deref(), Some("25.10"));
        assert_eq!(d.name, "Ubuntu 25.10");
    }

    #[test]
    fn several_id_like_and_no_pretty_name() {
        let d = parse("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\nNAME='Linux Mint'\n");
        assert_eq!(d.id_like, ["ubuntu", "debian"]);
        assert_eq!(d.name, "Linux Mint");
        assert!(d.is("debian"));
    }

    #[test]
    fn escapes_are_removed() {
        assert_eq!(unquote(r#""a \"b\" \$c""#), r#"a "b" $c"#);
    }

    #[test]
    fn empty_file_gives_empty_distro() {
        assert_eq!(parse(""), Distro::default());
    }
}
