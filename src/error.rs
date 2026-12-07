/*
 * Copyright 2025-present Coinbase Global, Inc.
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

//! Error types for the Coinbase Prime SDK.

pub use core_rs::error::*;

/// Errors returned when initializing [`crate::PrimeClient`] or loading API credentials.
#[derive(Debug, thiserror::Error)]
pub enum PrimeError {
    /// A required environment variable was not set.
    #[error("environment variable `{0}` not found")]
    MissingEnvVar(&'static str),
    /// The `PRIME_CREDENTIALS` environment variable did not contain valid credentials JSON.
    #[error("failed to parse PRIME_CREDENTIALS JSON: {0}")]
    InvalidCredentials(#[from] serde_json::Error),
    /// An HTTP or transport error propagated from `core_rs`.
    #[error(transparent)]
    Http(#[from] HttpError),
}
