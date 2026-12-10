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

use super::types::*;
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    create_new_locates_response::CreateNewLocatesResponse as GeneratedCreateNewLocatesResponse,
    get_buying_power_response::GetBuyingPowerResponse as GeneratedGetBuyingPowerResponse,
    get_existing_locates_response::GetExistingLocatesResponse as GeneratedGetExistingLocatesResponse,
    get_interest_accruals_response::GetInterestAccrualsResponse as GeneratedGetInterestAccrualsResponse,
    get_locate_availabilities_response::GetLocateAvailabilitiesResponse as GeneratedGetLocateAvailabilitiesResponse,
    get_margin_conversions_response::GetMarginConversionsResponse as GeneratedGetMarginConversionsResponse,
    get_margin_information_response::GetMarginInformationResponse as GeneratedGetMarginInformationResponse,
    get_margin_summaries_response::GetMarginSummariesResponse as GeneratedGetMarginSummariesResponse,
    get_portfolio_interest_accruals_response::GetPortfolioInterestAccrualsResponse as GeneratedGetPortfolioInterestAccrualsResponse,
    get_post_trade_credit_response::GetPostTradeCreditResponse as GeneratedGetPostTradeCreditResponse,
    get_tf_tiered_pricing_fees_response::GetTfTieredPricingFeesResponse as GeneratedGetTfTieredPricingFeesResponse,
    get_withdrawal_power_response::GetWithdrawalPowerResponse as GeneratedGetWithdrawalPowerResponse,
};
use crate::utils::QueryParams;

/// Service for interacting with financing-related endpoints.
#[derive(Clone)]
pub struct FinancingService {
    client: Arc<dyn HttpClient>,
}

impl FinancingService {
    /// Creates a new [`FinancingService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists interest accruals for an entity.
    pub async fn list_interest_accruals(
        &self,
        request: ListInterestAccrualsRequest,
    ) -> PrimeResult<ListInterestAccrualsResponse> {
        let path = format!("entities/{}/accruals", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(portfolio_id) = request.portfolio_id {
            query_params.insert("portfolio_id".to_string(), portfolio_id);
        }
        if let Some(start_date) = request.start_date {
            query_params.insert("start_date".to_string(), start_date);
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetInterestAccrualsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists interest accruals for a portfolio.
    pub async fn list_portfolio_interest_accruals(
        &self,
        request: ListPortfolioInterestAccrualsRequest,
    ) -> PrimeResult<ListPortfolioInterestAccrualsResponse> {
        let path = format!("portfolios/{}/accruals", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(start_date) = request.start_date {
            query_params.insert("start_date".to_string(), start_date);
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetPortfolioInterestAccrualsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists margin call summaries for an entity.
    pub async fn list_margin_summaries(
        &self,
        request: ListMarginSummariesRequest,
    ) -> PrimeResult<ListMarginSummariesResponse> {
        let path = format!("entities/{}/margin_summaries", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(start_date) = request.start_date {
            query_params.insert("start_date".to_string(), start_date);
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetMarginSummariesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists locate availabilities for an entity.
    pub async fn list_locate_availabilities(
        &self,
        request: ListLocateAvailabilitiesRequest,
    ) -> PrimeResult<ListLocateAvailabilitiesResponse> {
        let path = format!("entities/{}/locates_availability", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(conversion_date) = request.conversion_date {
            query_params.insert("conversion_date".to_string(), conversion_date);
        }
        if let Some(locate_date) = request.locate_date {
            query_params.insert("locate_date".to_string(), locate_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetLocateAvailabilitiesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists trade finance tiered pricing fees for an entity.
    pub async fn list_tf_tiered_pricing_fees(
        &self,
        request: ListTFTieredPricingFeesRequest,
    ) -> PrimeResult<ListTFTieredPricingFeesResponse> {
        let path = format!("entities/{}/tf_tiered_fees", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(effective_at) = request.effective_at {
            query_params.insert("effective_at".to_string(), effective_at);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetTfTieredPricingFeesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets margin information for an entity.
    pub async fn get_margin_information(
        &self,
        request: GetMarginInformationRequest,
    ) -> PrimeResult<GetMarginInformationResponse> {
        let path = format!("entities/{}/margin", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetMarginInformationResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets buying power for a portfolio.
    pub async fn get_buying_power(
        &self,
        request: GetBuyingPowerRequest,
    ) -> PrimeResult<GetBuyingPowerResponse> {
        let path = format!("portfolios/{}/buying_power", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        query_params.insert("base_currency".to_string(), request.base_currency);
        query_params.insert("quote_currency".to_string(), request.quote_currency);
        req = req.with_query_params(query_params);
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetBuyingPowerResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets post-trade credit for a portfolio.
    pub async fn get_post_trade_credit(
        &self,
        request: GetPostTradeCreditRequest,
    ) -> PrimeResult<GetPostTradeCreditResponse> {
        let path = format!("portfolios/{}/credit", request.portfolio_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetPostTradeCreditResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets withdrawal power for a portfolio.
    pub async fn get_withdrawal_power(
        &self,
        request: GetWithdrawalPowerRequest,
    ) -> PrimeResult<GetWithdrawalPowerResponse> {
        let path = format!("portfolios/{}/withdrawal_power", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        query_params.insert("symbol".to_string(), request.symbol);
        req = req.with_query_params(query_params);
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetWithdrawalPowerResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists existing locates for a portfolio.
    pub async fn list_existing_locates(
        &self,
        request: ListExistingLocatesRequest,
    ) -> PrimeResult<ListExistingLocatesResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(locate_ids) = request.locate_ids {
            repeated_params.push_many("locate_ids", locate_ids);
        }

        let path =
            repeated_params.append_to_path(&format!("portfolios/{}/locates", request.portfolio_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(locate_date) = request.locate_date {
            query_params.insert("locate_date".to_string(), locate_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetExistingLocatesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists margin conversions for a portfolio.
    pub async fn list_margin_conversions(
        &self,
        request: ListMarginConversionsRequest,
    ) -> PrimeResult<ListMarginConversionsResponse> {
        let path = format!("portfolios/{}/margin_conversions", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(start_date) = request.start_date {
            query_params.insert("start_date".to_string(), start_date);
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetMarginConversionsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Creates new locates for a portfolio.
    pub async fn create_new_locates(
        &self,
        request: CreateNewLocatesRequest,
    ) -> PrimeResult<CreateNewLocatesResponse> {
        let path = format!("portfolios/{}/locates", request.portfolio_id);
        let body = crate::types::generated::generated::create_new_locates_request::CreateNewLocatesRequest::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedCreateNewLocatesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets the cross margin overview for an entity.
    pub async fn get_cross_margin_overview(
        &self,
        request: GetCrossMarginOverviewRequest,
    ) -> PrimeResult<GetCrossMarginOverviewResponse> {
        let path = format!("entities/{}/cross_margin", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Gets cross margin risk parameters for an entity.
    pub async fn get_cross_margin_risk_parameters(
        &self,
        request: GetCrossMarginRiskParametersRequest,
    ) -> PrimeResult<GetCrossMarginRiskParametersResponse> {
        let path = format!(
            "entities/{}/cross_margin/risk_parameters",
            request.entity_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Gets the live cross margin prime overview for an entity.
    pub async fn get_cross_margin_prime_overview(
        &self,
        request: GetCrossMarginPrimeOverviewRequest,
    ) -> PrimeResult<GetCrossMarginPrimeOverviewResponse> {
        let path = format!("v2/entities/{}/cross_margin/prime", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists assets eligible for financing.
    pub async fn list_financing_eligible_assets(
        &self,
        _request: ListFinancingEligibleAssetsRequest,
    ) -> PrimeResult<ListFinancingEligibleAssetsResponse> {
        let req = HttpRequest::new(HttpMethod::Get, "financing/eligible-assets")
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists trade finance obligations for an entity.
    pub async fn list_tf_obligations(
        &self,
        request: ListTfObligationsRequest,
    ) -> PrimeResult<ListTfObligationsResponse> {
        let path = format!("entities/{}/tf_obligations", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves market data for an entity.
    pub async fn get_market_data(
        &self,
        request: GetMarketDataRequest,
    ) -> PrimeResult<GetMarketDataResponse> {
        let path = format!("entities/{}/market_data", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Updates funding settings for an entity.
    pub async fn update_funding_settings(
        &self,
        request: UpdateFundingSettingsRequest,
    ) -> PrimeResult<UpdateFundingSettingsResponse> {
        let path = format!("entities/{}/funding_settings", request.entity_id);
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Updates funding settings for an entity.
    #[deprecated(since = "0.4.0", note = "use `update_funding_settings` instead")]
    #[allow(deprecated)]
    pub async fn set_funding_settings(
        &self,
        request: SetFundingSettingsRequest,
    ) -> PrimeResult<SetFundingSettingsResponse> {
        self.update_funding_settings(request).await
    }

    /// Retrieves conversion fee tiers.
    pub async fn get_conversion_fees(
        &self,
        _request: GetConversionFeesRequest,
    ) -> PrimeResult<GetConversionFeesResponse> {
        let req = HttpRequest::new(HttpMethod::Get, "conversion/fees")
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves details for a cross-margin liquidation event for an entity.
    pub async fn get_xm_liquidation(
        &self,
        request: GetXmLiquidationRequest,
    ) -> PrimeResult<GetXmLiquidationResponse> {
        let path = format!("entities/{}/cross_margin/liquidation", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        if let Some(liquidation_id) = request.liquidation_id {
            let mut query_params = HashMap::new();
            query_params.insert("liquidation_id".to_string(), liquidation_id);
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists cross-margin liquidation events for an entity.
    pub async fn list_xm_liquidations(
        &self,
        request: ListXmLiquidationsRequest,
    ) -> PrimeResult<ListXmLiquidationsResponse> {
        let path = format!("entities/{}/cross_margin/liquidations", request.entity_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if let Some(status) = request.status {
            query_params.insert("status".to_string(), status.to_string());
        }
        if let Some(start_time) = request.start_time {
            query_params.insert("start_time".to_string(), start_time);
        }
        if let Some(end_time) = request.end_time {
            query_params.insert("end_time".to_string(), end_time);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves rewards rate tiers for an entity.
    pub async fn get_entity_rewards_rate(
        &self,
        request: GetEntityRewardsRateRequest,
    ) -> PrimeResult<GetEntityRewardsRateResponse> {
        let path = format!("entities/{}/rewards/rate", request.entity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves rewards rate tiers for a portfolio.
    pub async fn get_portfolio_rewards_rate(
        &self,
        request: GetPortfolioRewardsRateRequest,
    ) -> PrimeResult<GetPortfolioRewardsRateResponse> {
        let path = format!("portfolios/{}/rewards/rate", request.portfolio_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }
}
