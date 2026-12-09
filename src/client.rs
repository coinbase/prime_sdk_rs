/*
 * Copyright 2026-present Coinbase Global, Inc.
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

//! Configured HTTP client wrapper for Coinbase Prime API requests.

use std::ops::Deref;
use std::sync::Arc;

use core_rs::http_client::{HttpClient, ReqwestClient};
use core_rs::http_headers::HttpHeaders;

use crate::constants::{API_BASE_PATH, USER_AGENT};
use crate::credentials::AuthInterceptor;
use crate::debug::DebugInterceptor;
use crate::error::PrimeError;

/// A configured, cheaply cloneable HTTP client for interacting with the Coinbase Prime API.
///
/// This struct wraps an `Arc<dyn HttpClient>` configured with:
/// - Authentication credentials and HMAC signing interceptor
/// - Base URL and default `User-Agent` header
/// - Optional debug request logging
///
/// # Examples
///
/// ```rust,no_run
/// use prime_sdk_rs::client::PrimeClient;
///
/// #[tokio::main]
/// async fn main() -> Result<(), anyhow::Error> {
///     let client = PrimeClient::new()?;
///     let _shared = client.clone();
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct PrimeClient {
    client: Arc<dyn HttpClient>,
}

impl PrimeClient {
    /// Creates a new [`PrimeClient`] with default configuration.
    ///
    /// Loads credentials from `PRIME_CREDENTIALS` (reading `.env` if present), sets the
    /// default API base URL and `User-Agent` header, and attaches debug and authentication
    /// interceptors.
    ///
    /// # Errors
    ///
    /// Returns [`PrimeError`] if required environment variables are missing or invalid.
    pub fn new() -> Result<Self, PrimeError> {
        let auth_interceptor = AuthInterceptor::from_env()?;

        let mut headers = HttpHeaders::new();
        headers.insert("User-Agent", USER_AGENT);

        let client = ReqwestClient::new()
            .with_base_url(API_BASE_PATH)
            .with_default_headers(headers)
            .with_pre_interceptor(Arc::new(DebugInterceptor))
            .with_pre_interceptor(Arc::new(auth_interceptor));

        Ok(Self {
            client: Arc::new(client),
        })
    }

    /// Creates a new [`PrimeClient`] with custom base URL, `User-Agent`, and debug logging flag.
    ///
    /// # Errors
    ///
    /// Returns [`PrimeError`] if required environment variables are missing or invalid.
    pub fn with_config(
        base_url: &str,
        user_agent: &str,
        enable_debug: bool,
    ) -> Result<Self, PrimeError> {
        let auth_interceptor = AuthInterceptor::from_env()?;

        let mut headers = HttpHeaders::new();
        headers.insert("User-Agent", user_agent);

        let mut client = ReqwestClient::new()
            .with_base_url(base_url)
            .with_default_headers(headers)
            .with_pre_interceptor(Arc::new(auth_interceptor));

        if enable_debug {
            client = client.with_pre_interceptor(Arc::new(DebugInterceptor));
        }

        Ok(Self {
            client: Arc::new(client),
        })
    }

    /// Creates a [`PrimeClient`] from an existing [`HttpClient`] implementation.
    pub fn from_http_client(client: Arc<dyn HttpClient>) -> Self {
        Self { client }
    }

    /// Returns a shared reference to the underlying [`HttpClient`] trait object.
    pub fn http_client(&self) -> &dyn HttpClient {
        self.client.as_ref()
    }

    /// Returns a cloned [`Arc`] handle to the underlying [`HttpClient`].
    pub fn http_client_arc(&self) -> Arc<dyn HttpClient> {
        Arc::clone(&self.client)
    }

    /// Consumes the [`PrimeClient`] and returns the underlying [`Arc<dyn HttpClient>`].
    pub fn into_http_client(self) -> Arc<dyn HttpClient> {
        self.client
    }
}

impl Deref for PrimeClient {
    type Target = dyn HttpClient;

    fn deref(&self) -> &Self::Target {
        self.client.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use core_rs::error::{HttpError, HttpResult};
    use core_rs::http_request::HttpRequest;
    use core_rs::http_response::HttpResponse;

    struct DummyHttpClient;

    #[async_trait]
    impl HttpClient for DummyHttpClient {
        async fn execute(&self, _request: HttpRequest) -> HttpResult<HttpResponse> {
            Err(HttpError::Custom("dummy client".to_string()))
        }
    }

    #[test]
    fn clone_shares_underlying_http_client_arc() {
        let raw: Arc<dyn HttpClient> = Arc::new(DummyHttpClient);
        let client = PrimeClient::from_http_client(Arc::clone(&raw));
        let cloned = client.clone();

        assert!(Arc::ptr_eq(
            &client.http_client_arc(),
            &cloned.into_http_client()
        ));
    }
}
