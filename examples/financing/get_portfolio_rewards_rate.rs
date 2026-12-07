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
// #docs operationId: PrimeBeta_GetPortfolioRewardsRate
// #docs operationName: Get Portfolio Rewards Rate
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::financing::{FinancingService, GetPortfolioRewardsRateRequest};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/financing/get_portfolio_rewards_rate.rs
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = FinancingService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").map_err(|_| anyhow::anyhow!("PORTFOLIO_ID env var required"))?;

    let request = GetPortfolioRewardsRateRequest::new(&portfolio_id);
    match service.get_portfolio_rewards_rate(request).await {
        Ok(response) => println!("Portfolio rewards rate: {response:#?}"),
        Err(e) => eprintln!("Failed to get portfolio rewards rate: {e}"),
    }

    Ok(())
}
