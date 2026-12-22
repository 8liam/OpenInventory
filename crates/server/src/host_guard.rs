//! Refuses requests addressed to names this server does not go by.

use std::net::IpAddr;

use url::Url;

use crate::config::DEFAULT_ALLOWED_HOSTS;

/// The lowercase hostname of a Host header (port stripped, IPv6 brackets removed), or `None` if
/// malformed.
fn hostname_of(host_header: &str) -> Option<String> {
    let url = Url::parse(&format!("http://{host_header}")).ok()?;
    let host = url.host_str()?;
    let bare = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host);
    Some(bare.to_lowercase())
}

fn matches(hostname: &str, entry: &str) -> bool {
    match entry.strip_prefix('.') {
        Some(domain) => hostname.ends_with(entry) || hostname == domain,
        None => hostname == entry,
    }
}

/// A name with no dot is resolved by the local network (hosts file, search domain, Docker DNS),
/// never public DNS.
fn is_single_label(hostname: &str) -> bool {
    !hostname.contains('.')
}

/// Whether a request's Host header names this server. Without it, a web page can DNS-rebind its
/// own domain to the server's address and become same-origin with it, defeating the Origin check.
/// IP literals and single-label names can't be rebound from the internet, so they always pass.
pub fn is_allowed_host(host_header: Option<&str>, extra_allowed: &[String]) -> bool {
    let Some(hostname) = host_header
        .filter(|header| !header.is_empty())
        .and_then(hostname_of)
    else {
        return false;
    };
    if hostname.parse::<IpAddr>().is_ok() || is_single_label(&hostname) {
        return true;
    }
    let extra = extra_allowed.iter().map(String::as_str);
    DEFAULT_ALLOWED_HOSTS
        .into_iter()
        .chain(extra)
        .any(|entry| matches(&hostname, entry))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(host: &str, extra: &[&str]) -> bool {
        let extra: Vec<String> = extra.iter().map(|&entry| entry.to_owned()).collect();
        is_allowed_host(Some(host), &extra)
    }

    #[test]
    fn accepts_loopback_names_ip_literals_and_magicdns_names() {
        for host in [
            "localhost:4174",
            "LOCALHOST",
            "127.0.0.1:3000",
            "192.168.1.5:3000",
            "[::1]:3000",
            "box.tail1234.ts.net:5173",
            "app.localhost",
        ] {
            assert!(allowed(host, &[]), "{host}");
        }
    }

    #[test]
    fn accepts_names_that_never_resolve_through_public_dns() {
        for host in [
            "nas:3000",
            "openinventory:3000",
            "raspberrypi.local:3000",
            "router.home.arpa",
            "host.docker.internal:3000",
        ] {
            assert!(allowed(host, &[]), "{host}");
        }
    }

    #[test]
    fn rejects_names_an_attacker_could_rebind() {
        for host in [
            "evil.example.com",
            "evil.example.com:4174",
            "localhost.evil.com",
            "evilts.net",
            "ts.net.evil.com",
            "nas.local.evil.com",
            "evil-internal.com",
            "nas.lan",
            "evil.",
            "",
            "bad host",
        ] {
            assert!(!allowed(host, &[]), "{host}");
        }
        assert!(!is_allowed_host(None, &[]));
    }

    #[test]
    fn honours_the_configured_extras_exact_and_suffix() {
        assert!(!allowed("nas.lan:3000", &[]));
        assert!(allowed("nas.lan:3000", &["nas.lan"]));
        assert!(allowed("inv.home.example", &[".home.example"]));
        assert!(!allowed("evil-home.example", &[".home.example"]));
    }
}
