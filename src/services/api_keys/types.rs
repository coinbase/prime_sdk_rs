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

use crate::types::generated::generated::{
    rotate_api_key_request::RotateApiKeyRequest as GeneratedRotateApiKeyRequest,
    rotate_api_key_response::RotateApiKeyResponse as GeneratedRotateApiKeyResponse,
};

#[derive(Debug, Clone, Default)]
pub struct RotateApiKeyRequest {
    pub body: GeneratedRotateApiKeyRequest,
}

impl RotateApiKeyRequest {
    pub fn new() -> Self {
        Self {
            body: GeneratedRotateApiKeyRequest::new(),
        }
    }

    pub fn with_duration_seconds(mut self, duration_seconds: i64) -> Self {
        self.body.duration_seconds = Some(duration_seconds);
        self
    }

    pub fn with_body(mut self, body: GeneratedRotateApiKeyRequest) -> Self {
        self.body = body;
        self
    }
}

pub type RotateApiKeyResponse = GeneratedRotateApiKeyResponse;
