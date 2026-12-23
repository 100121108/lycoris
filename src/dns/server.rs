use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, SystemTime};

use super::message::{build_redirect_reply, parse_question};
use crate::log::LogCategory;
use crate::rules::{self, ActiveRule};

const BUF_SIZE: usize = 4096;

pub enum DnsEvent {
    Log(LogCategory, String),
    Query { client_ip: String, seen_at: SystemTime },
}

pub fn spawn(local_ip: String, upstream: String, active_rule: ActiveRule, tx: Sender<DnsEvent>) {
    thread::spawn(move || run(local_ip, upstream, active_rule, tx));
}

fn run(local_ip: String, upstream: String, active_rule: ActiveRule, tx: Sender<DnsEvent>) {
    let bind_addr = format!("{local_ip}:53");
    let self_ip: Option<Ipv4Addr> = local_ip.parse().ok();

    let socket = match UdpSocket::bind(&bind_addr) {
        Ok(socket) => socket,
        Err(err) => {
            let _ = tx.send(DnsEvent::Log(
                LogCategory::System,
                format!("dns: failed to bind {bind_addr}: {err}"),
            ));
            return;
        }
    };

    let _ = tx.send(DnsEvent::Log(
        LogCategory::System,
        format!("dns: listening on {bind_addr}"),
    ));

    let mut buf = [0u8; BUF_SIZE];

    loop {
        let (len, client_addr) = match socket.recv_from(&mut buf) {
            Ok(result) => result,
            Err(err) => {
                let _ = tx.send(DnsEvent::Log(
                    LogCategory::System,
                    format!("dns: recv error: {err}"),
                ));
                continue;
            }
        };

        let query = buf[..len].to_vec();
        let question = parse_question(&query);
        let matched_index = question.as_ref().and_then(|q| rules::find_rule_index(&q.name));

        let mut redirect = None;
        if let (Some(q), Some(self_ip), Some(index)) = (&question, self_ip, matched_index) {
            if q.qtype == 1 {
                let blocking = if rules::is_active(&active_rule, index) {
                    "on"
                } else {
                    "off"
                };
                let _ = tx.send(DnsEvent::Log(
                    LogCategory::DnsRedirect,
                    format!(
                        "dns: redirected {} to {self_ip} (blocking {blocking})",
                        crate::log::truncate_host(&q.name)
                    ),
                ));
                redirect = Some(build_redirect_reply(&query, q.end, self_ip));
            }
        }

        if let Some(reply) = redirect {
            let _ = socket.send_to(&reply, client_addr);
            continue;
        }

        let name = question
            .as_ref()
            .map(|q| q.name.clone())
            .unwrap_or_else(|| "?".to_string());

        let _ = tx.send(DnsEvent::Log(
            LogCategory::DnsQuery,
            format!(
                "dns: query {} from {}",
                crate::log::truncate_host(&name),
                client_addr.ip()
            ),
        ));
        let _ = tx.send(DnsEvent::Query {
            client_ip: client_addr.ip().to_string(),
            seen_at: SystemTime::now(),
        });

        if let Ok(reply_socket) = socket.try_clone() {
            let upstream = upstream.clone();
            let tx = tx.clone();

            thread::spawn(move || forward(reply_socket, client_addr, query, upstream, tx));
        }
    }
}

fn forward(
    local_socket: UdpSocket,
    client_addr: SocketAddr,
    query: Vec<u8>,
    upstream: String,
    tx: Sender<DnsEvent>,
) {
    let upstream_socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(err) => {
            let _ = tx.send(DnsEvent::Log(
                LogCategory::System,
                format!("dns: upstream bind error: {err}"),
            ));
            return;
        }
    };

    let upstream_addr = format!("{upstream}:53");

    if upstream_socket.connect(&upstream_addr).is_err() {
        let _ = tx.send(DnsEvent::Log(
            LogCategory::System,
            format!("dns: cannot reach upstream {upstream_addr}"),
        ));
        return;
    }

    let _ = upstream_socket.set_read_timeout(Some(Duration::from_secs(3)));

    if upstream_socket.send(&query).is_err() {
        let _ = tx.send(DnsEvent::Log(
            LogCategory::System,
            "dns: failed to forward query upstream".to_string(),
        ));
        return;
    }

    let mut response = [0u8; BUF_SIZE];

    match upstream_socket.recv(&mut response) {
        Ok(len) => {
            let _ = local_socket.send_to(&response[..len], client_addr);
        }
        Err(err) => {
            let _ = tx.send(DnsEvent::Log(
                LogCategory::System,
                format!("dns: upstream timeout: {err}"),
            ));
        }
    }
}
