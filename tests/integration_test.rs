use sigmaos_logname::{logname, utmp_users};

#[test]
fn utmp_parse_is_sane() {
    // Either parses records or returns empty; never panics.
    let _ = utmp_users();
}

#[test]
fn logname_returns_name_or_err() {
    if let Ok(n) = logname() {
        assert!(!n.is_empty());
    } // Err is acceptable in non-login contexts
}
