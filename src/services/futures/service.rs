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
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    cancel_futures_sweep_response::CancelFuturesSweepResponse as GeneratedCancelFuturesSweepResponse,
    get_fcm_balance_response::GetFcmBalanceResponse as GeneratedGetFcmBalanceResponse,
    get_futures_sweeps_response::GetFuturesSweepsResponse as GeneratedGetFuturesSweepsResponse,
    get_positions_response::GetPositionsResponse as GeneratedGetPositionsResponse,
    schedule_futures_sweep_request::ScheduleFuturesSweepRequest as GeneratedScheduleFuturesSweepRequest,
    schedule_futures_sweep_response::ScheduleFuturesSweepResponse as GeneratedScheduleFuturesSweepResponse,
    set_auto_sweep_request::SetAutoSweepRequest as GeneratedSetAutoSweepRequest,
    set_auto_sweep_response::SetAutoSweepResponse as GeneratedSetAutoSweepResponse,
};

/// Service for interacting with futures-related endpoints.
#[derive(Clone)]
pub struct FuturesService {
    client: Arc<dyn HttpClient>,
}

impl FuturesService {
    /// Creates a new [`FuturesService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Gets the FCM balance summary for an entity.
    pub async fn get_fcm_balance(
        &self,
        request: GetFcmBalanceRequest,
    ) -> PrimeResult<GetFcmBalanceResponse> {
        let path = format!("entities/{}/futures/balance_summary", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetFcmBalanceResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets FCM positions for an entity, optionally filtered by `product_id`.
    pub async fn get_positions(
        &self,
        request: GetPositionsRequest,
    ) -> PrimeResult<GetPositionsResponse> {
        let path = format!("entities/{}/futures/positions", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(product_id) = request.product_id {
            query_params.insert("product_id".to_string(), product_id);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetPositionsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets FCM futures sweeps for an entity.
    pub async fn get_futures_sweeps(
        &self,
        request: GetFuturesSweepsRequest,
    ) -> PrimeResult<GetFuturesSweepsResponse> {
        let path = format!("entities/{}/futures/sweeps", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetFuturesSweepsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Sets auto-sweep configuration for an entity.
    pub async fn set_auto_sweep(
        &self,
        request: SetAutoSweepRequest,
    ) -> PrimeResult<SetAutoSweepResponse> {
        let path = format!("entities/{}/futures/auto_sweep", request.entity_id);
        let body = GeneratedSetAutoSweepRequest::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedSetAutoSweepResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Schedules a futures sweep for an entity.
    pub async fn schedule_futures_sweep(
        &self,
        request: ScheduleFuturesSweepRequest,
    ) -> PrimeResult<ScheduleFuturesSweepResponse> {
        let path = format!("entities/{}/futures/sweeps", request.entity_id);
        let body = GeneratedScheduleFuturesSweepRequest::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedScheduleFuturesSweepResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Cancels the pending futures sweep for an entity.
    pub async fn cancel_futures_sweep(
        &self,
        request: CancelFuturesSweepRequest,
    ) -> PrimeResult<CancelFuturesSweepResponse> {
        let path = format!("entities/{}/futures/sweeps", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Delete, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedCancelFuturesSweepResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets FCM equity data for an entity.
    pub async fn get_fcm_equity(
        &self,
        request: GetFcmEquityRequest,
    ) -> PrimeResult<GetFcmEquityResponse> {
        let path = format!("entities/{}/futures/equity", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Gets FCM margin call details for an entity.
    pub async fn get_fcm_margin_call_details(
        &self,
        request: GetFcmMarginCallDetailsRequest,
    ) -> PrimeResult<GetFcmMarginCallDetailsResponse> {
        let path = format!("entities/{}/futures/margin_call_details", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Gets FCM risk limits for an entity.
    pub async fn get_fcm_risk_limits(
        &self,
        request: GetFcmRiskLimitsRequest,
    ) -> PrimeResult<GetFcmRiskLimitsResponse> {
        let path = format!("entities/{}/futures/risk_limits", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Gets FCM settings for an entity.
    pub async fn get_fcm_settings(
        &self,
        request: GetFcmSettingsRequest,
    ) -> PrimeResult<GetFcmSettingsResponse> {
        let path = format!("entities/{}/futures/settings", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Updates FCM settings for an entity.
    pub async fn set_fcm_settings(
        &self,
        request: SetFcmSettingsRequest,
    ) -> PrimeResult<SetFcmSettingsResponse> {
        let path = format!("entities/{}/futures/settings", request.entity_id);
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves the derivatives currency summary for a portfolio.
    pub async fn get_derivatives_currency_summary(
        &self,
        request: GetDerivativesCurrencySummaryRequest,
    ) -> PrimeResult<GetDerivativesCurrencySummaryResponse> {
        let path = format!(
            "portfolios/{}/derivatives/currency_summary",
            request.portfolio_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves derivative positions for a portfolio, optionally filtered by `product_id`.
    pub async fn get_derivative_positions(
        &self,
        request: GetDerivativePositionsRequest,
    ) -> PrimeResult<GetDerivativePositionsResponse> {
        let path = format!("portfolios/{}/derivatives/positions", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        if let Some(product_id) = request.product_id {
            let mut query_params = HashMap::new();
            query_params.insert("product_id".to_string(), product_id);
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }
}
