use sigmaos_logname::{logname, utmp_users};

#[test]
fn utmp_parse_is_sane() {
    // Either parses records or returns empty; never panics.
    let _ = utmp_users();
}

#[test]
fn logname_returns_name_or_err() {
    match logname() {
        Ok(n) => assert!(!n.is_empty()),
        Err(_) => {} // acceptable in non-login contexts
    }
}
