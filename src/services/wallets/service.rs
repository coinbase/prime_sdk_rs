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
    CreateWalletDepositAddressRequest, CreateWalletDepositAddressResponse, CreateWalletRequest,
    CreateWalletResponse, GetWalletDepositInstructionsRequest,
    GetWalletDepositInstructionsResponse, GetWalletRequest, GetWalletResponse,
    ListWalletAddressesRequest, ListWalletAddressesResponse, ListWalletsRequest,
    ListWalletsResponse,
};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    blockchain_address::BlockchainAddress as GeneratedBlockchainAddress,
    create_wallet_deposit_address_request::CreateWalletDepositAddressRequest as GeneratedCreateWalletDepositAddressRequest,
    create_wallet_request::CreateWalletRequest as GeneratedCreateWalletRequest,
    create_wallet_response::CreateWalletResponse as GeneratedCreateWalletResponse,
    get_wallet_deposit_instructions_response::GetWalletDepositInstructionsResponse as GeneratedGetWalletDepositInstructionsResponse,
    get_wallet_response::GetWalletResponse as GeneratedGetWalletResponse,
    get_wallets_response::GetWalletsResponse as GeneratedGetWalletsResponse,
    list_wallet_addresses_response::ListWalletAddressesResponse as GeneratedListWalletAddressesResponse,
};
use crate::utils::QueryParams;

/// Service for managing wallets.
#[derive(Clone)]
pub struct WalletsService {
    client: Arc<dyn HttpClient>,
}

impl WalletsService {
    /// Creates a new [`WalletsService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists all wallets for a given portfolio.
    pub async fn list_wallets(
        &self,
        request: ListWalletsRequest,
    ) -> PrimeResult<ListWalletsResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(symbols) = request.symbols {
            repeated_params.push_many("symbols", symbols);
        }

        let path =
            repeated_params.append_to_path(&format!("portfolios/{}/wallets", request.portfolio_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(wallet_type) = request.wallet_type {
            query_params.insert("type".to_string(), wallet_type.to_string());
        }
        if let Some(cursor) = request.cursor
            && !cursor.is_empty()
        {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if let Some(unified) = request.get_network_unified_wallets {
            query_params.insert(
                "get_network_unified_wallets".to_string(),
                unified.to_string(),
            );
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetWalletsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets a wallet by ID.
    pub async fn get_wallet(&self, request: GetWalletRequest) -> PrimeResult<GetWalletResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}",
            request.portfolio_id, request.wallet_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetWalletResponse = resp.json().await?;
        Ok(response)
    }

    /// Creates a new wallet for a portfolio.
    pub async fn create_wallet(
        &self,
        portfolio_id: String,
        request: CreateWalletRequest,
    ) -> PrimeResult<CreateWalletResponse> {
        let path = format!("portfolios/{portfolio_id}/wallets");
        let gen_req: GeneratedCreateWalletRequest = request.into();
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(
                serde_json::to_value(gen_req).map_err(|e| HttpError::Custom(e.to_string()))?,
            );
        let resp = self.client.execute(req).await?;
        let response: GeneratedCreateWalletResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets deposit instructions for a wallet.
    pub async fn get_wallet_deposit_instructions(
        &self,
        request: GetWalletDepositInstructionsRequest,
    ) -> PrimeResult<GetWalletDepositInstructionsResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/deposit_instructions",
            request.portfolio_id, request.wallet_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(deposit_type) = request.deposit_type {
            query_params.insert("deposit_type".to_string(), deposit_type.to_string());
        }
        if let Some(network_id) = request.network_id
            && !network_id.is_empty()
        {
            query_params.insert("network.id".to_string(), network_id);
        }
        if let Some(network_type) = request.network_type
            && !network_type.is_empty()
        {
            query_params.insert("network.type".to_string(), network_type);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetWalletDepositInstructionsResponse = resp.json().await?;
        Ok(response)
    }

    /// Lists all deposit addresses for a given wallet.
    pub async fn list_wallet_addresses(
        &self,
        request: ListWalletAddressesRequest,
    ) -> PrimeResult<ListWalletAddressesResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/addresses",
            request.portfolio_id, request.wallet_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        query_params.insert("network_id".to_string(), request.network_id);
        if let Some(cursor) = request.cursor
            && !cursor.is_empty()
        {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        req = req.with_query_params(query_params);
        let resp = self.client.execute(req).await?;
        let response: GeneratedListWalletAddressesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Creates a new deposit address for a wallet.
    pub async fn create_wallet_deposit_address(
        &self,
        request: CreateWalletDepositAddressRequest,
    ) -> PrimeResult<CreateWalletDepositAddressResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/addresses",
            request.portfolio_id, request.wallet_id
        );
        let gen_req = GeneratedCreateWalletDepositAddressRequest {
            network_id: request.network_id,
        };
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(
                serde_json::to_value(gen_req).map_err(|e| HttpError::Custom(e.to_string()))?,
            );
        let resp = self.client.execute(req).await?;
        let response: GeneratedBlockchainAddress = resp.json().await?;
        Ok(response)
    }
}
