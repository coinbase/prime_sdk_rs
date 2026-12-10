/*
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
    CreateWebhookSubscriptionRequest, CreateWebhookSubscriptionResponse,
    DeleteWebhookSubscriptionRequest, DeleteWebhookSubscriptionResponse,
    GetWebhookDeliveryAttemptsRequest, GetWebhookDeliveryAttemptsResponse,
    GetWebhookDeliveryLogsRequest, GetWebhookDeliveryLogsResponse, GetWebhookEventTypesRequest,
    GetWebhookEventTypesResponse, GetWebhookOwnerStatsRequest, GetWebhookOwnerStatsResponse,
    GetWebhookSubscriptionRequest, GetWebhookSubscriptionResponse,
    GetWebhookSubscriptionStatsRequest, GetWebhookSubscriptionStatsResponse,
    ListWebhookSubscriptionsRequest, ListWebhookSubscriptionsResponse, ReplayWebhookEventRequest,
    ReplayWebhookEventResponse, RotateWebhookHmacSecretRequest, RotateWebhookHmacSecretResponse,
    SendWebhookSimulationRequest, SendWebhookSimulationResponse, UpdateWebhookSubscriptionRequest,
    UpdateWebhookSubscriptionResponse,
};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};

/// Service for interacting with Coinbase Prime webhook endpoints.
#[derive(Clone)]
pub struct WebhooksService {
    client: Arc<dyn HttpClient>,
}

impl WebhooksService {
    /// Creates a new [`WebhooksService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Creates a new webhook subscription for a portfolio.
    pub async fn create_webhook_subscription(
        &self,
        request: CreateWebhookSubscriptionRequest,
    ) -> PrimeResult<CreateWebhookSubscriptionResponse> {
        let path = format!("portfolios/{}/webhooks/subscriptions", request.portfolio_id);
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists webhook subscriptions for a portfolio.
    pub async fn list_webhook_subscriptions(
        &self,
        request: ListWebhookSubscriptionsRequest,
    ) -> PrimeResult<ListWebhookSubscriptionsResponse> {
        let path = format!("portfolios/{}/webhooks/subscriptions", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(include_disabled) = request.include_disabled {
            query_params.insert("include_disabled".to_string(), include_disabled.to_string());
        }
        if let Some(event_type_filter) = request.event_type_filter {
            query_params.insert("event_type_filter".to_string(), event_type_filter);
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves a specific webhook subscription by ID.
    pub async fn get_webhook_subscription(
        &self,
        request: GetWebhookSubscriptionRequest,
    ) -> PrimeResult<GetWebhookSubscriptionResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}",
            request.portfolio_id, request.subscription_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Partially updates a webhook subscription.
    pub async fn update_webhook_subscription(
        &self,
        request: UpdateWebhookSubscriptionRequest,
    ) -> PrimeResult<UpdateWebhookSubscriptionResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}",
            request.portfolio_id, request.subscription_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Patch, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Soft-deletes a webhook subscription.
    pub async fn delete_webhook_subscription(
        &self,
        request: DeleteWebhookSubscriptionRequest,
    ) -> PrimeResult<DeleteWebhookSubscriptionResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}",
            request.portfolio_id, request.subscription_id
        );
        let req = HttpRequest::new(HttpMethod::Delete, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Rotates the HMAC signing secret for a webhook subscription.
    pub async fn rotate_webhook_hmac_secret(
        &self,
        request: RotateWebhookHmacSecretRequest,
    ) -> PrimeResult<RotateWebhookHmacSecretResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}/rotate-hmac-secret",
            request.portfolio_id, request.subscription_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Sends a synthetic test delivery to a webhook subscription.
    pub async fn send_webhook_simulation(
        &self,
        request: SendWebhookSimulationRequest,
    ) -> PrimeResult<SendWebhookSimulationResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}/simulate",
            request.portfolio_id, request.subscription_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists delivery logs for a webhook subscription.
    pub async fn get_webhook_delivery_logs(
        &self,
        request: GetWebhookDeliveryLogsRequest,
    ) -> PrimeResult<GetWebhookDeliveryLogsResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}/deliveries",
            request.portfolio_id, request.subscription_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(status_filter) = request.status_filter {
            query_params.insert("status_filter".to_string(), status_filter.to_string());
        }
        if let Some(event_type_filter) = request.event_type_filter {
            query_params.insert("event_type_filter".to_string(), event_type_filter);
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists delivery attempts for a specific webhook event.
    pub async fn get_webhook_delivery_attempts(
        &self,
        request: GetWebhookDeliveryAttemptsRequest,
    ) -> PrimeResult<GetWebhookDeliveryAttemptsResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}/deliveries/{}/attempts",
            request.portfolio_id, request.subscription_id, request.event_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Replays a previously published webhook event.
    pub async fn replay_webhook_event(
        &self,
        request: ReplayWebhookEventRequest,
    ) -> PrimeResult<ReplayWebhookEventResponse> {
        let path = format!(
            "portfolios/{}/webhooks/events/{}/replay",
            request.portfolio_id, request.event_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves aggregate webhook delivery stats for a portfolio.
    pub async fn get_webhook_owner_stats(
        &self,
        request: GetWebhookOwnerStatsRequest,
    ) -> PrimeResult<GetWebhookOwnerStatsResponse> {
        let path = format!("portfolios/{}/webhooks/stats", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        if let Some(period) = request.period {
            let mut query_params = HashMap::new();
            query_params.insert("period".to_string(), period);
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Retrieves delivery stats for a specific webhook subscription.
    pub async fn get_webhook_subscription_stats(
        &self,
        request: GetWebhookSubscriptionStatsRequest,
    ) -> PrimeResult<GetWebhookSubscriptionStatsResponse> {
        let path = format!(
            "portfolios/{}/webhooks/subscriptions/{}/stats",
            request.portfolio_id, request.subscription_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        if let Some(period) = request.period {
            let mut query_params = HashMap::new();
            query_params.insert("period".to_string(), period);
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }

    /// Lists all supported webhook event types.
    pub async fn get_webhook_event_types(
        &self,
        _request: GetWebhookEventTypesRequest,
    ) -> PrimeResult<GetWebhookEventTypesResponse> {
        let req = HttpRequest::new(HttpMethod::Get, "webhooks/event-types")
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        Ok(resp.json().await?)
    }
}
