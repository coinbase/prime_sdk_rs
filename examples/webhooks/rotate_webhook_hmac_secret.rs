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
// #docs operationId: PrimeBeta_RotateWebhookHMACSecret
// #docs operationName: Rotate Webhook HMAC Secret
use anyhow::Context;
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::webhooks::{RotateWebhookHmacSecretRequest, WebhooksService};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/webhooks/rotate_webhook_hmac_secret.rs -- <subscription_id>
 * ./run_example.sh examples/webhooks/rotate_webhook_hmac_secret.rs -- <subscription_id> --log-response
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
    let subscription_id = args
        .iter()
        .find(|arg| !arg.starts_with("--"))
        .cloned()
        .or_else(|| env::var("SUBSCRIPTION_ID").ok())
        .context("SUBSCRIPTION_ID required as CLI arg or env var")?;

    let request = RotateWebhookHmacSecretRequest::new(&portfolio_id, &subscription_id)
        .with_revoke_previous_immediately(false);
    match service.rotate_webhook_hmac_secret(request).await {
        Ok(response) => {
            println!(
                "Rotated webhook HMAC secret (subscription: {:#?}, previous_secret_expires_at: {:?}, hmac_secret_present: {})",
                response.subscription,
                response.previous_secret_expires_at,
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
        Err(e) => eprintln!("Failed to rotate webhook HMAC secret: {e}"),
    }

    Ok(())
}
