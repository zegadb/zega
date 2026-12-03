//! TLS settings for every HTTPS client zega links: the engine's HTTP loads and
//! `zega-server cloud`.
//!
//! rustls runs on the aws-lc-rs provider, never ring: aws-lc-rs offers the
//! hybrid post-quantum key exchange X25519MLKEM768 first (falling back to
//! X25519 for servers without it), where ring offers X25519 only, so recorded
//! traffic could be decrypted once a quantum computer breaks X25519
//! (addiscorp/audit#117). The provider is set here rather than installed as a
//! process default, so a program that links zega as a library gets it too.

use std::sync::Arc;

/// The rustls crypto provider every zega HTTPS client uses.
pub fn crypto_provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

/// ureq's TLS settings with [`crypto_provider`]; callers add only what
/// differs (a test's own roots, for example) before `build()`.
pub fn tls_config() -> ureq::tls::TlsConfigBuilder {
    ureq::tls::TlsConfig::builder().unversioned_rustls_crypto_provider(crypto_provider())
}
