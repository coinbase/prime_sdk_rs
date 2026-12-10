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

use super::types::*;
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    get_staking_status_response::GetStakingStatusResponse as GeneratedGetStakingStatusResponse,
    get_unstaking_status_response::GetUnstakingStatusResponse as GeneratedGetUnstakingStatusResponse,
    preview_unstake_response::PreviewUnstakeResponse as GeneratedPreviewUnstakeResponse,
    staking_claim_rewards_response::StakingClaimRewardsResponse as GeneratedStakingClaimRewardsResponse,
    staking_initiate_response::StakingInitiateResponse as GeneratedStakingInitiateResponse,
    staking_unstake_response::StakingUnstakeResponse as GeneratedStakingUnstakeResponse,
};

/// Service for interacting with staking endpoints.
#[derive(Clone)]
pub struct StakingService {
    client: Arc<dyn HttpClient>,
}

impl StakingService {
    /// Creates a new [`StakingService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Initiates portfolio-level staking.
    pub async fn portfolio_staking_initiate(
        &self,
        request: PortfolioStakingInitiateRequest,
    ) -> PrimeResult<PortfolioStakingInitiateResponse> {
        let path = format!("portfolios/{}/staking/initiate", request.portfolio_id);
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Initiates portfolio-level unstaking.
    pub async fn portfolio_staking_unstake(
        &self,
        request: PortfolioStakingUnstakeRequest,
    ) -> PrimeResult<PortfolioStakingUnstakeResponse> {
        let path = format!("portfolios/{}/staking/unstake", request.portfolio_id);
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Queries validators associated with wallet-level stake transactions.
    pub async fn list_transaction_validators(
        &self,
        request: ListTransactionValidatorsRequest,
    ) -> PrimeResult<ListTransactionValidatorsResponse> {
        let path = format!(
            "portfolios/{}/staking/transaction-validators/query",
            request.portfolio_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Initiates wallet-level staking.
    pub async fn wallet_staking_initiate(
        &self,
        request: WalletStakingInitiateRequest,
    ) -> PrimeResult<WalletStakingInitiateResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/staking/initiate",
            request.portfolio_id, request.wallet_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedStakingInitiateResponse = resp.json().await?;
        Ok(response)
    }

    /// Claims staking rewards for a wallet.
    pub async fn staking_claim_rewards(
        &self,
        request: StakingClaimRewardsRequest,
    ) -> PrimeResult<StakingClaimRewardsResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/staking/claim_rewards",
            request.portfolio_id, request.wallet_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedStakingClaimRewardsResponse = resp.json().await?;
        Ok(response)
    }

    /// Gets staking status for a wallet.
    pub async fn get_staking_status(
        &self,
        request: GetStakingStatusRequest,
    ) -> PrimeResult<GetStakingStatusResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/staking/status",
            request.portfolio_id, request.wallet_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetStakingStatusResponse = resp.json().await?;
        Ok(response)
    }

    /// Initiates wallet-level unstaking.
    pub async fn wallet_staking_unstake(
        &self,
        request: WalletStakingUnstakeRequest,
    ) -> PrimeResult<WalletStakingUnstakeResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/staking/unstake",
            request.portfolio_id, request.wallet_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedStakingUnstakeResponse = resp.json().await?;
        Ok(response)
    }

    /// Previews an unstaking operation for a wallet.
    pub async fn preview_unstake(
        &self,
        request: PreviewUnstakeRequest,
    ) -> PrimeResult<PreviewUnstakeResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/staking/unstake/preview",
            request.portfolio_id, request.wallet_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedPreviewUnstakeResponse = resp.json().await?;
        Ok(response)
    }

    /// Gets unstaking status for a wallet.
    pub async fn get_unstaking_status(
        &self,
        request: GetUnstakingStatusRequest,
    ) -> PrimeResult<GetUnstakingStatusResponse> {
        let path = format!(
            "portfolios/{}/wallets/{}/staking/unstake/status",
            request.portfolio_id, request.wallet_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetUnstakingStatusResponse = resp.json().await?;
        Ok(response)
    }
}
