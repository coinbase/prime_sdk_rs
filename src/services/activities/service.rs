/**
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
use std::collections::HashMap;
use std::sync::Arc;

use core_rs::http_client::HttpClient;
use core_rs::http_method::HttpMethod;
use core_rs::http_request::HttpRequest;

use super::types::{
    GetActivityRequest, GetPortfolioActivityRequest, ListEntityActivitiesRequest,
    ListEntityActivitiesResponse, ListPortfolioActivitiesRequest, ListPortfolioActivitiesResponse,
};
use crate::client::PrimeClient;
use crate::constants::DEFAULT_LIMIT;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    get_activity_response::GetActivityResponse,
    get_entity_activities_response::GetEntityActivitiesResponse,
    get_portfolio_activities_response::GetPortfolioActivitiesResponse,
};
use crate::utils::{PaginationParams, QueryParams};

/// Service for interacting with activity-related endpoints.
#[derive(Clone)]
pub struct ActivitiesService {
    client: Arc<dyn HttpClient>,
}

impl ActivitiesService {
    /// Creates a new [`ActivitiesService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Gets an activity by its ID.
    ///
    /// Retrieves both portfolio and entity activities when passed the appropriate API key.
    pub async fn get_activity(
        &self,
        request: GetActivityRequest,
    ) -> PrimeResult<GetActivityResponse> {
        let path = format!("activities/{}", request.activity_id);
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let resp = self.client.execute(req).await?;
        let response: GetActivityResponse = resp.json().await?;
        Ok(response)
    }

    /// Gets a specific activity for a portfolio.
    pub async fn get_portfolio_activity(
        &self,
        request: GetPortfolioActivityRequest,
    ) -> PrimeResult<GetActivityResponse> {
        let path = format!(
            "portfolios/{}/activities/{}",
            request.portfolio_id, request.activity_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let resp = self.client.execute(req).await?;
        let response: GetActivityResponse = resp.json().await?;
        Ok(response)
    }

    /// Lists all activities associated with a given entity.
    pub async fn list_entity_activities(
        &self,
        request: ListEntityActivitiesRequest,
    ) -> PrimeResult<ListEntityActivitiesResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(symbols) = request.pagination.symbols {
            repeated_params.push_many("symbols", symbols);
        }
        if let Some(categories) = request.pagination.categories {
            repeated_params.push_many("categories", categories);
        }
        if let Some(statuses) = request.pagination.statuses {
            repeated_params.push_many("statuses", statuses);
        }

        let path =
            repeated_params.append_to_path(&format!("entities/{}/activities", request.entity_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        let mut pagination =
            PaginationParams::new()
                .with_limit(request.pagination.limit.unwrap_or(DEFAULT_LIMIT))
                .with_sort_direction(request.pagination.sort_direction.as_ref().map_or(
                    "DESC",
                    |sd| match sd {
                        crate::SortDirection::Desc => "DESC",
                        crate::SortDirection::Asc => "ASC",
                    },
                ));

        if let Some(cursor) = request.pagination.cursor
            && !cursor.is_empty()
        {
            pagination = pagination.with_cursor(cursor);
        }

        pagination.add_to_query_params(&mut query_params);

        if let Some(level) = request.activity_level {
            query_params.insert("activity_level".to_string(), level.to_string());
        }
        if let Some(start) = request
            .pagination
            .start_time
            .or(request.pagination.start_date)
        {
            query_params.insert("start_time".to_string(), start);
        }
        if let Some(end) = request.pagination.end_time.or(request.pagination.end_date) {
            query_params.insert("end_time".to_string(), end);
        }
        if let Some(unified) = request.pagination.get_network_unified_activities {
            query_params.insert(
                "get_network_unified_activities".to_string(),
                unified.to_string(),
            );
        }

        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GetEntityActivitiesResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists all activities associated with a given portfolio.
    pub async fn list_portfolio_activities(
        &self,
        request: ListPortfolioActivitiesRequest,
    ) -> PrimeResult<ListPortfolioActivitiesResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(symbols) = request.pagination.symbols {
            repeated_params.push_many("symbols", symbols);
        }
        if let Some(categories) = request.pagination.categories {
            repeated_params.push_many("categories", categories);
        }
        if let Some(statuses) = request.pagination.statuses {
            repeated_params.push_many("statuses", statuses);
        }

        let path = repeated_params
            .append_to_path(&format!("portfolios/{}/activities", request.portfolio_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let mut query_params = HashMap::new();
        let mut pagination =
            PaginationParams::new()
                .with_limit(request.pagination.limit.unwrap_or(DEFAULT_LIMIT))
                .with_sort_direction(request.pagination.sort_direction.as_ref().map_or(
                    "DESC",
                    |sd| match sd {
                        crate::SortDirection::Desc => "DESC",
                        crate::SortDirection::Asc => "ASC",
                    },
                ));

        if let Some(cursor) = request.pagination.cursor
            && !cursor.is_empty()
        {
            pagination = pagination.with_cursor(cursor);
        }

        pagination.add_to_query_params(&mut query_params);

        if let Some(start) = request
            .pagination
            .start_time
            .or(request.pagination.start_date)
        {
            query_params.insert("start_time".to_string(), start);
        }
        if let Some(end) = request.pagination.end_time.or(request.pagination.end_date) {
            query_params.insert("end_time".to_string(), end);
        }
        if let Some(unified) = request.pagination.get_network_unified_activities {
            query_params.insert(
                "get_network_unified_activities".to_string(),
                unified.to_string(),
            );
        }

        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GetPortfolioActivitiesResponse = resp.json().await?;
        Ok(response.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use core_rs::error::HttpResult;
    use core_rs::http_response::HttpResponse;
    use std::sync::Mutex;

    struct CapturingHttpClient {
        captured_path: Mutex<Option<String>>,
    }

    impl CapturingHttpClient {
        fn new() -> Self {
            Self {
                captured_path: Mutex::new(None),
            }
        }
    }

    #[async_trait]
    impl HttpClient for CapturingHttpClient {
        async fn execute(&self, request: HttpRequest) -> HttpResult<HttpResponse> {
            *self.captured_path.lock().expect("lock poisoned") = request.path;
            Err(HttpError::Custom("captured".to_string()))
        }
    }

    #[tokio::test]
    async fn list_entity_activities_encodes_repeated_query_keys() {
        let http = Arc::new(CapturingHttpClient::new());
        let service = ActivitiesService::new(PrimeClient::from_http_client(http.clone()));

        let request = ListEntityActivitiesRequest::new("ent-1")
            .with_symbols(vec!["ETH".to_string(), "BTC".to_string()]);
        let _ = service.list_entity_activities(request).await;

        let captured = http.captured_path.lock().expect("lock poisoned").clone();
        assert_eq!(
            captured.as_deref(),
            Some("entities/ent-1/activities?symbols=ETH&symbols=BTC")
        );
    }

    #[tokio::test]
    async fn list_portfolio_activities_encodes_repeated_query_keys() {
        let http = Arc::new(CapturingHttpClient::new());
        let service = ActivitiesService::new(PrimeClient::from_http_client(http.clone()));

        let request = ListPortfolioActivitiesRequest::new("port-1")
            .with_symbols(vec!["ETH".to_string(), "BTC".to_string()]);
        let _ = service.list_portfolio_activities(request).await;

        let captured = http.captured_path.lock().expect("lock poisoned").clone();
        assert_eq!(
            captured.as_deref(),
            Some("portfolios/port-1/activities?symbols=ETH&symbols=BTC")
        );
    }
}
