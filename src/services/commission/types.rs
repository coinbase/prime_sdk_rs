/**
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
use crate::types::generated::generated::{
    commission::Commission,
    get_portfolio_commission_response::GetPortfolioCommissionResponse as GeneratedGetPortfolioCommissionResponse,
};

// ============================================================================
// REQUEST STRUCTS
// ============================================================================

/// Request to get portfolio commission
#[derive(Debug, Clone)]
pub struct GetPortfolioCommissionRequest {
    pub portfolio_id: String,
    pub product_id: Option<String>,
}

impl GetPortfolioCommissionRequest {
    /// Create a new request to get portfolio commission
    pub fn new(portfolio_id: impl Into<String>) -> Self {
        Self {
            portfolio_id: portfolio_id.into(),
            product_id: None,
        }
    }

    /// Set the product ID for specific trading pair commission
    pub fn with_product_id(mut self, product_id: impl Into<String>) -> Self {
        self.product_id = Some(product_id.into());
        self
    }
}

// ============================================================================
// RESPONSE STRUCTS
// ============================================================================

/// Response for getting portfolio commission
#[derive(Debug, Clone)]
pub struct GetPortfolioCommissionResponse {
    pub commission: Commission,
}

impl GetPortfolioCommissionResponse {
    /// Get the commission configuration
    pub fn commission(&self) -> &Commission {
        &self.commission
    }

    /// Get the commission type (all_in or cost_plus)
    pub fn commission_type(&self) -> Option<&str> {
        self.commission.r#type.as_deref()
    }

    /// Get the commission rate
    pub fn rate(&self) -> Option<&str> {
        self.commission.rate.as_deref()
    }

    /// Get the trading volume
    pub fn trading_volume(&self) -> Option<&str> {
        self.commission.trading_volume.as_deref()
    }
}

impl From<GeneratedGetPortfolioCommissionResponse> for GetPortfolioCommissionResponse {
    fn from(response: GeneratedGetPortfolioCommissionResponse) -> Self {
        Self {
            commission: response.commission.map(|c| *c).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_generated_response_with_commission_preserves_fields() {
        let generated = GeneratedGetPortfolioCommissionResponse {
            commission: Some(Box::new(Commission {
                r#type: Some("all_in".to_string()),
                rate: Some("0.0015".to_string()),
                trading_volume: Some("1000000".to_string()),
            })),
        };

        let response = GetPortfolioCommissionResponse::from(generated);
        assert_eq!(response.commission_type(), Some("all_in"));
        assert_eq!(response.rate(), Some("0.0015"));
        assert_eq!(response.trading_volume(), Some("1000000"));
    }

    #[test]
    fn from_generated_response_without_commission_defaults_safely() {
        let generated = GeneratedGetPortfolioCommissionResponse { commission: None };

        let response = GetPortfolioCommissionResponse::from(generated);
        assert_eq!(response.commission_type(), None);
        assert_eq!(response.rate(), None);
        assert_eq!(response.trading_volume(), None);
    }
}
