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

use super::types::*;
use crate::client::PrimeClient;
use crate::error::{HttpError, PrimeResult};
use crate::types::generated::generated::{
    accept_quote_request::AcceptQuoteRequest as GeneratedAcceptQuoteRequest,
    accept_quote_response::AcceptQuoteResponse as GeneratedAcceptQuoteResponse,
    cancel_order_response::CancelOrderResponse as GeneratedCancelOrderResponse,
    create_order_request::CreateOrderRequest as GeneratedCreateOrderRequest,
    create_order_response::CreateOrderResponse as GeneratedCreateOrderResponse,
    edit_order_response::EditOrderResponse as GeneratedEditOrderResponse,
    get_open_orders_response::GetOpenOrdersResponse as GeneratedGetOpenOrdersResponse,
    get_order_edit_history_response::GetOrderEditHistoryResponse as GeneratedGetOrderEditHistoryResponse,
    get_order_fills_response::GetOrderFillsResponse as GeneratedGetOrderFillsResponse,
    get_order_response::GetOrderResponse as GeneratedGetOrderResponse,
    get_orders_response::GetOrdersResponse as GeneratedGetOrdersResponse,
    get_portfolio_fills_response::GetPortfolioFillsResponse as GeneratedGetPortfolioFillsResponse,
    order_preview_request::OrderPreviewRequest as GeneratedOrderPreviewRequest,
    post_order_preview_response::PostOrderPreviewResponse as GeneratedPostOrderPreviewResponse,
    quote_response::QuoteResponse as GeneratedQuoteResponse, rfq::Rfq as GeneratedRfq,
};
use crate::utils::QueryParams;

/// Service for interacting with order and quote endpoints.
#[derive(Clone)]
pub struct OrdersService {
    client: Arc<dyn HttpClient>,
}

impl OrdersService {
    /// Creates a new [`OrdersService`] with the given [`PrimeClient`].
    pub fn new(prime_client: PrimeClient) -> Self {
        Self {
            client: prime_client.into_http_client(),
        }
    }

    /// Lists orders for a portfolio.
    pub async fn list_orders(&self, request: ListOrdersRequest) -> PrimeResult<ListOrdersResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(statuses) = request.order_statuses {
            repeated_params.push_many("order_statuses", statuses);
        }
        if let Some(product_ids) = request.product_ids {
            repeated_params.push_many("product_ids", product_ids);
        }

        let path =
            repeated_params.append_to_path(&format!("portfolios/{}/orders", request.portfolio_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(order_type) = request.order_type {
            query_params.insert("order_type".to_string(), order_type.to_string());
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if let Some(order_side) = request.order_side {
            query_params.insert("order_side".to_string(), order_side.to_string());
        }
        if let Some(start_date) = request.start_date {
            query_params.insert("start_date".to_string(), start_date);
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetOrdersResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Gets an order by ID.
    pub async fn get_order(&self, request: GetOrderRequest) -> PrimeResult<GetOrderResponse> {
        let path = format!(
            "portfolios/{}/orders/{}",
            request.portfolio_id, request.order_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetOrderResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists open orders for a portfolio.
    pub async fn list_open_orders(
        &self,
        request: ListOpenOrdersRequest,
    ) -> PrimeResult<ListOpenOrdersResponse> {
        let mut repeated_params = QueryParams::new();
        if let Some(product_ids) = request.product_ids {
            repeated_params.push_many("product_ids", product_ids);
        }

        let path = repeated_params
            .append_to_path(&format!("portfolios/{}/open_orders", request.portfolio_id));
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(order_type) = request.order_type {
            query_params.insert("order_type".to_string(), order_type.to_string());
        }
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if let Some(start_date) = request.start_date {
            query_params.insert("start_date".to_string(), start_date);
        }
        if let Some(order_side) = request.order_side {
            query_params.insert("order_side".to_string(), order_side.to_string());
        }
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetOpenOrdersResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists fills for a portfolio.
    pub async fn list_portfolio_fills(
        &self,
        request: ListPortfolioFillsRequest,
    ) -> PrimeResult<ListPortfolioFillsResponse> {
        let path = format!("portfolios/{}/fills", request.portfolio_id);
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        query_params.insert("start_date".to_string(), request.start_date);
        if let Some(end_date) = request.end_date {
            query_params.insert("end_date".to_string(), end_date);
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetPortfolioFillsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Lists fills for a specific order.
    pub async fn list_order_fills(
        &self,
        request: ListOrderFillsRequest,
    ) -> PrimeResult<ListOrderFillsResponse> {
        let path = format!(
            "portfolios/{}/orders/{}/fills",
            request.portfolio_id, request.order_id
        );
        let mut req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let mut query_params = HashMap::new();
        if let Some(cursor) = request.cursor {
            query_params.insert("cursor".to_string(), cursor);
        }
        if let Some(limit) = request.limit {
            query_params.insert("limit".to_string(), limit.to_string());
        }
        if let Some(sort_direction) = request.sort_direction {
            query_params.insert("sort_direction".to_string(), sort_direction.to_string());
        }
        if !query_params.is_empty() {
            req = req.with_query_params(query_params);
        }

        let resp = self.client.execute(req).await?;
        let response: GeneratedGetOrderFillsResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Cancels an order by ID.
    pub async fn cancel_order(
        &self,
        request: CancelOrderRequest,
    ) -> PrimeResult<CancelOrderResponse> {
        let path = format!(
            "portfolios/{}/orders/{}/cancel",
            request.portfolio_id, request.order_id
        );
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;

        let resp = self.client.execute(req).await?;
        let response: GeneratedCancelOrderResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Creates a new order for a portfolio.
    pub async fn create_order(
        &self,
        request: CreateOrderRequest,
    ) -> PrimeResult<CreateOrderResponse> {
        let path = format!("portfolios/{}/order", request.portfolio_id);
        let body = GeneratedCreateOrderRequest::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);

        let resp = self.client.execute(req).await?;
        let response: GeneratedCreateOrderResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Previews an order without submitting it.
    pub async fn order_preview(
        &self,
        request: OrderPreviewRequest,
    ) -> PrimeResult<OrderPreviewResponse> {
        let path = format!("portfolios/{}/order_preview", request.portfolio_id);
        let body = GeneratedOrderPreviewRequest::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);

        let resp = self.client.execute(req).await?;
        let response: GeneratedPostOrderPreviewResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Creates a quote request (RFQ) for a portfolio.
    pub async fn create_quote_request(&self, request: RfqRequest) -> PrimeResult<RfqResponse> {
        let path = format!("portfolios/{}/rfq", request.portfolio_id);
        let body = GeneratedRfq::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);

        let resp = self.client.execute(req).await?;
        let response: GeneratedQuoteResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Accepts an RFQ quote.
    pub async fn accept_quote(
        &self,
        request: AcceptQuoteRequest,
    ) -> PrimeResult<AcceptQuoteResponse> {
        let path = format!("portfolios/{}/accept_quote", request.portfolio_id);
        let body = GeneratedAcceptQuoteRequest::from(&request);
        let json_body =
            serde_json::to_value(&body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Post, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedAcceptQuoteResponse = resp.json().await?;
        Ok(response.into())
    }

    /// Edits an existing open order.
    pub async fn edit_order(&self, request: EditOrderRequest) -> PrimeResult<EditOrderResponse> {
        let path = format!(
            "portfolios/{}/orders/{}/edit",
            request.portfolio_id, request.order_id
        );
        let json_body =
            serde_json::to_value(&request.body).map_err(|e| HttpError::Custom(e.to_string()))?;
        let req = HttpRequest::new(HttpMethod::Put, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?
            .with_json_body(json_body);
        let resp = self.client.execute(req).await?;
        let response: GeneratedEditOrderResponse = resp.json().await?;
        Ok(response)
    }

    /// Gets the edit history for an order.
    pub async fn get_order_edit_history(
        &self,
        request: GetOrderEditHistoryRequest,
    ) -> PrimeResult<GetOrderEditHistoryResponse> {
        let path = format!(
            "portfolios/{}/orders/{}/edit_history",
            request.portfolio_id, request.order_id
        );
        let req = HttpRequest::new(HttpMethod::Get, &path)
            .map_err(|e| HttpError::Custom(e.to_string()))?;
        let resp = self.client.execute(req).await?;
        let response: GeneratedGetOrderEditHistoryResponse = resp.json().await?;
        Ok(response)
    }
}
