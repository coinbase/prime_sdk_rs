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
// #docs operationId: PrimeRESTAPI_RotateAPIKey
// #docs operationName: Rotate API Key
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::api_keys::{ApiKeysService, RotateApiKeyRequest};

/**
 * Usage:
 * ./run_example.sh examples/api_keys/rotate_api_key.rs
 * ./run_example.sh examples/api_keys/rotate_api_key.rs -- --log-response
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let log_response = std::env::args().skip(1).any(|arg| arg == "--log-response");

    let prime_client = PrimeClient::new()?;
    let service = ApiKeysService::new(prime_client);

    let request = RotateApiKeyRequest::new().with_duration_seconds(3600);
    match service.rotate_api_key(request).await {
        Ok(response) => {
            println!(
                "API key rotation initiated (activity_id: {:?}, encrypted_credentials_present: {})",
                response.activity_id,
                response.encrypted_credentials.is_some(),
            );
            if log_response {
                println!("Full response: {response:#?}");
            } else {
                println!(
                    "Encrypted credentials omitted by default; pass --log-response to print the full response."
                );
            }
        }
        Err(e) => eprintln!("Failed to rotate API key: {e}"),
    }

    Ok(())
}
