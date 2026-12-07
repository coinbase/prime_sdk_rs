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
// #docs operationId: PrimeBeta_UpdateWebhookSubscription
// #docs operationName: Update Webhook Subscription
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{UpdateWebhookSubscriptionRequest, WebhooksService};
use prime_sdk_rs::types::generated::generated::update_webhook_subscription_request::UpdateWebhookSubscriptionRequest as UpdateWebhookSubscriptionBody;
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/update_webhook_subscription.rs -- <subscription_id>
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = WebhooksService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").map_err(|_| anyhow::anyhow!("PORTFOLIO_ID env var required"))?;
    let subscription_id = env::args()
        .nth(1)
        .or_else(|| env::var("SUBSCRIPTION_ID").ok())
        .ok_or_else(|| anyhow::anyhow!("SUBSCRIPTION_ID required as CLI arg or env var"))?;

    let mut body = UpdateWebhookSubscriptionBody::new();
    body.description = Some("Updated webhook description".to_string());
    body.update_mask = Some("description".to_string());

    let request = UpdateWebhookSubscriptionRequest::new(&portfolio_id, &subscription_id, body);
    match service.update_webhook_subscription(request).await {
        Ok(response) => println!("Updated webhook subscription: {response:#?}"),
        Err(e) => eprintln!("Failed to update webhook subscription: {e}"),
    }

    Ok(())
}
