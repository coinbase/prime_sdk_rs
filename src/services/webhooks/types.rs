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

use serde::{Deserialize, Serialize};

use crate::types::generated::generated::{
    create_webhook_subscription_request::CreateWebhookSubscriptionRequest as GeneratedCreateWebhookSubscriptionRequest,
    create_webhook_subscription_response::CreateWebhookSubscriptionResponse as GeneratedCreateWebhookSubscriptionResponse,
    get_webhook_delivery_attempts_response::GetWebhookDeliveryAttemptsResponse as GeneratedGetWebhookDeliveryAttemptsResponse,
    get_webhook_delivery_logs_response::GetWebhookDeliveryLogsResponse as GeneratedGetWebhookDeliveryLogsResponse,
    get_webhook_event_types_response::GetWebhookEventTypesResponse as GeneratedGetWebhookEventTypesResponse,
    get_webhook_owner_stats_response::GetWebhookOwnerStatsResponse as GeneratedGetWebhookOwnerStatsResponse,
    get_webhook_subscription_response::GetWebhookSubscriptionResponse as GeneratedGetWebhookSubscriptionResponse,
    get_webhook_subscription_stats_response::GetWebhookSubscriptionStatsResponse as GeneratedGetWebhookSubscriptionStatsResponse,
    list_webhook_subscriptions_response::ListWebhookSubscriptionsResponse as GeneratedListWebhookSubscriptionsResponse,
    replay_webhook_event_request::ReplayWebhookEventRequest as GeneratedReplayWebhookEventRequest,
    replay_webhook_event_response::ReplayWebhookEventResponse as GeneratedReplayWebhookEventResponse,
    rotate_webhook_hmac_secret_request::RotateWebhookHmacSecretRequest as GeneratedRotateWebhookHmacSecretRequest,
    rotate_webhook_hmac_secret_response::RotateWebhookHmacSecretResponse as GeneratedRotateWebhookHmacSecretResponse,
    send_webhook_simulation_request::SendWebhookSimulationRequest as GeneratedSendWebhookSimulationRequest,
    send_webhook_simulation_response::SendWebhookSimulationResponse as GeneratedSendWebhookSimulationResponse,
    update_webhook_subscription_request::UpdateWebhookSubscriptionRequest as GeneratedUpdateWebhookSubscriptionRequest,
    update_webhook_subscription_response::UpdateWebhookSubscriptionResponse as GeneratedUpdateWebhookSubscriptionResponse,
    webhook_delivery_status::WebhookDeliveryStatus,
};

// ============================================================================
// CREATE WEBHOOK SUBSCRIPTION
// ============================================================================

#[derive(Debug, Clone)]
pub struct CreateWebhookSubscriptionRequest {
    pub portfolio_id: String,
    pub body: GeneratedCreateWebhookSubscriptionRequest,
}

impl CreateWebhookSubscriptionRequest {
    pub fn new(
        portfolio_id: impl Into<String>,
        body: GeneratedCreateWebhookSubscriptionRequest,
    ) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            body,
        }
    }
}

pub type CreateWebhookSubscriptionResponse = GeneratedCreateWebhookSubscriptionResponse;

// ============================================================================
// LIST WEBHOOK SUBSCRIPTIONS
// ============================================================================

#[derive(Debug, Clone)]
pub struct ListWebhookSubscriptionsRequest {
    pub portfolio_id: String,
    pub include_disabled: Option<bool>,
    pub event_type_filter: Option<String>,
    pub cursor: Option<String>,
}

impl ListWebhookSubscriptionsRequest {
    pub fn new(portfolio_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            include_disabled: None,
            event_type_filter: None,
            cursor: None,
        }
    }

    pub fn with_include_disabled(mut self, include_disabled: bool) -> Self {
        self.include_disabled = Some(include_disabled);
        self
    }

    pub fn with_event_type_filter(mut self, event_type_filter: impl Into<String>) -> Self {
        self.event_type_filter = Some(event_type_filter.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }
}

pub type ListWebhookSubscriptionsResponse = GeneratedListWebhookSubscriptionsResponse;

// ============================================================================
// GET WEBHOOK SUBSCRIPTION
// ============================================================================

#[derive(Debug, Clone)]
pub struct GetWebhookSubscriptionRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
}

impl GetWebhookSubscriptionRequest {
    pub fn new(portfolio_id: impl Into<String>, subscription_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
        }
    }
}

pub type GetWebhookSubscriptionResponse = GeneratedGetWebhookSubscriptionResponse;

// ============================================================================
// UPDATE WEBHOOK SUBSCRIPTION
// ============================================================================

#[derive(Debug, Clone)]
pub struct UpdateWebhookSubscriptionRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
    pub body: GeneratedUpdateWebhookSubscriptionRequest,
}

impl UpdateWebhookSubscriptionRequest {
    pub fn new(
        portfolio_id: impl Into<String>,
        subscription_id: impl Into<String>,
        body: GeneratedUpdateWebhookSubscriptionRequest,
    ) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
            body,
        }
    }
}

pub type UpdateWebhookSubscriptionResponse = GeneratedUpdateWebhookSubscriptionResponse;

// ============================================================================
// DELETE WEBHOOK SUBSCRIPTION
// ============================================================================

#[derive(Debug, Clone)]
pub struct DeleteWebhookSubscriptionRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
}

impl DeleteWebhookSubscriptionRequest {
    pub fn new(portfolio_id: impl Into<String>, subscription_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
        }
    }
}

/// Confirms that the webhook subscription was soft-deleted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteWebhookSubscriptionResponse {}

// ============================================================================
// ROTATE WEBHOOK HMAC SECRET
// ============================================================================

#[derive(Debug, Clone)]
pub struct RotateWebhookHmacSecretRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
    pub body: GeneratedRotateWebhookHmacSecretRequest,
}

impl RotateWebhookHmacSecretRequest {
    pub fn new(portfolio_id: impl Into<String>, subscription_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
            body: GeneratedRotateWebhookHmacSecretRequest::new(),
        }
    }

    pub fn with_revoke_previous_immediately(mut self, revoke_previous_immediately: bool) -> Self {
        self.body.revoke_previous_immediately = Some(revoke_previous_immediately);
        self
    }

    pub fn with_body(mut self, body: GeneratedRotateWebhookHmacSecretRequest) -> Self {
        self.body = body;
        self
    }
}

pub type RotateWebhookHmacSecretResponse = GeneratedRotateWebhookHmacSecretResponse;

// ============================================================================
// SEND WEBHOOK SIMULATION
// ============================================================================

#[derive(Debug, Clone)]
pub struct SendWebhookSimulationRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
    pub body: GeneratedSendWebhookSimulationRequest,
}

impl SendWebhookSimulationRequest {
    pub fn new(
        portfolio_id: impl Into<String>,
        subscription_id: impl Into<String>,
        event_type: impl Into<String>,
    ) -> Self {
        let mut body = GeneratedSendWebhookSimulationRequest::new();
        body.event_type = Some(event_type.into());
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
            body,
        }
    }
}

pub type SendWebhookSimulationResponse = GeneratedSendWebhookSimulationResponse;

// ============================================================================
// GET WEBHOOK DELIVERY LOGS
// ============================================================================

#[derive(Debug, Clone)]
pub struct GetWebhookDeliveryLogsRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
    pub status_filter: Option<WebhookDeliveryStatus>,
    pub event_type_filter: Option<String>,
    pub cursor: Option<String>,
}

impl GetWebhookDeliveryLogsRequest {
    pub fn new(portfolio_id: impl Into<String>, subscription_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
            status_filter: None,
            event_type_filter: None,
            cursor: None,
        }
    }

    pub fn with_status_filter(mut self, status_filter: WebhookDeliveryStatus) -> Self {
        self.status_filter = Some(status_filter);
        self
    }

    pub fn with_event_type_filter(mut self, event_type_filter: impl Into<String>) -> Self {
        self.event_type_filter = Some(event_type_filter.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }
}

pub type GetWebhookDeliveryLogsResponse = GeneratedGetWebhookDeliveryLogsResponse;

// ============================================================================
// GET WEBHOOK DELIVERY ATTEMPTS
// ============================================================================

#[derive(Debug, Clone)]
pub struct GetWebhookDeliveryAttemptsRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
    pub event_id: String,
}

impl GetWebhookDeliveryAttemptsRequest {
    pub fn new(
        portfolio_id: impl Into<String>,
        subscription_id: impl Into<String>,
        event_id: impl Into<String>,
    ) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
            event_id: event_id.into(),
        }
    }
}

pub type GetWebhookDeliveryAttemptsResponse = GeneratedGetWebhookDeliveryAttemptsResponse;

// ============================================================================
// REPLAY WEBHOOK EVENT
// ============================================================================

#[derive(Debug, Clone)]
pub struct ReplayWebhookEventRequest {
    pub portfolio_id: String,
    pub event_id: String,
    pub body: GeneratedReplayWebhookEventRequest,
}

impl ReplayWebhookEventRequest {
    pub fn new(portfolio_id: impl Into<String>, event_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            event_id: event_id.into(),
            body: GeneratedReplayWebhookEventRequest::new(),
        }
    }

    pub fn with_subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.body.subscription_id = Some(subscription_id.into());
        self
    }

    pub fn with_body(mut self, body: GeneratedReplayWebhookEventRequest) -> Self {
        self.body = body;
        self
    }
}

pub type ReplayWebhookEventResponse = GeneratedReplayWebhookEventResponse;

// ============================================================================
// GET WEBHOOK OWNER STATS
// ============================================================================

#[derive(Debug, Clone)]
pub struct GetWebhookOwnerStatsRequest {
    pub portfolio_id: String,
    pub period: Option<String>,
}

impl GetWebhookOwnerStatsRequest {
    pub fn new(portfolio_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            period: None,
        }
    }

    pub fn with_period(mut self, period: impl Into<String>) -> Self {
        self.period = Some(period.into());
        self
    }
}

pub type GetWebhookOwnerStatsResponse = GeneratedGetWebhookOwnerStatsResponse;

// ============================================================================
// GET WEBHOOK SUBSCRIPTION STATS
// ============================================================================

#[derive(Debug, Clone)]
pub struct GetWebhookSubscriptionStatsRequest {
    pub portfolio_id: String,
    pub subscription_id: String,
    pub period: Option<String>,
}

impl GetWebhookSubscriptionStatsRequest {
    pub fn new(portfolio_id: impl Into<String>, subscription_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            subscription_id: subscription_id.into(),
            period: None,
        }
    }

    pub fn with_period(mut self, period: impl Into<String>) -> Self {
        self.period = Some(period.into());
        self
    }
}

pub type GetWebhookSubscriptionStatsResponse = GeneratedGetWebhookSubscriptionStatsResponse;

// ============================================================================
// GET WEBHOOK EVENT TYPES
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct GetWebhookEventTypesRequest;

impl GetWebhookEventTypesRequest {
    pub fn new() -> Self {
        Self
    }
}

pub type GetWebhookEventTypesResponse = GeneratedGetWebhookEventTypesResponse;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webhook_request_builders_populate_body_and_filters() {
        let rotate = RotateWebhookHmacSecretRequest::new("portfolio-1", "sub-1")
            .with_revoke_previous_immediately(true);
        assert_eq!(rotate.body.revoke_previous_immediately, Some(true));

        let replay =
            ReplayWebhookEventRequest::new("portfolio-1", "evt-1").with_subscription_id("sub-1");
        assert_eq!(replay.body.subscription_id.as_deref(), Some("sub-1"));

        let logs = GetWebhookDeliveryLogsRequest::new("portfolio-1", "sub-1")
            .with_status_filter(WebhookDeliveryStatus::WebhookDeliveryStatusFailed)
            .with_event_type_filter("order.filled")
            .with_cursor("cur-1");
        assert_eq!(
            logs.status_filter,
            Some(WebhookDeliveryStatus::WebhookDeliveryStatusFailed)
        );
        assert_eq!(logs.event_type_filter.as_deref(), Some("order.filled"));
        assert_eq!(logs.cursor.as_deref(), Some("cur-1"));
    }
}
