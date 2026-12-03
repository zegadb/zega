//! The engine's HTTPS clients negotiate the hybrid post-quantum key exchange
//! X25519MLKEM768 (addiscorp/audit#117). With rustls's ring provider they get
//! X25519 only, and this test fails.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::Arc;

use rustls::NamedGroup;

/// A one-request HTTPS server that offers every group aws-lc-rs has, and
/// returns the key-exchange group the handshake settled on.
fn serve_once(listener: TcpListener) -> std::thread::JoinHandle<NamedGroup> {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(cert.signing_key.serialize_der().into());
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![cert.cert.der().clone()], key)
    .unwrap();
    std::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        let connection = rustls::ServerConnection::new(Arc::new(config)).unwrap();
        let mut stream = rustls::StreamOwned::new(connection, socket);
        let mut request = BufReader::new(&mut stream);
        let mut line = String::new();
        while request.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
            line.clear();
        }
        stream
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok")
            .unwrap();
        stream.flush().unwrap();
        let group = stream.conn.negotiated_key_exchange_group().unwrap().name();
        stream.conn.send_close_notify();
        let _ = stream.flush();
        group
    })
}

#[test]
fn https_client_negotiates_x25519mlkem768() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = serve_once(listener);

    // The production settings; only certificate checking is off, because the
    // server's certificate is a throwaway one.
    let config = ureq::Agent::config_builder()
        .tls_config(zega::https::tls_config().disable_verification(true).build())
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let body = agent
        .get(format!("https://localhost:{port}/"))
        .call()
        .unwrap()
        .body_mut()
        .read_to_string()
        .unwrap();
    assert_eq!(body, "ok");
    assert_eq!(server.join().unwrap(), NamedGroup::X25519MLKEM768);
}

/// A live check against zega.dev with the same provider:
/// `cargo test -p zega --test https_post_quantum -- --ignored`.
#[test]
#[ignore = "network: reaches https://zega.dev"]
fn zega_dev_negotiates_x25519mlkem768() {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = rustls::ClientConfig::builder_with_provider(zega::https::crypto_provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = "zega.dev".try_into().unwrap();
    let mut connection = rustls::ClientConnection::new(Arc::new(config), name).unwrap();
    let mut socket = std::net::TcpStream::connect("zega.dev:443").unwrap();
    let mut stream = rustls::Stream::new(&mut connection, &mut socket);
    stream
        .write_all(b"HEAD / HTTP/1.1\r\nhost: zega.dev\r\nconnection: close\r\n\r\n")
        .unwrap();
    stream.flush().unwrap();
    let group = connection.negotiated_key_exchange_group().unwrap().name();
    println!("zega.dev key exchange: {group:?}");
    assert_eq!(group, NamedGroup::X25519MLKEM768);
}
