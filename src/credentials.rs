/*
 * Copyright 2025-present Coinbase Global, Inc.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *  http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! Credential loading and HMAC-SHA256 request signing for Coinbase Prime APIs.

use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use core_rs::error::{HttpError, HttpResult};
use core_rs::http_request::HttpRequest;
use core_rs::interceptor::PreRequestInterceptor;
use dotenvy::dotenv;
use hmac::{Hmac, KeyInit, Mac};
use secrecy::ExposeSecret;
pub use secrecy::SecretString;
use serde::Deserialize;
use sha2::Sha256;

use crate::constants::{
    CB_ACCESS_KEY_HEADER, CB_ACCESS_PHRASE_HEADER, CB_ACCESS_SIGNATURE_HEADER,
    CB_ACCESS_TIMESTAMP_HEADER,
};
use crate::error::PrimeError;

const PRIME_CREDENTIALS_ENV: &str = "PRIME_CREDENTIALS";

/// API credentials deserialized from the `PRIME_CREDENTIALS` JSON environment variable.
#[derive(Debug, Deserialize)]
pub struct Credentials {
    #[serde(rename = "AccessKey")]
    access_key: SecretString,
    #[serde(rename = "SecretKey")]
    secret_key: SecretString,
    #[serde(rename = "Passphrase")]
    passphrase: SecretString,
}

impl Credentials {
    /// Creates a new [`Credentials`] from explicit API credentials.
    pub fn new(
        access_key: impl Into<SecretString>,
        secret_key: impl Into<SecretString>,
        passphrase: impl Into<SecretString>,
    ) -> Self {
        Self {
            access_key: access_key.into(),
            secret_key: secret_key.into(),
            passphrase: passphrase.into(),
        }
    }
}

/// Request interceptor that signs outgoing requests with Coinbase Prime HMAC-SHA256 headers.
#[derive(Debug)]
pub struct AuthInterceptor {
    credentials: Credentials,
}

impl From<Credentials> for AuthInterceptor {
    fn from(credentials: Credentials) -> Self {
        Self::from_credentials(credentials)
    }
}

impl AuthInterceptor {
    /// Creates a new [`AuthInterceptor`] from explicit API credentials.
    pub fn new(
        access_key: impl Into<SecretString>,
        secret_key: impl Into<SecretString>,
        passphrase: impl Into<SecretString>,
    ) -> Self {
        Self {
            credentials: Credentials::new(access_key, secret_key, passphrase),
        }
    }

    /// Creates a new [`AuthInterceptor`] from an existing [`Credentials`] value.
    pub fn from_credentials(credentials: Credentials) -> Self {
        Self { credentials }
    }

    /// Loads credentials from the `PRIME_CREDENTIALS` environment variable (reading `.env` if present).
    ///
    /// # Errors
    ///
    /// Returns [`PrimeError::MissingEnvVar`] if `PRIME_CREDENTIALS` is unset or not valid UTF-8, or
    /// [`PrimeError::InvalidCredentials`] if its value is not valid JSON.
    pub fn from_env() -> Result<Self, PrimeError> {
        dotenv().ok();

        let credentials_json = env::var(PRIME_CREDENTIALS_ENV)?;

        Self::from_json(credentials_json)
    }

    /// Parses credentials from a JSON string matching the `PRIME_CREDENTIALS` schema.
    ///
    /// Accepts `&str`, `String`, or [`SecretString`]. Passing an owned `String` or
    /// [`SecretString`] ensures the raw JSON buffer is zeroized when this function returns.
    ///
    /// # Errors
    ///
    /// Returns [`PrimeError::InvalidCredentials`] if `credentials_json` cannot be deserialized.
    pub fn from_json(credentials_json: impl Into<SecretString>) -> Result<Self, PrimeError> {
        let credentials_json = credentials_json.into();
        let credentials: Credentials = serde_json::from_str(credentials_json.expose_secret())?;
        Ok(Self::from_credentials(credentials))
    }

    fn generate_signature(
        &self,
        timestamp: &str,
        method: &str,
        url_path: &str,
        body: Option<&str>,
    ) -> String {
        let message = match body {
            Some(body_str) => format!("{timestamp}{method}{url_path}{body_str}"),
            None => format!("{timestamp}{method}{url_path}"),
        };

        // HMAC-SHA256 accepts keys of any length; `new_from_slice` cannot fail here.
        let mut mac =
            Hmac::<Sha256>::new_from_slice(self.credentials.secret_key.expose_secret().as_bytes())
                .expect("HMAC-SHA256 accepts keys of any size");
        mac.update(message.as_bytes());
        let signature = mac.finalize();

        BASE64.encode(signature.into_bytes())
    }
}

#[async_trait]
impl PreRequestInterceptor for AuthInterceptor {
    async fn intercept(&self, request: &mut HttpRequest) -> HttpResult<()> {
        let method = request.get_method();
        let url_path = request.get_url_path();
        let body_for_signature = request.json_body.as_ref().map(ToString::to_string);

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| HttpError::Custom(format!("System time before UNIX_EPOCH: {e}")))?
            .as_secs()
            .to_string();

        let signature =
            self.generate_signature(&timestamp, method, url_path, body_for_signature.as_deref());

        request
            .add_header(
                CB_ACCESS_KEY_HEADER,
                self.credentials.access_key.expose_secret(),
            )
            .map_err(|e| HttpError::Custom(format!("Failed to add access key header: {e}")))?;
        request
            .add_header(CB_ACCESS_SIGNATURE_HEADER, &signature)
            .map_err(|e| HttpError::Custom(format!("Failed to add signature header: {e}")))?;
        request
            .add_header(CB_ACCESS_TIMESTAMP_HEADER, &timestamp)
            .map_err(|e| HttpError::Custom(format!("Failed to add timestamp header: {e}")))?;
        request
            .add_header(
                CB_ACCESS_PHRASE_HEADER,
                self.credentials.passphrase.expose_secret(),
            )
            .map_err(|e| HttpError::Custom(format!("Failed to add passphrase header: {e}")))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_json_parses_valid_credentials() {
        let json = r#"{"AccessKey":"key-1","SecretKey":"secret-1","Passphrase":"pass-1"}"#;
        let auth = AuthInterceptor::from_json(json).expect("valid credentials JSON");

        assert_eq!(auth.credentials.access_key.expose_secret(), "key-1");
        assert_eq!(auth.credentials.secret_key.expose_secret(), "secret-1");
        assert_eq!(auth.credentials.passphrase.expose_secret(), "pass-1");
    }

    #[test]
    fn from_json_accepts_secret_string() {
        let json = SecretString::from(
            r#"{"AccessKey":"key-2","SecretKey":"secret-2","Passphrase":"pass-2"}"#,
        );
        let auth = AuthInterceptor::from_json(json).expect("valid credentials JSON");

        assert_eq!(auth.credentials.access_key.expose_secret(), "key-2");
        assert_eq!(auth.credentials.secret_key.expose_secret(), "secret-2");
        assert_eq!(auth.credentials.passphrase.expose_secret(), "pass-2");
    }

    #[test]
    fn debug_redacts_credentials_and_auth_interceptor() {
        let auth = AuthInterceptor::new("my-access-key", "my-secret-key", "my-passphrase");
        let auth_debug = format!("{auth:?}");
        let creds_debug = format!("{:?}", auth.credentials);

        for output in [&auth_debug, &creds_debug] {
            assert!(!output.contains("my-access-key"));
            assert!(!output.contains("my-secret-key"));
            assert!(!output.contains("my-passphrase"));
            assert!(output.contains("REDACTED"));
        }
    }

    #[test]
    fn from_json_returns_error_for_malformed_json() {
        let err = AuthInterceptor::from_json("not-json").unwrap_err();
        assert!(matches!(err, PrimeError::InvalidCredentials(_)));
    }

    #[test]
    fn generate_signature_produces_deterministic_hmac_without_body() {
        let auth = AuthInterceptor::new("key", "secret", "pass");
        let sig1 = auth.generate_signature("1700000000", "GET", "/v1/portfolios", None);
        let sig2 = auth.generate_signature("1700000000", "GET", "/v1/portfolios", None);

        assert_eq!(sig1, sig2);
        assert!(!sig1.is_empty());
    }

    #[test]
    fn generate_signature_changes_when_body_is_included() {
        let auth = AuthInterceptor::new("key", "secret", "pass");
        let without_body = auth.generate_signature("1700000000", "POST", "/v1/orders", None);
        let with_body =
            auth.generate_signature("1700000000", "POST", "/v1/orders", Some(r#"{"a":1}"#));

        assert_ne!(without_body, with_body);
    }
}
