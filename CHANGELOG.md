# Changelog

## [0.4.0] - 2026-12-07

### Added

- Full Coinbase Prime REST API endpoint coverage (**124/124** endpoints):
  - **`WebhooksService`** *(new service)*: 13 endpoints for webhook subscriptions (`create`, `list`, `get`, `update` via `PATCH`, `delete`), HMAC secret rotation, simulation delivery, delivery logs & attempts, event replay, owner/subscription stats, and event types.
  - **`ApiKeysService`** *(new service)*: `rotate_api_key()` (`POST /v1/api-keys/rotate`).
  - **`FinancingService`**: `get_conversion_fees()`, `get_xm_liquidation()`, `list_xm_liquidations()`, `get_entity_rewards_rate()`, and `get_portfolio_rewards_rate()`.
  - **`FuturesService`**: `get_derivatives_currency_summary()` and `get_derivative_positions()`.
- Wired newly generated order request fields (`is_buy_exact`, `limit_price_type`, `spread_config`, `post_only`, `peg_offset_type`, `offset`, `wig_level`, `quote_duration_ms`, and `new_spread` constructors) into `OrdersService` request structs.
- Added missing OpenAPI query parameters across `ActivitiesService`, `AddressBookService`, `BalancesService`, `FinancingService::get_market_data`, `InvoiceService`, `ProductsService`, `TransactionsService`, and `WalletsService`.
- Added 21 new example programs covering all newly added endpoints under `examples/webhooks/`, `examples/api_keys/`, `examples/financing/`, and `examples/futures/`.
- Added structured Coinbase Prime API error types (`ApiErrorResponse`, `ApiErrorCode`, `PrimeError::Api`, and `PrimeResult<T>`) and `QueryParams` for repeated query parameter keys.

### Changed

- Upgraded the crate to Rust **2024 edition** with MSRV **1.85** (`rust-version = "1.85"`).
- Switched `PrimeClient` and all service structs from `Box<dyn HttpClient>` to `Arc<dyn HttpClient>` with `Clone` support so a single client can be cheaply shared across multiple services. Removed `PrimeClient::http_client_mut` and `DerefMut`.
- Renamed `SetFundingSettingsRequest` / `SetFundingSettingsResponse` and `FinancingService::set_funding_settings()` to `UpdateFundingSettingsRequest` / `UpdateFundingSettingsResponse` and `FinancingService::update_funding_settings()` (keeping deprecated aliases for backwards compatibility).
- Introduced a structured `thiserror`-based `PrimeError` / `PrimeResult<T>` across `PrimeClient`, `AuthInterceptor`, and all 23 service modules (replacing `Box<dyn std::error::Error>` and `HttpResult<T>`), automatically deserializing Prime API error responses into `PrimeError::Api`.
- Protected `Credentials` and `AuthInterceptor` secret material with `secrecy::SecretString` for automatic zeroization on drop and redacted `Debug` output.
- Updated `build.rs` to skip redundant per-endpoint generated error models (`*_error_response`, `*_subcode`, `*_error_code`) and prune stale files in `src/generated/`.
- Replaced unmaintained `dotenv` with `dotenvy`.
- Updated direct dependencies (`hmac` 0.13, `sha2` 0.11, `base64` 0.23, `thiserror` 2, `serde_with` 3, `convert_case` 0.12) and moved `env_logger` to `[dev-dependencies]`.
- Migrated task automation from `Makefile` to `cargo-make` (`Makefile.toml`) and added `clippy` and `cargo test --locked` to GitHub Actions CI.
- Refreshed `api_spec/prime-public-api-spec.json` from the latest Coinbase Prime OpenAPI spec and regenerated `src/generated/` models.
- Updated all examples and `run_example.sh` to Rust 2024, `dotenvy`, and `anyhow::Error`, and gated full response logging behind `--log-response` in examples returning key or HMAC secret material (`rotate_api_key`, `rotate_webhook_hmac_secret`, `create_webhook_subscription`).

### Fixed

- Removed panicking `.unwrap()` calls in `AuthInterceptor` timestamp generation and `GetPortfolioCommissionResponse` conversion.
- Fixed non-spec query parameter names in `ActivitiesService` (`start_time`/`end_time`) and `InvoiceService` (`states`/`billing_year`).
- Fixed multi-value query parameters across `ActivitiesService`, `AllocationService`, `BalancesService`, `FinancingService`, `InvoiceService`, `OrdersService`, `TransactionsService`, and `WalletsService` to emit repeated keys (`symbols=ETH&symbols=BTC`) instead of comma-joined values or overwritten map entries.
- Added unit tests for HMAC signature generation, `Credentials` secret redaction, `PrimeError` API error parsing, `QueryParams` repeated-key encoding, `PrimeClient` cloning, pagination helpers, commission conversion, order request conversions, financing builders, and webhook builders.

## [0.3.0] - 2026-06-02

### Changed

- Moved the canonical repository to [coinbase/prime_sdk_rs](https://github.com/coinbase/prime_sdk_rs).
- Added GitHub Actions CI and crates.io trusted publishing for releases.
- Updated `core_rs` dependency to **0.2.0** from crates.io.

### Notes

- No intentional API breaking changes; minor version bump signals the repository migration.

## [0.2.2] - 2026-06-02

### Changed

- Marked the `coinbase-samples/prime_sdk_rs` repository as deprecated in the README.
- Documented migration to [coinbase/prime_sdk_rs](https://github.com/coinbase/prime_sdk_rs) and `prime_sdk_rs` 0.3.0+ on crates.io.

### Notes

- Patch release before the org migration; no intentional API breaking changes.

## [0.2.0] - 2026-MAY-19

### Added

#### 🆕 New API Endpoints

**Allocations Service**
- **`create_allocation()`**: Create a portfolio allocation from one or more orders (`POST /allocations`)
- **`create_net_allocation()`**: Create a net allocation from client netting IDs (`POST /allocations/net`)

**Orders Service**
- **`edit_order()`**: Edit an existing open order (limit price, size, quote value, etc.) (`POST /portfolios/{portfolioId}/orders/{orderId}/edit`)
- **`get_order_edit_history()`**: List edit history for an order (`GET /portfolios/{portfolioId}/orders/{orderId}/edit_history`)

**Products Service**
- **`get_candles()`**: Get historical candle data for a product with optional time range (`GET /portfolios/{portfolioId}/products/{productId}/candles`)

**Futures Service**
- **`get_fcm_equity()`**: Get FCM equity data for an entity (`GET /entities/{entityId}/futures/equity`)
- **`get_fcm_margin_call_details()`**: Get FCM margin call details for an entity (`GET /entities/{entityId}/futures/margin_call_details`)
- **`get_fcm_risk_limits()`**: Get FCM risk limits for an entity (`GET /entities/{entityId}/futures/risk_limits`)
- **`get_fcm_settings()`**: Get FCM settings for an entity (`GET /entities/{entityId}/futures/settings`)
- **`set_fcm_settings()`**: Update FCM settings for an entity (`POST /entities/{entityId}/futures/settings`)

**Financing Service**
- **`get_cross_margin_risk_parameters()`**: Get Cross Margin (XM) risk parameters for an entity (`GET /entities/{entityId}/cross_margin/risk_parameters`)
- **`get_cross_margin_prime_overview()`**: Get live cross-margin margin information for an entity (`GET /v2/entities/{entityId}/cross_margin/prime`)
- **`list_financing_eligible_assets()`**: List assets eligible for Trade Finance (`GET /financing/eligible-assets`)
- **`list_tf_obligations()`**: List Trade Finance obligations for an entity (`GET /entities/{entityId}/tf_obligations`)
- **`get_market_data()`**: Retrieve market data (volatility, ADV) for an entity with cursor pagination (`GET /entities/{entityId}/market_data`)
- **`set_funding_settings()`**: Set FCM funding configuration for an entity (`POST /entities/{entityId}/funding_settings`)

**Transactions Service**
- **`list_advanced_transfer_transactions()`**: List transactions for an advanced transfer (`GET /portfolios/{portfolioId}/advanced_transfers/{advancedTransferId}/transactions`)
- **`create_onchain_transaction()`**: Create an onchain transaction for a wallet (`POST /portfolios/{portfolioId}/wallets/{walletId}/onchain_transactions`)

**Travel Rule Service** *(new service)*
- **`get_transaction_travel_rule_data()`**: Retrieve travel rule data for a transaction (`GET /portfolios/{portfolioId}/transactions/{transactionId}/travel_rule`)
- **`submit_deposit_travel_rule_data()`**: Submit travel rule data for a deposit transaction (`POST /portfolios/{portfolioId}/transactions/{transactionId}/travel_rule`)

**Staking Service** *(new service)*
- **`portfolio_staking_initiate()`**: Initiate portfolio-level staking (`POST /portfolios/{portfolioId}/staking/initiate`)
- **`portfolio_staking_unstake()`**: Initiate portfolio-level unstaking (`POST /portfolios/{portfolioId}/staking/unstake`)
- **`list_transaction_validators()`**: Query validators associated with wallet-level stake transactions (`POST /portfolios/{portfolioId}/staking/transaction-validators/query`)
- **`wallet_staking_initiate()`**: Initiate wallet-level staking (`POST /portfolios/{portfolioId}/wallets/{walletId}/staking/initiate`)
- **`staking_claim_rewards()`**: Claim staking rewards for a wallet (`POST /portfolios/{portfolioId}/wallets/{walletId}/staking/claim_rewards`)
- **`get_staking_status()`**: Get staking status for a wallet (`GET /portfolios/{portfolioId}/wallets/{walletId}/staking/status`)
- **`wallet_staking_unstake()`**: Initiate wallet-level unstaking (`POST /portfolios/{portfolioId}/wallets/{walletId}/staking/unstake`)
- **`preview_unstake()`**: Preview an unstaking operation (`POST /portfolios/{portfolioId}/wallets/{walletId}/staking/preview_unstake`)
- **`get_unstaking_status()`**: Get unstaking status for a wallet (`GET /portfolios/{portfolioId}/wallets/{walletId}/staking/unstaking_status`)

**Advanced Transfers Service** *(new service)*
- **`list_advanced_transfers()`**: List advanced transfers for a portfolio with optional filtering and cursor pagination (`GET /portfolios/{portfolioId}/advanced_transfers`)
- **`create_advanced_transfer()`**: Create a new advanced transfer (`POST /portfolios/{portfolioId}/advanced_transfers`)
- **`cancel_advanced_transfer()`**: Cancel an advanced transfer by ID (`POST /portfolios/{portfolioId}/advanced_transfers/{advancedTransferId}/cancel`)
- **`get_portfolio_counterparty_id()`**: Get the counterparty ID for a portfolio (`GET /portfolios/{portfolioId}/counterparty_id`)

#### 📝 New & Updated Models

**New Models**
- **`CreateAllocationRequest`** / **`CreateAllocationResponse`**: Request/response for creating allocations
- **`CreateNetAllocationRequest`** / **`CreateNetAllocationResponse`**: Request/response for net allocations
- **`EditOrderRequest`** / **`EditOrderResponse`**: Request/response for editing orders
- **`GetOrderEditHistoryResponse`**: Order edit history entries
- **`GetCandlesRequest`** / **`GetCandlesResponse`**: Historical candle data for a product
- **`GetFcmEquityResponse`**, **`GetFcmMarginCallDetailsResponse`**, **`GetFcmRiskLimitsResponse`**, **`GetFcmSettingsResponse`**, **`SetFcmSettingsResponse`**: FCM entity endpoints
- **`GetCrossMarginRiskParametersResponse`**, **`GetCrossMarginPrimeOverviewResponse`**, **`ListFinancingEligibleAssetsResponse`**, **`ListTfObligationsResponse`**, **`GetMarketDataResponse`**, **`SetFundingSettingsResponse`**: Financing and cross-margin types
- **`ListAdvancedTransferTransactionsResponse`**, **`CreateOnchainTransactionRequest`** / **`CreateOnchainTransactionResponse`**: Transaction types for advanced transfers and onchain flows
- **`GetTransactionTravelRuleDataResponse`**, **`SubmitDepositTravelRuleDataRequest`**: Travel rule compliance types
- **`AdvancedTransfer`**, **`CreateAdvancedTransferRequest`** / **`CreateAdvancedTransferResponse`**, **`CancelAdvancedTransferResponse`**, **`ListAdvancedTransfersResponse`**, **`GetPortfolioCounterpartyIdResponse`**: Advanced transfer types
- Staking request/response types for portfolio and wallet initiate, unstake, preview, status, validators, and claim rewards

**Updated Models**
- Regenerated types from the latest OpenAPI spec, including cross-margin prime overview breakdowns, market data, FCM settings, and staking validator allocation fields

#### 🔢 New Enums

- Cross-margin and prime XM enums (e.g. **`PrimeXmControlStatus`**, **`PrimeXmMarginLevel`**, **`XmLiquidationStatus`**) from the latest spec
- **`AdvancedTransferState`**, **`AdvancedTransferType`**
- FCM and product enums (e.g. **`FcmMarginHealthState`**, **`FcmTradingSessionState`**, **`ProductType`**)
- Staking and travel rule related enums from the updated spec

#### 🔧 Tooling

- **`scripts/check_endpoint_coverage.py`**: Tag-aware script that compares the OpenAPI spec to implemented service methods (`make check-endpoints`)
- **`build.rs`**: Strips `Beta` / `PrimeBeta` prefixes from generated model and enum names for consistent naming with stable API types
- **`SDK_VERSION`** and **`USER_AGENT`** constants derived from `CARGO_PKG_VERSION` so the client `User-Agent` header stays in sync with the crate version

#### 📚 Examples

- Added examples for all new endpoints under `examples/<service>/`, runnable via `./run_example.sh`

### Changed

- Bumped crate version to **0.2.0**
- Full Prime API REST endpoint coverage (103/103 endpoints)

## [0.1.0] - 2024-DEC-12

### Added

- Support for Coinbase Prime API REST endpoints across activities, address book, allocations (list/get), assets, balances, commission, financing (core endpoints), futures (balance, positions, sweeps), invoices, onchain address groups, orders, payment methods, portfolios, positions, products (list), transactions (list/get/transfer/withdrawal/conversion), users, and wallets
- Async `PrimeClient` with credential-based authentication via `core_rs`
- OpenAPI-generated request and response types
- Example programs for common API operations
