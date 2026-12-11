//! logname — print the login name of the current user.
#![forbid(unsafe_code)]

use std::fs;
use std::io;

const UTMP_PATHS: &[&str] = &["/var/run/utmp", "/run/utmp"];
const UTMP_SIZE: usize = 384;
const USER_PROCESS: i16 = 7;

fn cstr(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// Parse utmp USER_PROCESS records: (ut_line, ut_user).
pub fn utmp_users() -> Vec<(String, String)> {
    for p in UTMP_PATHS {
        if let Ok(data) = fs::read(p) {
            let mut out = Vec::new();
            for rec in data.chunks_exact(UTMP_SIZE) {
                let ut_type = i16::from_ne_bytes([rec[0], rec[1]]);
                if ut_type != USER_PROCESS {
                    continue;
                }
                let line = cstr(&rec[8..40]);
                let user = cstr(&rec[44..76]);
                if !user.is_empty() {
                    out.push((line, user));
                }
            }
            return out;
        }
    }
    Vec::new()
}

/// Determine the login name.
/// Prefers the utmp entry whose line matches stdin's tty; otherwise the
/// first USER_PROCESS entry; otherwise the LOGNAME/USER environment.
pub fn login_name() -> Option<String> {
    let users = utmp_users();
    if !users.is_empty() {
        if let Ok(t) = fs::read_link("/proc/self/fd/0") {
            let t = t.to_string_lossy();
            if let Some(name) = t.strip_prefix("/dev/") {
                for (line, user) in &users {
                    if line == name {
                        return Some(user.clone());
                    }
                }
            }
        }
        return Some(users[0].1.clone());
    }
    std::env::var("LOGNAME")
        .ok()
        .or_else(|| std::env::var("USER").ok())
        .filter(|s| !s.is_empty())
}

/// Core operation returning Result for library consumers.
pub fn logname() -> io::Result<String> {
    login_name().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no login name"))
}
