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
// #docs operationId: PrimeBeta_ListWebhookSubscriptions
// #docs operationName: List Webhook Subscriptions
use anyhow::Context;
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{ListWebhookSubscriptionsRequest, WebhooksService};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/list_webhook_subscriptions.rs
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = WebhooksService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").context("PORTFOLIO_ID env var required")?;

    let request = ListWebhookSubscriptionsRequest::new(&portfolio_id).with_include_disabled(false);
    match service.list_webhook_subscriptions(request).await {
        Ok(response) => println!("Webhook subscriptions: {response:#?}"),
        Err(e) => eprintln!("Failed to list webhook subscriptions: {e}"),
    }

    Ok(())
}
