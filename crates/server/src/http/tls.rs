use std::sync::Arc;

use rustls::{ClientConfig, RootCertStore, crypto::ring};

/// TLS that trusts Mozilla's root certificates on every platform, like Node.
#[expect(
    deprecated,
    reason = "deprecated only for lacking post-quantum key exchange; aws-lc-rs would add a much heavier C build"
)]
pub(super) fn client_config() -> Result<ClientConfig, rustls::Error> {
    let roots = RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    Ok(
        ClientConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )
}
