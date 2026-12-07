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
// #docs operationId: PrimeBeta_ReplayWebhookEvent
// #docs operationName: Replay Webhook Event
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{ReplayWebhookEventRequest, WebhooksService};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/replay_webhook_event.rs -- <event_id> [subscription_id]
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = WebhooksService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").map_err(|_| anyhow::anyhow!("PORTFOLIO_ID env var required"))?;
    let event_id = env::args()
        .nth(1)
        .or_else(|| env::var("EVENT_ID").ok())
        .ok_or_else(|| anyhow::anyhow!("EVENT_ID required as CLI arg or env var"))?;

    let mut request = ReplayWebhookEventRequest::new(&portfolio_id, &event_id);
    if let Some(subscription_id) = env::args().nth(2) {
        request = request.with_subscription_id(subscription_id);
    }

    match service.replay_webhook_event(request).await {
        Ok(response) => println!("Webhook event replayed: {response:#?}"),
        Err(e) => eprintln!("Failed to replay webhook event: {e}"),
    }

    Ok(())
}
