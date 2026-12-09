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

use super::types::{
    CreateAllocationRequest, CreateAllocationResponse, CreateNetAllocationRequest,
    CreateNetAllocationResponse, GetAllocationRequest, GetAllocationResponse,
    ListAllocationsByClientNettingIdRequest, ListAllocationsByClientNettingIdResponse,
    ListPortfolioAllocationsRequest, ListPortfolioAllocationsResponse,
};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    create_allocation_response::CreateAllocationResponse as GeneratedCreateAllocationResponse,
    create_net_allocation_response::CreateNetAllocationResponse as GeneratedCreateNetAllocationResponse,
    get_allocation_response::GetAllocationResponse as GeneratedGetAllocationResponse,
    get_allocations_by_client_netting_id_response::GetAllocationsByClientNettingIdResponse as GeneratedGetAllocationsByClientNettingIdResponse,
    get_portfolio_allocations_response::GetPortfolioAllocationsResponse as GeneratedGetPortfolioAllocationsResponse,
};
use crate::utils::QueryParams;

/// Service for managing allocations.
#[derive(Clone)]
pub struct AllocationService {
    client: Arc<dyn HttpClient>,
}

impl AllocationService {
    /// Creates a new [`AllocationService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists portfolio allocations.
    pub async fn list_portfolio_allocations(
        &self,
        request: ListPortfolioAllocationsRequest,
    ) -> PrimeResult<ListPortfolioAllocationsResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(product_ids) = request.product_ids {
            repeated_params.push_many("product_ids", product_ids);
        }

        let path = repeated_params
            .append_to_path(&format!("portfolios/{}/allocations", request.portfolio_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        query_params.insert("start_date".to_string(), request.start_date);

        if let Some(order_side) = request.order_side {
            query_params.insert("order_side".to_string(), order_side);
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }

        req = req.with_query_params(query_params);

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetPortfolioAllocationsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists allocations by client netting ID.
    pub async fn list_allocations_by_client_netting_id(
        &self,
        request: ListAllocationsByClientNettingIdRequest,
    ) -> PrimeResult<ListAllocationsByClientNettingIdResponse> {
        let path = format!(
            "portfolios/{}/allocations/net/{}",
            request.portfolio_id, request.netting_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        if let Some(allocation_id) = request.allocation_id {
            let mut query_params = HashMap::new();
            query_params.insert("allocation_id".to_string(), allocation_id);
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetAllocationsByClientNettingIdResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets an allocation by ID.
    pub async fn get_allocation(
        &self,
        request: GetAllocationRequest,
    ) -> PrimeResult<GetAllocationResponse> {
        let path = format!(
            "portfolios/{}/allocations/{}",
            request.portfolio_id, request.allocation_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        if let Some(netting_id) = request.netting_id {
            let mut query_params = HashMap::new();
            query_params.insert("netting_id".to_string(), netting_id);
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetAllocationResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Creates an allocation for a portfolio.
    pub async fn create_allocation(
        &self,
        request: CreateAllocationRequest,
    ) -> PrimeResult<CreateAllocationResponse> {
        let json_body =
            serde_json::to_value(&request).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, "allocations")
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);

        let resp = self.client.execute(req).await?;
        let response: GeneratedCreateAllocationResponse = resp.json().await?;
        Ok(response)
    }

    /// Creates a net allocation for a portfolio.
    pub async fn create_net_allocation(
        &self,
        request: CreateNetAllocationRequest,
    ) -> PrimeResult<CreateNetAllocationResponse> {
        let json_body =
            serde_json::to_value(&request).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, "allocations/net")
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);

        let resp = self.client.execute(req).await?;
        let response: GeneratedCreateNetAllocationResponse = resp.json().await?;
        Ok(response)
    }
}
