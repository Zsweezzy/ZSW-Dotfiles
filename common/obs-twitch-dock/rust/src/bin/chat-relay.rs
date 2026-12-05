//! Read-only Twitch chat relay for the OBS dock.
//!
//! Prints one message per line as "<color>\t<name>\t<text>" and reconnects on
//! its own. Port of the old chat-relay.py: Qt's socket stack never completes a
//! connect on this machine, so the dock pipes this in instead.

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

const HOST: &str = "irc.chat.twitch.tv";
const PORT: u16 = 6697;

fn clean(value: &str) -> String {
    value
        .replace("\\s", " ")
        .replace(['\t', '\r', '\n'], " ")
}

/// Twitch escapes spaces in tag values as `\s`; the dock wants plain text.
fn parse(line: &str) -> Option<(String, String, String)> {
    let mut color = "#9147FF".to_string();
    let mut name = String::new();
    let mut rest = line;

    if let Some(tags) = rest.strip_prefix('@') {
        let (tags, after) = tags.split_once(' ').unwrap_or((tags, ""));
        rest = after;
        for tag in tags.split(';') {
            let (key, value) = tag.split_once('=').unwrap_or((tag, ""));
            match key {
                "color" if !value.is_empty() => color = value.to_string(),
                "display-name" if !value.is_empty() => name = clean(value),
                _ => {}
            }
        }
    }

    let (prefix, body) = rest.split_once(" PRIVMSG ")?;
    let text = body.split_once(':').map_or("", |(_, text)| text);
    if name.is_empty() {
        let bare = prefix.trim_start_matches(':');
        name = bare.split_once('!').map_or(bare, |(name, _)| name).to_string();
    }
    Some((color, clean(&name), clean(text)))
}

fn run(channel: &str) -> io::Result<()> {
    let address = (HOST, PORT)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no address"))?;
    let tcp = TcpStream::connect_timeout(&address, Duration::from_secs(20))?;

    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // Only rustls' ring provider is compiled in, so the default lookup is unambiguous.
    let config = ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server = ServerName::try_from(HOST.to_string())
        .map_err(|error| io::Error::other(format!("invalid host: {error:?}")))?;
    let connection = ClientConnection::new(Arc::new(config), server)
        .map_err(|error| io::Error::other(error.to_string()))?;
    let mut tls = StreamOwned::new(connection, tcp);
    // Twitch pings every few minutes; a shorter timeout would reconnect on a
    // quiet channel for no reason.
    tls.sock.set_read_timeout(Some(Duration::from_secs(600)))?;

    let nick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        % 100_000;
    write!(
        tls,
        "NICK justinfan{nick}\r\nCAP REQ :twitch.tv/tags twitch.tv/commands\r\nJOIN #{channel}\r\n"
    )?;
    tls.flush()?;
    println!("status\t\tconnected to #{channel}");

    let mut buffer = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let read = tls.read(&mut chunk)?;
        if read == 0 {
            return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "closed"));
        }
        buffer.extend_from_slice(&chunk[..read]);
        while let Some(end) = buffer.iter().position(|&byte| byte == b'\n') {
            let line = String::from_utf8_lossy(&buffer[..end]).trim().to_string();
            buffer.drain(..=end);

            if line.starts_with("PING") {
                tls.write_all(b"PONG")?;
                tls.write_all(line[4..].as_bytes())?;
                tls.write_all(b"\r\n")?;
                tls.flush()?;
                continue;
            }
            if line.ends_with(" RECONNECT") {
                return Err(io::Error::other("reconnect requested"));
            }
            if let Some((color, name, text)) = parse(&line) {
                println!("{color}\t{name}\t{text}");
            }
        }
    }
}

fn main() {
    let channel = std::env::args().nth(1).unwrap_or_else(|| "zsweezzy".into());
    loop {
        if let Err(error) = run(&channel) {
            println!("status\t\t{}", clean(&error.to_string()));
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tags_name_and_text() {
        let line = "@color=#FF0000;display-name=Cool\\sUser :cool!cool@cool.tmi.twitch.tv \
                    PRIVMSG #zsweezzy :hello\rworld";
        assert_eq!(
            parse(line),
            Some(("#FF0000".into(), "Cool User".into(), "hello world".into()))
        );
    }

    #[test]
    fn falls_back_to_the_login_and_ignores_non_chat_lines() {
        assert_eq!(
            parse(":someone!someone@someone.tmi.twitch.tv PRIVMSG #chan :hi"),
            Some(("#9147FF".into(), "someone".into(), "hi".into()))
        );
        assert_eq!(parse(":tmi.twitch.tv 001 justinfan1 :Welcome"), None);
    }

    #[test]
    fn cleans_every_separator_the_dock_splits_on() {
        assert_eq!(clean("a\\sb\tc\rd\ne"), "a b c d e");
    }
}
