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
use std::collections::HashMap;
use std::sync::Arc;

use core_rs::http_client::HttpClient;
use core_rs::http_method::HttpMethod;
use core_rs::http_request::HttpRequest;

use super::types::*;
use crate::client::PrimeClient;
use crate::constants::DEFAULT_LIMIT;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    cancel_advanced_transfer_response::CancelAdvancedTransferResponse as GeneratedCancelAdvancedTransferResponse,
    get_portfolio_counterparty_id_response::GetPortfolioCounterpartyIdResponse as GeneratedGetPortfolioCounterpartyIdResponse,
};

/// Service for interacting with advanced transfer endpoints.
#[derive(Clone)]
pub struct AdvancedTransfersService {
    client: Arc<dyn HttpClient>,
}

impl AdvancedTransfersService {
    /// Creates a new [`AdvancedTransfersService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists advanced transfers for a portfolio.
    pub async fn list_advanced_transfers(
        &self,
        request: ListAdvancedTransfersRequest,
    ) -> PrimeResult<ListAdvancedTransfersResponse> {
        let path = format!("portfolios/{}/advanced_transfers", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(state) = request.state {
            query_params.insert("state".to_string(), state.to_string());
        }
        if let Some(transfer_type) = request.transfer_type {
            query_params.insert("type".to_string(), transfer_type.to_string());
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        } else {
            query_params.insert("limit".to_string(), DEFAULT_LIMIT.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if let Some(start_time) = request.start_time {
            query_params.insert("start_time".to_string(), start_time);
        }
        if let Some(end_time) = request.end_time {
            query_params.insert("end_time".to_string(), end_time);
        }
        if let Some(reference_id) = request.reference_id {
            query_params.insert("reference_id".to_string(), reference_id);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Creates a new advanced transfer for a portfolio.
    pub async fn create_advanced_transfer(
        &self,
        request: CreateAdvancedTransferRequest,
    ) -> PrimeResult<CreateAdvancedTransferResponse> {
        let path = format!("portfolios/{}/advanced_transfers", request.portfolio_id);
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Cancels an advanced transfer by ID.
    pub async fn cancel_advanced_transfer(
        &self,
        request: CancelAdvancedTransferRequest,
    ) -> PrimeResult<CancelAdvancedTransferResponse> {
        let path = format!(
            "portfolios/{}/advanced_transfers/{}/cancel",
            request.portfolio_id, request.advanced_transfer_id
        );
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(serde_json::json!({}));
        let resp = self.client.execute(req).await?;
        let response: GeneratedCancelAdvancedTransferResponse = resp.json().await?;
        Ok(response)
    }

    /// Gets the counterparty ID for a portfolio.
    pub async fn get_portfolio_counterparty_id(
        &self,
        request: GetPortfolioCounterpartyIdRequest,
    ) -> PrimeResult<GetPortfolioCounterpartyIdResponse> {
        let path = format!("portfolios/{}/counterparty", request.portfolio_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetPortfolioCounterpartyIdResponse = resp.json().await?;
        Ok(response)
    }
}
