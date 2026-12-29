use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

const KEYS: [&str; 2] = ["g_iphone_start_delay", "wifi_channel"];
fn valid([delay, ch]: [&str; 2]) -> bool {
    !delay.is_empty()
        && delay.len() <= 3
        && delay.bytes().all(|b| b.is_ascii_digit())
        && delay.parse::<u8>().is_ok_and(|n| n <= 120)
        && matches!(ch, "default" | "36" | "48" | "149" | "161")
}
fn field(line: &str) -> Option<(usize, &str)> {
    let (key, value) = line.split_once('=')?;
    Some((KEYS.iter().position(|k| *k == key.trim())?, value.trim()))
}
pub fn current(text: &str) -> Option<[&str; 2]> {
    let mut values = ["0", "default"];
    for line in text.lines() {
        if let Some((i, v)) = field(line)
            && !v.is_empty()
        {
            values[i] = v;
        }
    }
    (text.len() < 4096 && valid(values)).then_some(values)
}
fn edited(old: &str, values: [&str; 2]) -> io::Result<String> {
    if current(old).is_none() || !valid(values) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut next = String::new();
    for line in old.split_inclusive('\n') {
        if field(line).is_none() {
            next.push_str(line)
        }
    }
    if !next.is_empty() && !next.ends_with('\n') {
        next.push('\n')
    }
    for (k, v) in KEYS.into_iter().zip(values) {
        if v != "default" {
            next.push_str(&format!("{k}={v}\n"))
        }
    }
    if next.len() >= 4096 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(next)
}
pub fn read(dir: &Path) -> io::Result<String> {
    let p = dir.join("config.txt");
    match fs::symlink_metadata(&p) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Ok(m) if m.is_file() && m.len() < 4096 => fs::read_to_string(p),
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}
pub(super) fn replace(dir: &Path, name: &str, data: &str) -> io::Result<()> {
    let tmp = dir.join(format!(".{name}.{}", std::process::id()));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| {
        f.write_all(data.as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, dir.join(name))?;
        File::open(dir)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
pub fn save(dir: &Path, values: [&str; 2]) -> io::Result<()> {
    let old = read(dir)?;
    let next = edited(&old, values)?;
    if next != old {
        replace(dir, "config.web-backup", &old)?;
        replace(dir, "config.txt", &next)?;
        if read(dir)? != next {
            return Err(io::Error::other("verify"));
        }
    }
    Ok(())
}

#[test]
fn preserve_other_keys_and_enforce_limits() {
    let old = "# keep\nextra=42\nwifi_channel=48\ng_iphone_start_delay=9\n";
    let next = edited(old, ["120", "default"]).unwrap();
    assert_eq!(next, "# keep\nextra=42\ng_iphone_start_delay=120\n");
    assert_eq!(current(&next), Some(["120", "default"]));
    for ch in ["36", "48", "149", "161"] {
        assert!(valid(["0", ch]));
    }
    for bad in [["121", "48"], ["-1", "36"], ["5", "165"], ["4", "149\nx=1"]] {
        assert!(edited(old, bad).is_err());
    }
    assert!(edited(&"x".repeat(4095), ["1", "48"]).is_err());
    assert!(edited("wifi_channel=165", ["1", "48"]).is_err());
}
