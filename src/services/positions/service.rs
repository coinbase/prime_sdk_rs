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
    ListAggregateEntityPositionsRequest, ListAggregateEntityPositionsResponse,
    ListEntityPositionsRequest, ListEntityPositionsResponse,
};
use crate::client::PrimeClient;
use crate::constants::DEFAULT_LIMIT;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    list_aggregate_entity_positions_response::ListAggregateEntityPositionsResponse as GeneratedListAggregateEntityPositionsResponse,
    list_entity_positions_response::ListEntityPositionsResponse as GeneratedListEntityPositionsResponse,
};
use crate::utils::PaginationParams;

/// Service for interacting with position-related endpoints.
#[derive(Clone)]
pub struct PositionsService {
    client: Arc<dyn HttpClient>,
}

impl PositionsService {
    /// Creates a new [`PositionsService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists paginated positions for a specific entity.
    pub async fn list_entity_positions(
        &self,
        request: ListEntityPositionsRequest,
    ) -> PrimeResult<ListEntityPositionsResponse> {
        let path = format!("entities/{}/positions", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        let pagination = PaginationParams::new()
            .with_cursor(request.pagination.cursor.as_deref().unwrap_or_default())
            .with_limit(request.pagination.limit.unwrap_or(DEFAULT_LIMIT));
        pagination.add_to_query_params(&mut query_params);

        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedListEntityPositionsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists paginated aggregate positions for a specific entity.
    pub async fn list_aggregate_entity_positions(
        &self,
        request: ListAggregateEntityPositionsRequest,
    ) -> PrimeResult<ListAggregateEntityPositionsResponse> {
        let path = format!("entities/{}/aggregate_positions", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        let pagination = PaginationParams::new()
            .with_cursor(request.pagination.cursor.as_deref().unwrap_or_default())
            .with_limit(request.pagination.limit.unwrap_or(DEFAULT_LIMIT));
        pagination.add_to_query_params(&mut query_params);

        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedListAggregateEntityPositionsResponse = resp.json().await?;
        Ok(response.into())
    }
}
