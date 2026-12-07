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
// #docs operationId: PrimeRESTAPI_GetDerivativesCurrencySummary
// #docs operationName: Get Derivatives Currency Summary
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::futures::{FuturesService, GetDerivativesCurrencySummaryRequest};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/futures/get_derivatives_currency_summary.rs
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = FuturesService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").map_err(|_| anyhow::anyhow!("PORTFOLIO_ID env var required"))?;

    let request = GetDerivativesCurrencySummaryRequest::new(&portfolio_id);
    match service.get_derivatives_currency_summary(request).await {
        Ok(response) => println!("Derivatives currency summary: {response:#?}"),
        Err(e) => eprintln!("Failed to get derivatives currency summary: {e}"),
    }

    Ok(())
}
