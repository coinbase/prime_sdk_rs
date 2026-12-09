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
use std::collections::HashMap;
use std::sync::Arc;

use core_rs::http_client::HttpClient;
use core_rs::http_method::HttpMethod;
use core_rs::http_request::HttpRequest;

use super::types::{ListInvoicesRequest, ListInvoicesResponse};
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::get_invoices_response::GetInvoicesResponse as GeneratedGetInvoicesResponse;
use crate::utils::QueryParams;

/// Service for managing invoices.
#[derive(Clone)]
pub struct InvoiceService {
    client: Arc<dyn HttpClient>,
}

impl InvoiceService {
    /// Creates a new [`InvoiceService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists invoices for an entity.
    pub async fn list_invoices(
        &self,
        request: ListInvoicesRequest,
    ) -> PrimeResult<ListInvoicesResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(states) = request.states
            && !states.is_empty()
        {
            repeated_params.push_many("states", states);
        } else if let Some(state) = request.state {
            repeated_params.push("states", state.to_string());
        }

        let path =
            repeated_params.append_to_path(&format!("entities/{}/invoices", request.entity_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        if let Some(year) = request.billing_year.or(request.year) {
            query_params.insert("billing_year".to_string(), year.to_string());
        }
        if let Some(billing_month) = request.billing_month {
            query_params.insert("billing_month".to_string(), billing_month.to_string());
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }

        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetInvoicesResponse = resp.json().await?;
        Ok(response.into())
    }
}
