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

use super::types::{
    ActivityCreationResponse, CreateOnchainAddressGroupRequest, DeleteOnchainAddressGroupRequest,
    ListOnchainAddressGroupsRequest, ListOnchainAddressGroupsResponse,
    UpdateOnchainAddressGroupRequest,
};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    activity_creation_response::ActivityCreationResponse as GeneratedActivityCreationResponse,
    change_onchain_address_group_request_is_a_request_to_create_or_update_a_new_onchain_address_group::ChangeOnchainAddressGroupRequestIsARequestToCreateOrUpdateANewOnchainAddressGroup as GeneratedChangeOnchainAddressGroupRequest,
    list_onchain_address_groups_response::ListOnchainAddressGroupsResponse as GeneratedListOnchainAddressGroupsResponse,
};

/// Service for managing onchain address groups.
#[derive(Clone)]
pub struct OnchainAddressGroupsService {
    client: Arc<dyn HttpClient>,
}

impl OnchainAddressGroupsService {
    /// Creates a new [`OnchainAddressGroupsService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Creates an onchain address group for a portfolio.
    pub async fn create_onchain_address_group(
        &self,
        request: CreateOnchainAddressGroupRequest,
    ) -> PrimeResult<ActivityCreationResponse> {
        let path = format!("portfolios/{}/onchain_address_group", request.portfolio_id);
        let body = GeneratedChangeOnchainAddressGroupRequest::new(request.address_group);
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(
                serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?,
            );
        let resp = self.client.execute(req).await?;
        let response: GeneratedActivityCreationResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Updates an existing onchain address group for a portfolio.
    pub async fn update_onchain_address_group(
        &self,
        request: UpdateOnchainAddressGroupRequest,
    ) -> PrimeResult<ActivityCreationResponse> {
        let path = format!("portfolios/{}/onchain_address_group", request.portfolio_id);
        let body = GeneratedChangeOnchainAddressGroupRequest::new(request.address_group);
        let req = HttpRequest::new(HttpMethod::Put, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(
                serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?,
            );
        let resp = self.client.execute(req).await?;
        let response: GeneratedActivityCreationResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Deletes an onchain address group by ID.
    pub async fn delete_onchain_address_group(
        &self,
        request: DeleteOnchainAddressGroupRequest,
    ) -> PrimeResult<ActivityCreationResponse> {
        let path = format!(
            "portfolios/{}/onchain_address_group/{}",
            request.portfolio_id, request.address_group_id
        );
        let req = HttpRequest::new(HttpMethod::Delete, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedActivityCreationResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists onchain address groups for a portfolio.
    pub async fn list_onchain_address_groups(
        &self,
        request: ListOnchainAddressGroupsRequest,
    ) -> PrimeResult<ListOnchainAddressGroupsResponse> {
        let path = format!("portfolios/{}/onchain_address_groups", request.portfolio_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedListOnchainAddressGroupsResponse = resp.json().await?;
        Ok(response.into())
    }
}
