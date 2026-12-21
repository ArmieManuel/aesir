use super::*;

const BIN: &str = if cfg!(windows) { "herdr.exe" } else { "herdr" };

#[test]
fn locate_finds_bundled() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join(BIN);
    std::fs::write(&p, b"").unwrap();
    assert_eq!(locate_bundled_herdr(d.path(), None), Some(p));
}

#[test]
fn locate_override_wins() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join(BIN), b"").unwrap();
    let o = d.path().join("custom");
    std::fs::write(&o, b"").unwrap();
    assert_eq!(locate_bundled_herdr(d.path(), Some(o.as_os_str())), Some(o));
}

#[test]
fn locate_override_missing_falls_back() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join(BIN);
    std::fs::write(&p, b"").unwrap();
    let missing = d.path().join("nope");
    assert_eq!(
        locate_bundled_herdr(d.path(), Some(missing.as_os_str())),
        Some(p)
    );
}

#[test]
fn locate_none() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(locate_bundled_herdr(d.path(), None), None);
}

#[test]
fn locate_ignores_path() {
    let exe_dir = tempfile::tempdir().unwrap();
    let path_dir = tempfile::tempdir().unwrap();
    std::fs::write(path_dir.path().join(BIN), b"").unwrap();
    let old = std::env::var_os("PATH");
    std::env::set_var("PATH", path_dir.path());
    let got = locate_bundled_herdr(exe_dir.path(), None);
    match old {
        Some(v) => std::env::set_var("PATH", v),
        None => std::env::remove_var("PATH"),
    }
    assert_eq!(got, None);
}
