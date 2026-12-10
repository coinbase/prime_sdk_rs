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
// #docs operationId: PrimeRESTAPI_GetDerivativePositions
// #docs operationName: Get Derivative Positions
use anyhow::Context;
use prime_sdk_rs::PrimeClient;
use prime_sdk_rs::services::futures::{FuturesService, GetDerivativePositionsRequest};
use std::env;

/**
 * Usage:
 * ./run_example.sh examples/futures/get_derivative_positions.rs -- [product_id]
 */
#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let prime_client = PrimeClient::new()?;
    let service = FuturesService::new(prime_client);
    let portfolio_id =
        env::var("PORTFOLIO_ID").context("PORTFOLIO_ID env var required")?;

    let mut request = GetDerivativePositionsRequest::new(&portfolio_id);
    if let Some(product_id) = env::args().nth(1) {
        request = request.with_product_id(product_id);
    }

    match service.get_derivative_positions(request).await {
        Ok(response) => println!("Derivative positions: {response:#?}"),
        Err(e) => eprintln!("Failed to get derivative positions: {e}"),
    }

    Ok(())
}
