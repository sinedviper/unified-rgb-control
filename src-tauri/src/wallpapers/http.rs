use std::{sync::LazyLock, time::Duration};

use serde::de::DeserializeOwned;
use ureq::{
    Agent, Body, Error,
    http::Response,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

const TIMEOUT: Duration = Duration::from_secs(60);

pub static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .https_only(true)
        .tls_config(
            // What Windows itself uses and trusts.
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
});

/// A file of at most `limit` bytes.
pub fn bytes(site: &str, address: &str, limit: usize) -> Result<Vec<u8>, String> {
    AGENT
        .get(address)
        .call()
        .and_then(|mut response| {
            response
                .body_mut()
                .with_config()
                .limit(limit as u64)
                .read_to_vec()
        })
        .map_err(|error| failed(site, &error))
}

/// `site` is for messages.
pub fn json<T: DeserializeOwned>(
    site: &str,
    response: Result<Response<Body>, Error>,
) -> Result<T, String> {
    response
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|error| failed(site, &error))
}

pub fn failed(site: &str, error: &Error) -> String {
    log::warn!("{site}: {error}");
    match error {
        Error::StatusCode(429) => format!("Too many requests to {site}. Wait a minute."),
        Error::StatusCode(code) => format!("{site} answered with error {code}"),
        Error::Json(_) => format!("{site} sent an answer this app does not understand"),
        _ => format!("{site} could not be reached: {error}"),
    }
}
