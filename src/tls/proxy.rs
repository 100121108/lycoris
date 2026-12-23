use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use super::record::{TlsRecord, APP_DATA};
use crate::log::{self, LogCategory};
use crate::rules::{self, ActiveRule};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

type LogSender = Sender<(LogCategory, String)>;

pub fn spawn(local_ip: String, active_rule: ActiveRule, tx: LogSender) {
    thread::spawn(move || run(local_ip, active_rule, tx));
}

fn run(local_ip: String, active_rule: ActiveRule, tx: LogSender) {
    let bind_addr = format!("{local_ip}:443");

    let listener = match TcpListener::bind(&bind_addr) {
        Ok(listener) => listener,
        Err(err) => {
            let _ = tx.send((
                LogCategory::System,
                format!("tls: failed to bind {bind_addr}: {err}"),
            ));
            return;
        }
    };

    let _ = tx.send((
        LogCategory::System,
        format!("tls: listening on {bind_addr}"),
    ));

    for incoming in listener.incoming() {
        let Ok(stream) = incoming else { continue };
        let Ok(peer) = stream.peer_addr() else {
            continue;
        };
        let active_rule = active_rule.clone();
        let tx = tx.clone();

        thread::spawn(move || handle_connection(stream, peer, active_rule, tx));
    }
}

fn handle_connection(mut client: TcpStream, peer: SocketAddr, active_rule: ActiveRule, tx: LogSender) {
    let _ = client.set_read_timeout(Some(HANDSHAKE_TIMEOUT));

    let Ok(hello) = TlsRecord::read(&mut client) else {
        return;
    };

    let Some(sni) = hello.sni() else {
        return;
    };

    let sni_display = log::truncate_host(&sni);

    let Some(rule_index) = rules::find_rule_index(&sni) else {
        let _ = tx.send((
            LogCategory::TlsConnection,
            format!("tls: ignoring {sni_display} from {}", peer.ip()),
        ));
        return;
    };

    let _ = tx.send((
        LogCategory::TlsConnection,
        format!("tls: connection sni={sni_display} from {}", peer.ip()),
    ));

    let Some(target) = resolve(&sni) else {
        let _ = tx.send((
            LogCategory::System,
            format!("tls: could not resolve {sni_display}"),
        ));
        return;
    };

    let server = match TcpStream::connect_timeout(&target, CONNECT_TIMEOUT) {
        Ok(stream) => stream,
        Err(err) => {
            let _ = tx.send((
                LogCategory::System,
                format!("tls: connect to {target} failed: {err}"),
            ));
            return;
        }
    };

    let Ok(mut server_writer) = server.try_clone() else {
        return;
    };

    if server_writer.write_all(&hello.raw).is_err() {
        return;
    }

    let Ok(mut client_reader) = client.try_clone() else {
        return;
    };
    let mut client_writer = client;
    let mut server_reader = server;

    let outbound_sni = sni_display.clone();
    let outbound_tx = tx.clone();

    let outbound = thread::spawn(move || {
        relay(
            &mut client_reader,
            &mut server_writer,
            &outbound_sni,
            "outbound",
            &outbound_tx,
            None,
        );
    });

    relay(
        &mut server_reader,
        &mut client_writer,
        &sni_display,
        "inbound",
        &tx,
        Some((rule_index, &active_rule)),
    );
    let _ = outbound.join();
}

fn relay<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    sni: &str,
    direction: &str,
    tx: &LogSender,
    filter: Option<(usize, &ActiveRule)>,
) {
    loop {
        let Ok(rec) = TlsRecord::read(reader) else {
            return;
        };

        if rec.ctype == APP_DATA {
            let blocked = filter.is_some_and(|(rule_index, active_rule)| {
                rules::is_active(active_rule, rule_index)
                    && rules::rule_at(rule_index).is_some_and(|rule| rule.blocks_length(rec.length))
            });

            if blocked {
                let _ = tx.send((
                    LogCategory::TlsAppData,
                    format!("tls: {direction} appdata len={} sni={sni} dropped", rec.length),
                ));
                continue;
            }

            let _ = tx.send((
                LogCategory::TlsAppData,
                format!("tls: {direction} appdata len={} sni={sni}", rec.length),
            ));
        }

        if writer.write_all(&rec.raw).is_err() {
            return;
        }
    }
}

fn resolve(host: &str) -> Option<SocketAddr> {
    let mut addrs: Vec<SocketAddr> = (host, 443).to_socket_addrs().ok()?.collect();
    addrs.sort_by_key(|addr| !addr.is_ipv4());
    addrs.into_iter().next()
}
