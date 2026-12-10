/**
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
use std::collections::HashMap;
use std::sync::Arc;

use core_rs::http_client::HttpClient;
use core_rs::http_method::HttpMethod;
use core_rs::http_request::HttpRequest;

use super::types::{
    GetCandlesRequest, GetCandlesResponse, ListPortfolioProductsRequest,
    ListPortfolioProductsResponse,
};
use crate::client::PrimeClient;
use crate::constants::DEFAULT_LIMIT;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    get_candles_response::GetCandlesResponse as GeneratedGetCandlesResponse,
    get_portfolio_products_response::GetPortfolioProductsResponse,
};
use crate::utils::PaginationParams;

/// Service for interacting with product-related endpoints.
#[derive(Clone)]
pub struct ProductsService {
    client: Arc<dyn HttpClient>,
}

impl ProductsService {
    /// Creates a new [`ProductsService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists tradable products for a given portfolio.
    pub async fn list_portfolio_products(
        &self,
        request: ListPortfolioProductsRequest,
    ) -> PrimeResult<ListPortfolioProductsResponse> {
        let path = format!("portfolios/{}/products", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        let pagination = PaginationParams::new()
            .with_cursor(request.pagination.cursor.as_deref().unwrap_or_default())
            .with_limit(request.pagination.limit.unwrap_or(DEFAULT_LIMIT))
            .with_sort_direction(
                request
                    .pagination
                    .sort_direction
                    .as_deref()
                    .unwrap_or("DESC"),
            );
        pagination.add_to_query_params(&mut query_params);

        if let Some(product_type) = request.product_type {
            query_params.insert("product_type".to_string(), product_type.to_string());
        }
        if let Some(contract_expiry_type) = request.contract_expiry_type {
            query_params.insert(
                "contract_expiry_type".to_string(),
                contract_expiry_type.to_string(),
            );
        }
        if let Some(expiring_contract_status) = request.expiring_contract_status {
            query_params.insert(
                "expiring_contract_status".to_string(),
                expiring_contract_status.to_string(),
            );
        }

        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GetPortfolioProductsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets historical candle data for a product.
    pub async fn get_candles(&self, request: GetCandlesRequest) -> PrimeResult<GetCandlesResponse> {
        let path = format!("portfolios/{}/candles", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        query_params.insert("product_id".to_string(), request.product_id);
        query_params.insert("start_time".to_string(), request.start_time);
        query_params.insert("end_time".to_string(), request.end_time);
        query_params.insert("granularity".to_string(), request.granularity.to_string());
        req = req.with_query_params(query_params);
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetCandlesResponse = resp.json().await?;
        Ok(response)
    }
}
