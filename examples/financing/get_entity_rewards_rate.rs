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
// #docs operationId: PrimeBeta_GetEntityRewardsRate
// #docs operationName: Get Entity Rewards Rate
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::financing::{FinancingService, GetEntityRewardsRateRequest};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/financing/get_entity_rewards_rate.rs
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = FinancingService::new(prime_client);
    let entity_id = env::var("ENTITY_ID").map_err(|_| anyhow::anyhow!("ENTITY_ID env var required"))?;

    let request = GetEntityRewardsRateRequest::new(&entity_id);
    match service.get_entity_rewards_rate(request).await {
        Ok(response) => println!("Entity rewards rate: {response:#?}"),
        Err(e) => eprintln!("Failed to get entity rewards rate: {e}"),
    }

    Ok(())
}
