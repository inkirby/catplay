mod settings;
use rustls::{ServerConfig, ServerConnection, StreamOwned, pki_types::pem::PemObject};
use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    process::Command,
    sync::Arc,
    time::Duration,
};
const HOST: &str = "192.168.50.2:8443";
const ORIGIN: &str = "https://192.168.50.2:8443";
const PAGE: &str = include_str!("index.html");

fn respond(mut w: impl Write, status: &str, kind: &str, data: &[u8]) -> io::Result<()> {
    write!(
        w,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n",
        data.len()
    )?;
    w.write_all(data)?;
    w.flush()
}
fn handle(mut stream: impl Read + Write, dir: &Path) -> io::Result<bool> {
    let mut buf = [0; 8192];
    let mut n = 0;
    loop {
        let count = stream.read(&mut buf[n..])?;
        if count == 0 {
            return Ok(false);
        }
        n += count;
        if buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let mut headers = [httparse::EMPTY_HEADER; 48];
    let mut r = httparse::Request::new(&mut headers);
    if !matches!(r.parse(&buf[..n]), Ok(httparse::Status::Complete(_))) {
        return Ok(false);
    }
    let header = |name: &str| {
        r.headers
            .iter()
            .find(|h| h.name.eq_ignore_ascii_case(name))
            .map(|h| h.value)
            .unwrap_or_default()
    };
    if header("host") != HOST.as_bytes() {
        return Ok(false);
    }
    let path = r.path.unwrap_or_default();
    if r.method == Some("GET") && path == "/" {
        respond(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            PAGE.as_bytes(),
        )?;
        return Ok(false);
    }
    if r.method != Some("POST")
        || header("origin") != ORIGIN.as_bytes()
        || header("x-web-config") != b"1"
    {
        respond(stream, "403 Forbidden", "text/plain", b"Access denied")?;
        return Ok(false);
    }
    let mut reboot = false;
    let result: io::Result<Vec<u8>> = (|| match path {
        "/status" => {
            let s = settings::read(dir)?;
            let fields = settings::current(&s).ok_or(io::ErrorKind::InvalidData)?;
            Ok(fields.join(",").into_bytes())
        }
        "/save" | "/reboot" => {
            if path == "/save" {
                let value = std::str::from_utf8(header("x-settings")).unwrap_or("");
                let fields: Vec<_> = value.split(',').collect();
                settings::save(
                    dir,
                    fields.try_into().map_err(|_| io::ErrorKind::InvalidInput)?,
                )?;
            }
            reboot = true;
            Ok(b"Reboot requested".to_vec())
        }
        _ => Err(io::ErrorKind::InvalidInput.into()),
    })();
    match result {
        Ok(data) => respond(stream, "200 OK", "text/plain", &data)?,
        Err(_) => respond(stream, "400 Bad Request", "text/plain", b"Operation failed")?,
    }
    Ok(reboot)
}
fn serve(socket: TcpStream, tls: Arc<ServerConfig>) -> Result<(), Box<dyn std::error::Error>> {
    let timeout = Some(Duration::from_secs(4));
    socket.set_read_timeout(timeout)?;
    socket.set_write_timeout(timeout)?;
    let mut stream = StreamOwned::new(ServerConnection::new(tls)?, socket);
    let reboot = handle(&mut stream, Path::new("."))?;
    stream.conn.send_close_notify();
    let _ = stream.flush();
    if reboot {
        std::thread::sleep(Duration::from_secs(1));
        if Command::new("/bin/sync").status()?.success() {
            Command::new("/sbin/reboot").status()?;
        }
    }
    Ok(())
}
const IDENTITY: &str = "aurora-tls.pem";

fn tls_config(dir: &Path) -> Result<ServerConfig, Box<dyn std::error::Error>> {
    let crt = dir.join("web.crt");
    let key = dir.join("web.pem");
    let bundle = dir.join(IDENTITY);
    let regular = |path: &Path| -> io::Result<bool> {
        match path.symlink_metadata() {
            Ok(meta) if meta.is_file() => Ok(true),
            Ok(_) => Err(io::ErrorKind::InvalidData.into()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    };
    let (cert_path, key_path) = match (regular(&crt)?, regular(&key)?) {
        (true, true) => (crt, key),
        (false, false) => {
            if !regular(&bundle)? {
                // Publish both PEM blocks together so power loss cannot split the pair.
                let identity = rcgen::generate_simple_self_signed(vec!["192.168.50.2".to_owned()])?;
                let pem = identity.cert.pem() + &identity.signing_key.serialize_pem();
                settings::replace(dir, IDENTITY, &pem)?;
            }
            (bundle.clone(), bundle)
        }
        _ => return Err("Incomplete device TLS identity".into()),
    };
    Ok(
        ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(
                vec![rustls::pki_types::CertificateDer::from_pem_file(cert_path)?],
                rustls::pki_types::PrivateKeyDer::from_pem_file(key_path)?,
            )?,
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    std::env::set_current_dir("/persist")?;
    let config = tls_config(Path::new("."))?;
    let tls = Arc::new(config);
    loop {
        if let Ok(listener) = TcpListener::bind(HOST) {
            for socket in listener.incoming().flatten() {
                let _ = serve(socket, tls.clone());
            }
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn first_boot_reuses_private_identity_and_respects_manual_credentials() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("aurora-tls-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let bundle = root.join(IDENTITY);
        tls_config(&root).unwrap();
        assert_eq!(
            bundle.metadata().unwrap().permissions().mode() & 0o777,
            0o600
        );
        let first = fs::read(&bundle).unwrap();
        tls_config(&root).unwrap();
        assert!(fs::read(&bundle).unwrap() == first);
        let other = root.join("other");
        fs::create_dir(&other).unwrap();
        tls_config(&other).unwrap();
        assert!(fs::read(other.join(IDENTITY)).unwrap() != first);
        fs::write(&bundle, b"broken").unwrap();
        assert!(tls_config(&root).is_err());
        assert_eq!(fs::read(&bundle).unwrap(), b"broken");
        fs::remove_file(&bundle).unwrap();
        let manual = rcgen::generate_simple_self_signed(vec!["192.168.50.2".into()]).unwrap();
        let cert = manual.cert.pem();
        fs::write(root.join("web.crt"), &cert).unwrap();
        assert!(tls_config(&root).is_err());
        fs::write(root.join("web.pem"), manual.signing_key.serialize_pem()).unwrap();
        tls_config(&root).unwrap();
        assert!(!bundle.exists());
        assert_eq!(fs::read_to_string(root.join("web.crt")).unwrap(), cert);
        fs::remove_dir_all(root).unwrap();
    }
    struct Mock(io::Cursor<Vec<u8>>, Vec<u8>);
    impl Read for Mock {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Write for Mock {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.1.write(b)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn access() {
        for (method, origin, marker, allowed) in [
            ("GET", ORIGIN, "1", false),
            ("POST", "null", "1", false),
            ("POST", ORIGIN, "", false),
            ("POST", ORIGIN, "1", true),
        ] {
            let req = format!(
                "{method} /reboot HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {origin}\r\nX-Web-Config: {marker}\r\n\r\n"
            );
            let mut mock = Mock(io::Cursor::new(req.into_bytes()), vec![]);
            assert_eq!(handle(&mut mock, Path::new(".")).unwrap(), allowed);
            assert!(mock.1.starts_with(if allowed {
                b"HTTP/1.1 200"
            } else {
                b"HTTP/1.1 403"
            }));
        }
    }

    #[test]
    fn restricted_routes_and_values() {
        let dir = std::env::temp_dir().join(format!("aurora-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let send = |path: &str, settings: &str| {
            let req = format!(
                "POST /{path} HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\nX-Web-Config: 1\r\nX-Settings: {settings}\r\n\r\n"
            );
            let mut mock = Mock(io::Cursor::new(req.into_bytes()), vec![]);
            let reboot = handle(&mut mock, &dir).unwrap();
            (reboot, String::from_utf8(mock.1).unwrap())
        };
        for path in [
            "diag",
            "log",
            "usb-reconnect",
            "reconnect",
            "dim-keyframe",
            "save",
        ] {
            let (reboot, resp) = send(path, "121,48");
            assert!(!reboot && resp.starts_with("HTTP/1.1 400"));
        }
        assert!(send("status", "").1.ends_with("0,default"));
        assert!(send("save", "20,149").0);
        assert!(send("status", "").1.ends_with("20,149"));
        fs::remove_dir_all(dir).unwrap();
    }
}
