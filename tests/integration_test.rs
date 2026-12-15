// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `logname` port.

use pretty_assertions::assert_eq;
use sigmaos_logname::{lc_messages_is_en, login_name, quote_locale};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::Command;

fn our_logname(args: &[&[u8]]) -> std::process::Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_logname"));
    c.arg0("logname");
    c.env_clear();
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn gnu_logname(args: &[&[u8]]) -> std::process::Output {
    let mut c = Command::new("logname");
    c.arg0("logname");
    c.env_clear();
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

#[test]
fn login_name_matches_gnu_getlogin() {
    // getlogin(3) is environment-dependent; compare against the
    // reference binary's observable result.
    let gnu = gnu_logname(&[]);
    let ours = our_logname(&[]);
    assert_eq!(gnu.status.code(), ours.status.code());
    assert_eq!(gnu.stdout, ours.stdout);
    // Library view agrees: Some(name) exactly when GNU prints it.
    match login_name() {
        Some(n) => assert_eq!(gnu.stdout, [n, b"\n".to_vec()].concat()),
        None => assert_ne!(gnu.status.code(), Some(0)),
    }
}

#[test]
fn quote_locale_quotes() {
    // Locale style always quotes; exact marks depend on locale.
    let q = quote_locale(b"a b");
    assert!(q.starts_with(&[0x27]) || q.starts_with(&[0xE2])); // ' or ‘
    assert!(q.ends_with(&[0x27]) || q.ends_with(&[0x99])); // ' or ’
}

#[test]
fn lc_messages_detection_runs() {
    let _ = lc_messages_is_en();
}

#[test]
fn gnu_parity_options_and_operands() {
    let cases: Vec<Vec<&[u8]>> = vec![
        vec![],
        vec![b"--help"],
        vec![b"--version"],
        vec![b"--he"],
        vec![b"--v"],
        vec![b"--=x"],
        vec![b"--bogus"],
        vec![b"--bogus=x"],
        vec![b"--help=x"],
        vec![b"-x"],
        vec![b"-h"],
        vec![b"foo"],
        vec![b"foo", b"bar"],
        vec![b"a b"],
        vec![b"-"],
        vec![b"foo", b"--version"],
        vec![b"--", b"foo"],
    ];
    for args in cases {
        let g = gnu_logname(&args);
        let m = our_logname(&args);
        assert_eq!(
            (g.status.code(), g.stdout.clone(), g.stderr.clone()),
            (m.status.code(), m.stdout.clone(), m.stderr.clone()),
            "args: {:?}",
            args.iter()
                .map(|a| String::from_utf8_lossy(a))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn gnu_parity_extra_operand_locales() {
    // extra-operand quoting differs between C and UTF-8 locales.
    for env in [
        &[("LANG", "C")][..],
        &[("LC_ALL", "C")][..],
        &[("LANG", "en_US.UTF-8")][..],
    ] {
        let mut g = Command::new("logname");
        g.arg0("logname").env_clear();
        for (k, v) in env {
            g.env(k, v);
        }
        let g = g.arg(OsStr::from_bytes(b"a b")).output().unwrap();
        let mut m = Command::new(env!("CARGO_BIN_EXE_logname"));
        m.arg0("logname").env_clear();
        for (k, v) in env {
            m.env(k, v);
        }
        let m = m.arg(OsStr::from_bytes(b"a b")).output().unwrap();
        assert_eq!(
            (g.status.code(), g.stdout.clone(), g.stderr.clone()),
            (m.status.code(), m.stdout.clone(), m.stderr.clone()),
            "env: {:?}",
            env
        );
    }
}
