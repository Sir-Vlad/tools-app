use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use sha2::{Digest, Sha256};
use tools_core::{Error, Progress, Result};

/// Scarica `url` in `dest` e lo rende eseguibile, solo se il contenuto ha lo
/// SHA-256 atteso (esadecimale minuscolo). Scrive prima in `<dest>.part`: un
/// download interrotto o diverso non lascia niente in `dest`.
///
/// # Errors
/// Se il download, la verifica o la scrittura non riescono
pub fn download(
    url: &str,
    sha256: &str,
    dest: &Path,
    progress: &mut dyn FnMut(Progress),
) -> Result<()> {
    let mut part = dest.as_os_str().to_owned();
    part.push(".part");
    let part = Path::new(&part);
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir)?;
    }
    let result = fetch(url, sha256, part, progress).and_then(|()| {
        fs::set_permissions(part, fs::Permissions::from_mode(0o755))?;
        fs::rename(part, dest)?;
        Ok(())
    });
    if result.is_err() {
        let _ = fs::remove_file(part);
    }
    result
}

fn fetch(url: &str, sha256: &str, part: &Path, progress: &mut dyn FnMut(Progress)) -> Result<()> {
    let failed = |reason: String| Error::Download {
        url: url.into(),
        reason,
    };
    let response = ureq::get(url).call().map_err(|e| failed(e.to_string()))?;
    let body = response.into_body();
    let total = body.content_length();
    let mut reader = body.into_reader();

    let mut file = File::create(part)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 64 * 1024];
    let mut done = 0;
    progress(Progress { done, total });
    loop {
        let n = reader.read(&mut buf).map_err(|e| failed(e.to_string()))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        done += n as u64;
        progress(Progress { done, total });
    }
    file.sync_all()?;

    let actual = hex(&hasher.finalize());
    if actual == sha256 {
        Ok(())
    } else {
        Err(Error::Checksum {
            url: url.into(),
            actual,
        })
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

#[cfg(test)]
mod tests {
    use super::hex;

    #[test]
    fn hex_is_lowercase_and_padded() {
        assert_eq!(hex(&[0x00, 0x0f, 0xab]), "000fab");
    }
}
