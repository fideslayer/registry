//! Throwaway RSA key that signs only the test GitHub App JWT. It guards no real resource.
//! It is generated in the test process, so no private key is tracked in the repository.
use std::sync::OnceLock;

use aws_lc_rs::{
    encoding::AsDer,
    rsa::{KeyPair, KeySize},
};

/// Returns the PEM PKCS#8 test key, generated on first use in this process.
pub(super) fn test_app_key() -> &'static str {
    static KEY: OnceLock<String> = OnceLock::new();
    KEY.get_or_init(|| {
        let der = KeyPair::generate(KeySize::Rsa2048)
            .and_then(|pair| pair.as_der())
            .expect("generate the throwaway test App key");
        pem::encode(&pem::Pem::new("PRIVATE KEY", der.as_ref()))
    })
}
