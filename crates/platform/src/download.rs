use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};
use tools_core::{Error, Progress, Result};

/// Attesa massima per collegarsi e per ogni lettura: una rete che si blocca dà
/// un errore, mentre un download lento ma attivo continua
const TIMEOUT: Duration = Duration::from_secs(30);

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
    let response = ureq::get(url)
        .config()
        .timeout_resolve(Some(TIMEOUT))
        .timeout_connect(Some(TIMEOUT))
        .timeout_per_read(Some(TIMEOUT))
        .build()
        .call()
        .map_err(|e| failed(e.to_string()))?;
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
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::thread;

    use super::*;

    const BODY: &str = "contenuto";

    /// Server HTTP per una sola richiesta: dichiara `length` byte e manda `BODY`
    fn serve(length: usize) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]).unwrap();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{BODY}"
            )
            .unwrap();
        });
        url
    }

    /// Cartella vuota tutta del test
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tools-app-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn matching_file_is_installed_executable() {
        let dir = temp_dir("ok");
        let dest = dir.join("sub/program");
        let mut last = None;
        let sha256 = hex(&Sha256::digest(BODY));
        download(&serve(BODY.len()), &sha256, &dest, &mut |p| last = Some(p)).unwrap();

        assert_eq!(fs::read_to_string(&dest).unwrap(), BODY);
        assert_eq!(dest.metadata().unwrap().permissions().mode() & 0o777, 0o755);
        let done = BODY.len() as u64;
        assert_eq!(
            last,
            Some(Progress {
                done,
                total: Some(done)
            })
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn wrong_hash_leaves_nothing() {
        let dir = temp_dir("hash");
        let result = download(
            &serve(BODY.len()),
            &"0".repeat(64),
            &dir.join("program"),
            &mut |_| {},
        );

        assert!(matches!(result, Err(Error::Checksum { .. })), "{result:?}");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn interrupted_download_leaves_nothing() {
        let dir = temp_dir("interrupted");
        let sha256 = hex(&Sha256::digest(BODY));
        let result = download(
            &serve(BODY.len() + 1),
            &sha256,
            &dir.join("program"),
            &mut |_| {},
        );

        assert!(matches!(result, Err(Error::Download { .. })), "{result:?}");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hex_is_lowercase_and_padded() {
        assert_eq!(hex(&[0x00, 0x0f, 0xab]), "000fab");
    }
}
