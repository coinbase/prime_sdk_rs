/**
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

use super::types::{GetPortfolioRequest, GetPortfolioResponse, ListPortfoliosResponse};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::get_portfolios_response::GetPortfoliosResponse;

/// Service for interacting with portfolio-related endpoints.
#[derive(Clone)]
pub struct PortfoliosService {
    client: Arc<dyn HttpClient>,
}

impl PortfoliosService {
    /// Creates a new [`PortfoliosService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists all portfolios for which the current API key has read access.
    pub async fn list_portfolios(&self) -> PrimeResult<ListPortfoliosResponse> {
        let path = "portfolios";
        let req = HttpRequest::new(HttpMethod::Get, path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let resp = self.client.execute(req).await?;
        let response: GetPortfoliosResponse = resp.json().await?;
        Ok(response)
    }

    /// Gets a specific portfolio by its ID.
    pub async fn get_portfolio(
        &self,
        request: GetPortfolioRequest,
    ) -> PrimeResult<GetPortfolioResponse> {
        let path = format!("portfolios/{}", request.portfolio_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let resp = self.client.execute(req).await?;
        let response: GetPortfolioResponse = resp.json().await?;
        Ok(response)
    }
}
