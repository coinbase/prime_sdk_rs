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

//! Query parameter builder supporting repeated keys for Coinbase Prime API endpoints.

use core_rs::http_url::HttpUrl;

/// Ordered list of URL query parameter pairs that supports repeated keys
/// (for example, `symbols=ETH&symbols=BTC`) as required by the Coinbase Prime API.
///
/// `core_rs::http_request::HttpRequest::query_params` stores query parameters in a
/// `HashMap<String, String>`, which cannot represent repeated keys. Encoding repeated
/// parameters onto the request path lets `HttpUrl::join` preserve every duplicate key
/// while keeping `url.path()` (used for HMAC request signing) free of query parameters.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct QueryParams {
    pairs: Vec<(String, String)>,
}

impl QueryParams {
    /// Creates an empty [`QueryParams`] builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a single `(key, value)` query parameter pair.
    pub fn push(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.pairs.push((key.into(), value.into()));
    }

    /// Appends each element of `values` under the same repeated `key`.
    pub fn push_many<I, V>(&mut self, key: &str, values: I)
    where
        I: IntoIterator<Item = V>,
        V: ToString,
    {
        for value in values {
            self.pairs.push((key.to_string(), value.to_string()));
        }
    }

    /// Returns `true` if no query parameters have been added.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// Encodes all pairs using `application/x-www-form-urlencoded` percent-encoding
    /// and appends them to `path`.
    pub fn append_to_path(&self, path: &str) -> String {
        if self.pairs.is_empty() {
            return path.to_string();
        }

        let mut url = HttpUrl::parse("https://placeholder.invalid")
            .expect("static placeholder URL is valid")
            .0;
        {
            let mut pairs = url.query_pairs_mut();
            for (k, v) in &self.pairs {
                pairs.append_pair(k, v);
            }
        }

        match url.query() {
            Some(query) if path.contains('?') => format!("{path}&{query}"),
            Some(query) => format!("{path}?{query}"),
            None => path.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::API_BASE_PATH;

    #[test]
    fn empty_params_leave_path_unchanged() {
        let params = QueryParams::new();
        assert!(params.is_empty());
        assert_eq!(
            params.append_to_path("entities/123/activities"),
            "entities/123/activities"
        );
    }

    #[test]
    fn repeated_keys_are_encoded_as_separate_pairs() {
        let mut params = QueryParams::new();
        params.push_many("symbols", ["ETH", "BTC"]);

        assert_eq!(
            params.append_to_path("entities/123/activities"),
            "entities/123/activities?symbols=ETH&symbols=BTC"
        );
    }

    #[test]
    fn multiple_repeated_keys_preserve_order() {
        let mut params = QueryParams::new();
        params.push_many("symbols", ["ETH", "BTC"]);
        params.push_many(
            "categories",
            ["ACTIVITY_CATEGORY_ORDER", "ACTIVITY_CATEGORY_TRANSACTION"],
        );

        assert_eq!(
            params.append_to_path("entities/123/activities"),
            "entities/123/activities?symbols=ETH&symbols=BTC&categories=ACTIVITY_CATEGORY_ORDER&categories=ACTIVITY_CATEGORY_TRANSACTION"
        );
    }

    #[test]
    fn percent_encodes_reserved_characters() {
        let mut params = QueryParams::new();
        params.push_many("symbols", ["ETH/USD", "BTC&USD"]);

        assert_eq!(
            params.append_to_path("portfolios/p1/balances"),
            "portfolios/p1/balances?symbols=ETH%2FUSD&symbols=BTC%26USD"
        );
    }

    #[test]
    fn appends_with_ampersand_when_path_already_has_query() {
        let mut params = QueryParams::new();
        params.push_many("symbols", ["ETH", "BTC"]);

        assert_eq!(
            params.append_to_path("entities/123/activities?limit=50"),
            "entities/123/activities?limit=50&symbols=ETH&symbols=BTC"
        );
    }

    #[test]
    fn joined_url_keeps_signing_path_clean_and_merges_additional_query_params() {
        let mut params = QueryParams::new();
        params.push_many("symbols", ["ETH", "BTC"]);
        let path = params.append_to_path("entities/ent-1/activities");

        let base = HttpUrl::parse(API_BASE_PATH).expect("API_BASE_PATH is valid");
        let mut full = base.join(&path).expect("joining encoded path succeeds").0;

        // AuthInterceptor signs url.path(), which must exclude the query string.
        assert_eq!(full.path(), "/v1/entities/ent-1/activities");

        // core_rs appends single-value query_params via query_pairs_mut().append_pair.
        full.query_pairs_mut().append_pair("limit", "100");
        assert_eq!(full.query(), Some("symbols=ETH&symbols=BTC&limit=100"));
    }
}
