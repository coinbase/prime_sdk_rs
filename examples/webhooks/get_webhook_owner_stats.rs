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
// #docs operationId: PrimeBeta_GetWebhookOwnerStats
// #docs operationName: Get Webhook Owner Stats
use anyhow::Context;
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{GetWebhookOwnerStatsRequest, WebhooksService};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/get_webhook_owner_stats.rs
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = WebhooksService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").context("PORTFOLIO_ID env var required")?;

    let request = GetWebhookOwnerStatsRequest::new(&portfolio_id).with_period("24h");
    match service.get_webhook_owner_stats(request).await {
        Ok(response) => println!("Webhook owner stats: {response:#?}"),
        Err(e) => eprintln!("Failed to get webhook owner stats: {e}"),
    }

    Ok(())
}
