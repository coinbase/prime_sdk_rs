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

use std::sync::Arc;

use core_rs::http_client::HttpClient;
use core_rs::http_method::HttpMethod;
use core_rs::http_request::HttpRequest;

use super::types::{RotateApiKeyRequest, RotateApiKeyResponse};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};

/// Service for interacting with Coinbase Prime API key management endpoints.
#[derive(Clone)]
pub struct ApiKeysService {
    client: Arc<dyn HttpClient>,
}

impl ApiKeysService {
    /// Creates a new [`ApiKeysService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Initiates rotation of the currently authenticated API key.
    pub async fn rotate_api_key(
        &self,
        request: RotateApiKeyRequest,
    ) -> PrimeResult<RotateApiKeyResponse> {
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, "api-keys/rotate")
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }
}
