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
// #docs operationId: PrimeBeta_SendWebhookSimulation
// #docs operationName: Send Webhook Simulation
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{SendWebhookSimulationRequest, WebhooksService};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/send_webhook_simulation.rs -- <subscription_id> [event_type]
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
    let event_type = env::args()
        .nth(2)
        .unwrap_or_else(|| "order.filled".to_string());

    let request = SendWebhookSimulationRequest::new(&portfolio_id, &subscription_id, event_type);
    match service.send_webhook_simulation(request).await {
        Ok(response) => println!("Webhook simulation sent: {response:#?}"),
        Err(e) => eprintln!("Failed to send webhook simulation: {e}"),
    }

    Ok(())
}
