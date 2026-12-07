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
// #docs operationId: PrimeBeta_CreateWebhookSubscription
// #docs operationName: Create Webhook Subscription
use anyhow::Context;
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{CreateWebhookSubscriptionRequest, WebhooksService};
use prime_sdk_rs::types::generated::generated::create_webhook_subscription_request::CreateWebhookSubscriptionRequest as CreateWebhookSubscriptionBody;
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/create_webhook_subscription.rs -- <target_url>
 * ./run_example.sh examples/webhooks/create_webhook_subscription.rs -- <target_url> --log-response
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let args: Vec<String> = env::args().skip(1).collect();
    let log_response = args.iter().any(|arg| arg == "--log-response");

    let prime_client = PrimeClient::new()?;
    let service = WebhooksService::new(prime_client);
    let portfolio_id = env::var("PORTFOLIO_ID").context("PORTFOLIO_ID env var required")?;
    let target_url = args
        .iter()
        .find(|arg| !arg.starts_with("--"))
        .cloned()
        .unwrap_or_else(|| "https://example.com/webhooks/prime".to_string());

    let mut body = CreateWebhookSubscriptionBody::new();
    body.target_url = Some(target_url);
    body.event_types = Some(vec!["order.filled".to_string()]);
    body.description = Some("Example webhook subscription".to_string());

    let request = CreateWebhookSubscriptionRequest::new(&portfolio_id, body);
    match service.create_webhook_subscription(request).await {
        Ok(response) => {
            println!(
                "Created webhook subscription (subscription: {:#?}, hmac_secret_present: {})",
                response.subscription,
                response.hmac_secret.is_some(),
            );
            if log_response {
                println!("Full response: {response:#?}");
            } else {
                println!(
                    "HMAC secret omitted by default; pass --log-response to print the full response."
                );
            }
        }
        Err(e) => eprintln!("Failed to create webhook subscription: {e}"),
    }

    Ok(())
}
