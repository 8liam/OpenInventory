//! `openinventory healthcheck`, which a script can wait with.

use std::io::{self, BufRead, BufReader, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpStream, ToSocketAddrs};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(4);
const HEALTHY_STATUS: &str = "200";

#[derive(Debug, thiserror::Error)]
pub(crate) enum Unhealthy {
    #[error("the server did not answer: {0}")]
    NoAnswer(#[from] io::Error),
    #[error("the server answered {0:?}")]
    Status(String),
}

/// Where a server listening on `host` can be reached from this machine.
fn reachable(host: &str) -> String {
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) if ip.is_unspecified() => Ipv4Addr::LOCALHOST.to_string(),
        Ok(IpAddr::V6(ip)) if ip.is_unspecified() => Ipv6Addr::LOCALHOST.to_string(),
        _ => host.to_owned(),
    }
}

/// Asks the server on this machine for its health.
pub(crate) fn check(host: &str, port: u16) -> Result<(), Unhealthy> {
    let address = (reachable(host).as_str(), port)
        .to_socket_addrs()?
        .next()
        .ok_or(io::ErrorKind::AddrNotAvailable)
        .map_err(io::Error::from)?;
    let mut stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(b"GET /healthz HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n")?;
    let mut status = String::new();
    BufReader::new(stream).read_line(&mut status)?;
    if status.split_whitespace().nth(1) == Some(HEALTHY_STATUS) {
        Ok(())
    } else {
        Err(Unhealthy::Status(status.trim_end().to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    fn check_against(answer: &'static str) -> Result<(), Unhealthy> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 512];
            let length = stream.read(&mut request).unwrap();
            assert!(request[..length].starts_with(b"GET /healthz "));
            stream.write_all(answer.as_bytes()).unwrap();
        });
        // A server that listens on every address is asked on this machine.
        let checked = check("0.0.0.0", port);
        server.join().unwrap();
        checked
    }

    #[test]
    fn only_a_200_is_healthy() {
        assert!(check_against("HTTP/1.1 200 OK\r\n\r\nok").is_ok());
        assert!(check_against("HTTP/1.1 503 Service Unavailable\r\n\r\n").is_err());
        assert!(check_against("").is_err());
    }
}
