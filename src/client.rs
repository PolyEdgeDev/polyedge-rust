use crate::stream::{PolyEdgeStream, StreamOptions};
use crate::types::*;
use reqwest::Client as HttpClient;
use serde::Serialize;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("PolyEdge API error [{status}]: {body}")]
    Api { status: u16, body: String },
    #[error("HTTP request error: {0}")]
    Reqwest(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Query parameters of `StreamsService::get_active_sessions_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetActiveSessionsParams {
    /// Optional Stream ID filter
    pub stream_id: Option<String>,
}

/// Query parameters of `StreamsService::get_session_history_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetSessionHistoryParams {
    /// Optional Stream ID filter
    pub stream_id: Option<String>,
}

/// Query parameters of `AnalyticsService::get_deposits_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetDepositsParams {
    /// Ethereum wallet addresses (comma-separated, max 100 addresses, case-insensitive, e.g. 0x...,0x...)
    pub addresses: Option<String>,
    /// Minimum total deposit amount in USD (e.g. 100 for $100)
    pub min_amount: Option<f64>,
    /// Maximum total deposit amount in USD (e.g. 50000 for $50,000)
    pub max_amount: Option<f64>,
    /// Earliest 60-day first deposit time (RFC3339)
    pub first_deposit_min: Option<String>,
    /// Latest 60-day first deposit time (RFC3339)
    pub first_deposit_max: Option<String>,
    /// Earliest last deposit time (RFC3339)
    pub last_deposit_min: Option<String>,
    /// Latest last deposit time (RFC3339)
    pub last_deposit_max: Option<String>,
    /// Earliest first trade time (RFC3339)
    pub first_trade_min: Option<String>,
    /// Latest first trade time (RFC3339)
    pub first_trade_max: Option<String>,
    /// Earliest last trade time (RFC3339)
    pub last_trade_min: Option<String>,
    /// Latest last trade time (RFC3339)
    pub last_trade_max: Option<String>,
    /// Sorting field (one of: total_deposit, deposit_count, first_deposit_at, last_deposit_at, first_trade_at, last_trade_at)
    pub sort_by: Option<String>,
    /// Sort order (one of: desc, asc)
    pub order: Option<String>,
    /// Number of records to return (1-200)
    pub limit: Option<i64>,
    /// Pagination offset
    pub offset: Option<i64>,
}

/// Query parameters of `AnalyticsService::get_leaderboard_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetLeaderboardParams {
    /// Time window (1H, 4H, 1D, 3D, 7D, 30D)
    pub time_frame: Option<String>,
    /// Ranking metric (one of: pnl, roi, win_rate, market_count)
    pub sort_by: Option<String>,
    /// Market category tag slug (one of: all, sports, crypto, geopolitics, politics, finance, esports, pop-culture, tech, economy, weather, elections, tweets-markets, basketball, baseball, hockey, soccer, tennis, counter-strike-2, dota-2, league-of-legends, 5M, 15M)
    pub tag: Option<String>,
    /// Number of traders to return (1-100)
    pub limit: Option<i64>,
    /// Offset for pagination
    pub offset: Option<i64>,
    /// Minimum win rate filter (0.0 - 100.0)
    pub min_win_rate: Option<f64>,
    /// Maximum win rate filter (0.0 - 100.0)
    pub max_win_rate: Option<f64>,
    /// Minimum ROI percentage filter
    pub min_roi: Option<f64>,
    /// Maximum ROI percentage filter
    pub max_roi: Option<f64>,
    /// Minimum realized PnL in whole USD (e.g. 100 for $100)
    pub min_pnl: Option<i64>,
    /// Minimum resolved prediction markets traded
    pub min_market_count: Option<i64>,
    /// Maximum resolved prediction markets traded
    pub max_market_count: Option<i64>,
    /// Filter traders active within the last N hours
    pub last_active_hours: Option<i64>,
}

/// Query parameters of `AnalyticsService::get_market_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarketParams {
    /// Include individual fill orders for top earners
    pub include_orders: Option<bool>,
}

/// Query parameters of `AnalyticsService::get_trader_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetTraderParams {
    /// Market category tag filter (e.g. sports, crypto, politics, all)
    pub tag: Option<String>,
    /// Optional series slug filter
    pub series: Option<String>,
}

/// Query parameters of `AnalyticsService::get_trader_hourly_stats_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetTraderHourlyStatsParams {
    /// Market category tag filter
    pub tag: Option<String>,
    /// Market series filter
    pub series: Option<String>,
}

/// Query parameters of `AnalyticsService::get_trader_markets_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetTraderMarketsParams {
    /// Page limit (1-100)
    pub limit: Option<i64>,
    /// Pagination offset
    pub offset: Option<i64>,
    /// Market category tag filter
    pub tag: Option<String>,
    /// Market series filter
    pub series: Option<String>,
    /// Filter by market resolution status: 'active', 'resolved', or 'all' (default: 'all')
    pub status: Option<String>,
    /// Include individual fill orders for each market
    pub include_orders: Option<bool>,
}

/// Query parameters of `AccountService::get_telemetry_with`. A `None` is not sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetTelemetryParams {
    /// Target date (YYYY-MM-DD), defaults to today
    pub date: Option<String>,
}

/// Service for Streams API calls.
pub struct StreamsService<'a> {
    client: &'a PolyEdgeClient,
}

impl<'a> StreamsService<'a> {
    /// Connects to real-time SSE order stream.
    pub fn connect(&self, stream_id: impl Into<String>) -> PolyEdgeStream {
        self.client.stream(stream_id)
    }

    /// List User Streams
    /// Returns custom and managed real-time streams provisioned by the user
    pub async fn list(&self) -> Result<UserStreamsResponse, ClientError> {
        let url = format!("{}/streams", self.client.stream_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Create Filtered Order Stream
    /// Provisions a new custom real-time stream subject to account quotas (max_streams, max_naked_streams, max_filter_addrs, max_filter_tags, max_filter_series)
    /// * `req` - Request payload
    pub async fn create(&self, req: &UserCreateStreamRequest) -> Result<UserStreamResponse, ClientError> {
        let url = format!("{}/streams", self.client.stream_base_url);
        let resp = self.client.http_client.post(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Delete Stream
    /// Permanently removes a stream and gracefully disconnects all connected listener sessions
    /// * `id` - Stream ID
    pub async fn delete(&self, id: &str) -> Result<DeleteStreamResponse, ClientError> {
        let path = format!("/streams/{}", id);
        let url = format!("{}{}", self.client.stream_base_url, path);
        let resp = self.client.http_client.delete(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Update Stream Metadata
    /// Updates operational attributes of the stream, such as nickname or enabled/disabled status
    /// * `id` - Stream ID
    /// * `req` - Request payload
    pub async fn update_metadata(&self, id: &str, req: &UserUpdateStreamMetadataRequest) -> Result<UserStreamResponse, ClientError> {
        let path = format!("/streams/{}/meta", id);
        let url = format!("{}{}", self.client.stream_base_url, path);
        let resp = self.client.http_client.put(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Update Stream Filter Subscription
    /// Dynamically mutates monitored wallet addresses, market tags, or series slugs without disconnecting SSE clients
    /// * `id` - Stream ID
    /// * `req` - Request payload
    pub async fn update_subscription(&self, id: &str, req: &UpdateSubscriptionRequest) -> Result<UserStreamResponse, ClientError> {
        let path = format!("/streams/{}/subscription", id);
        let url = format!("{}{}", self.client.stream_base_url, path);
        let resp = self.client.http_client.put(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// List All User Active Sessions
    /// Returns all currently connected active SSE listener sessions across all streams owned by the user
    ///
    /// Other query parameters: [`Self::get_active_sessions_with`].
    pub async fn get_active_sessions(&self) -> Result<UserActiveSessionsResponse, ClientError> {
        self.get_active_sessions_with(&GetActiveSessionsParams { ..Default::default() }).await
    }

    /// List All User Active Sessions
    /// Returns all currently connected active SSE listener sessions across all streams owned by the user
    /// * `params` - Query parameters
    pub async fn get_active_sessions_with(&self, params: &GetActiveSessionsParams) -> Result<UserActiveSessionsResponse, ClientError> {
        let url = format!("{}/sessions", self.client.stream_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Disconnect User Stream Connection
    /// Terminates an active SSE stream connection owned by the authenticated user using conn_id
    /// * `id` - Connection ID (conn_...)
    pub async fn disconnect_session(&self, id: &str) -> Result<UserDisconnectSessionResponse, ClientError> {
        let path = format!("/sessions/{}", id);
        let url = format!("{}{}", self.client.stream_base_url, path);
        let resp = self.client.http_client.delete(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// List User Stream Session History
    /// Returns historical SSE connection logs (duration, pushed transaction count, disconnect reasons) for the authenticated user, up to 100 records
    ///
    /// Other query parameters: [`Self::get_session_history_with`].
    pub async fn get_session_history(&self) -> Result<UserSessionHistoryResponse, ClientError> {
        self.get_session_history_with(&GetSessionHistoryParams { ..Default::default() }).await
    }

    /// List User Stream Session History
    /// Returns historical SSE connection logs (duration, pushed transaction count, disconnect reasons) for the authenticated user, up to 100 records
    /// * `params` - Query parameters
    pub async fn get_session_history_with(&self, params: &GetSessionHistoryParams) -> Result<UserSessionHistoryResponse, ClientError> {
        let url = format!("{}/sessions/history", self.client.stream_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

}

/// Service for Analytics API calls.
pub struct AnalyticsService<'a> {
    client: &'a PolyEdgeClient,
}

impl<'a> AnalyticsService<'a> {
    /// 60-Day Trader Deposit Analytics
    /// Returns 60-day aggregated deposit summaries for trader addresses with cumulative deposits >= 100 pUSD.
    /// Requires an Individual plan subscription or higher.
    /// * `limit` - Number of records to return (1-200)
    /// * `offset` - Pagination offset
    ///
    /// Other query parameters: [`Self::get_deposits_with`].
    pub async fn get_deposits(&self, limit: Option<i64>, offset: Option<i64>) -> Result<DepositQueryResult, ClientError> {
        self.get_deposits_with(&GetDepositsParams { limit, offset, ..Default::default() }).await
    }

    /// 60-Day Trader Deposit Analytics
    /// Returns 60-day aggregated deposit summaries for trader addresses with cumulative deposits >= 100 pUSD.
    /// Requires an Individual plan subscription or higher.
    /// * `params` - Query parameters
    pub async fn get_deposits_with(&self, params: &GetDepositsParams) -> Result<DepositQueryResult, ClientError> {
        let url = format!("{}/v2/analytics/deposits", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Top Traders PnL Leaderboard
    /// Queries ranked traders across timeframes (1H, 4H, 1D, 3D, 7D, 30D) with optional filters
    /// * `limit` - Number of traders to return (1-100)
    /// * `offset` - Offset for pagination
    ///
    /// Other query parameters: [`Self::get_leaderboard_with`].
    pub async fn get_leaderboard(&self, limit: Option<i64>, offset: Option<i64>) -> Result<LeaderboardResponse, ClientError> {
        self.get_leaderboard_with(&GetLeaderboardParams { limit, offset, ..Default::default() }).await
    }

    /// Top Traders PnL Leaderboard
    /// Queries ranked traders across timeframes (1H, 4H, 1D, 3D, 7D, 30D) with optional filters
    /// * `params` - Query parameters
    pub async fn get_leaderboard_with(&self, params: &GetLeaderboardParams) -> Result<LeaderboardResponse, ClientError> {
        let url = format!("{}/v2/analytics/leaderboard", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Prediction Market Detail
    /// Fetches standardized market metadata matching exporter format, total volume, distributed PnL, trader counts, and top 20 winners with execution orders (supports lookup by numeric ID, condition ID, or market slug)
    /// * `id` - Polymarket market numeric ID, condition ID (0x...), or URL slug
    ///
    /// Other query parameters: [`Self::get_market_with`].
    pub async fn get_market(&self, id: &str) -> Result<MarketDetailResponse, ClientError> {
        self.get_market_with(id, &GetMarketParams { ..Default::default() }).await
    }

    /// Get Prediction Market Detail
    /// Fetches standardized market metadata matching exporter format, total volume, distributed PnL, trader counts, and top 20 winners with execution orders (supports lookup by numeric ID, condition ID, or market slug)
    /// * `id` - Polymarket market numeric ID, condition ID (0x...), or URL slug
    /// * `params` - Query parameters
    pub async fn get_market_with(&self, id: &str, params: &GetMarketParams) -> Result<MarketDetailResponse, ClientError> {
        let path = format!("/v2/markets/{}", id);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Trader Intelligence Profile
    /// Fetches trader identity dossier, pUSD balance, taker tier, and top category tag breakdowns
    /// * `address` - EVM address (0x...)
    ///
    /// Other query parameters: [`Self::get_trader_with`].
    pub async fn get_trader(&self, address: &str) -> Result<TraderProfileResponse, ClientError> {
        self.get_trader_with(address, &GetTraderParams { ..Default::default() }).await
    }

    /// Get Trader Intelligence Profile
    /// Fetches trader identity dossier, pUSD balance, taker tier, and top category tag breakdowns
    /// * `address` - EVM address (0x...)
    /// * `params` - Query parameters
    pub async fn get_trader_with(&self, address: &str, params: &GetTraderParams) -> Result<TraderProfileResponse, ClientError> {
        let path = format!("/v2/traders/{}", address);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Hourly PnL Equity Curve
    /// Provides 1-hour bucketed historical equity changes, trading volumes, cost basis, fees, and win counts
    /// * `address` - EVM address (0x...)
    ///
    /// Other query parameters: [`Self::get_trader_hourly_stats_with`].
    pub async fn get_trader_hourly_stats(&self, address: &str) -> Result<TraderHourlyStatsResponse, ClientError> {
        self.get_trader_hourly_stats_with(address, &GetTraderHourlyStatsParams { ..Default::default() }).await
    }

    /// Get Hourly PnL Equity Curve
    /// Provides 1-hour bucketed historical equity changes, trading volumes, cost basis, fees, and win counts
    /// * `address` - EVM address (0x...)
    /// * `params` - Query parameters
    pub async fn get_trader_hourly_stats_with(&self, address: &str, params: &GetTraderHourlyStatsParams) -> Result<TraderHourlyStatsResponse, ClientError> {
        let path = format!("/v2/traders/{}/hourly_stats", address);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Trader Market Participation History
    /// Queries resolved and active prediction market positions, PnL per market, and execution records
    /// * `address` - EVM address (0x...)
    /// * `limit` - Page limit (1-100)
    /// * `offset` - Pagination offset
    ///
    /// Other query parameters: [`Self::get_trader_markets_with`].
    pub async fn get_trader_markets(&self, address: &str, limit: Option<i64>, offset: Option<i64>) -> Result<TraderHistoryResponse, ClientError> {
        self.get_trader_markets_with(address, &GetTraderMarketsParams { limit, offset, ..Default::default() }).await
    }

    /// Get Trader Market Participation History
    /// Queries resolved and active prediction market positions, PnL per market, and execution records
    /// * `address` - EVM address (0x...)
    /// * `params` - Query parameters
    pub async fn get_trader_markets_with(&self, address: &str, params: &GetTraderMarketsParams) -> Result<TraderHistoryResponse, ClientError> {
        let path = format!("/v2/traders/{}/markets", address);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Trader Orders in Market
    /// Returns chronological compacted order fills (execution time, outcome, side, shares, USDC value, taker flag, and fee) executed by a trader in a specific prediction market
    /// * `address` - EVM address (0x...)
    /// * `id` - Polymarket numeric market ID
    pub async fn get_trader_market_orders(&self, address: &str, id: &str) -> Result<UserOrdersResponse, ClientError> {
        let path = format!("/v2/traders/{}/markets/{}/orders", address, id);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

}

/// Service for Account API calls.
pub struct AccountService<'a> {
    client: &'a PolyEdgeClient,
}

impl<'a> AccountService<'a> {
    /// Get Current Profile
    /// Returns user identity, subscription tier, expiration, and deposit balance
    pub async fn get_profile(&self) -> Result<UserProfile, ClientError> {
        let url = format!("{}/v2/user/me", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// List API Keys
    /// Returns all API keys owned by the user
    pub async fn list_keys(&self) -> Result<UserKeysResponse, ClientError> {
        let url = format!("{}/v2/user/keys", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Create API Key
    /// Generates a new secure "polyedge-v2-" API key subject to account tier key limits
    /// * `req` - Request payload
    pub async fn create_key(&self, req: &CreateAPIKeyRequest) -> Result<UserAPIKey, ClientError> {
        let url = format!("{}/v2/user/keys", self.client.api_base_url);
        let resp = self.client.http_client.post(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Update API Key
    /// Updates attributes of an existing API key, such as name or active/disabled status
    /// * `key` - API Key string (polyedge-v2-...)
    /// * `req` - Request payload
    pub async fn update_key(&self, key: &str, req: &UserUpdateKeyRequest) -> Result<UserAPIKey, ClientError> {
        let path = format!("/v2/user/keys/{}", key);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.patch(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Revoke API Key
    /// Permanently disables and deletes an API key
    /// * `key` - API Key string (polyedge-v2-...)
    pub async fn delete_key(&self, key: &str) -> Result<DeleteKeyResponse, ClientError> {
        let path = format!("/v2/user/keys/{}", key);
        let url = format!("{}{}", self.client.api_base_url, path);
        let resp = self.client.http_client.delete(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// List User Balance Ledger
    /// Returns unified financial audit trail (deposits, subscription payments, administrative adjustments)
    pub async fn get_ledger(&self) -> Result<UserLedgerResponse, ClientError> {
        let url = format!("{}/v2/user/ledger", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Account Telemetry & Limits
    /// Returns quota consumption, daily QPS telemetry, and request count breakdown
    ///
    /// Other query parameters: [`Self::get_telemetry_with`].
    pub async fn get_telemetry(&self) -> Result<UserTelemetryResponse, ClientError> {
        self.get_telemetry_with(&GetTelemetryParams { ..Default::default() }).await
    }

    /// Get Account Telemetry & Limits
    /// Returns quota consumption, daily QPS telemetry, and request count breakdown
    /// * `params` - Query parameters
    pub async fn get_telemetry_with(&self, params: &GetTelemetryParams) -> Result<UserTelemetryResponse, ClientError> {
        let url = format!("{}/v2/user/telemetry", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).query(params).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

}

/// Service for Subscription API calls.
pub struct SubscriptionService<'a> {
    client: &'a PolyEdgeClient,
}

impl<'a> SubscriptionService<'a> {
    /// List Public Tiers Catalog
    /// Returns tiers (Free, Starter, Pro, Growth) with monthly/quarterly/yearly pricing in micro-USD and stream limits
    pub async fn list_tiers(&self) -> Result<Vec<Tier>, ClientError> {
        let url = format!("{}/v2/tiers", self.client.api_base_url);
        let resp = self.client.http_client.get(&url).header("X-PolyEdge-Key", &self.client.api_key).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Get Subscription Quote
    /// Calculates cost, prorated credit from active plan, and discount without committing purchase
    /// * `req` - Request payload
    pub async fn get_quote(&self, req: &QuoteSubscriptionRequest) -> Result<QuoteSubscriptionResponse, ClientError> {
        let url = format!("{}/v2/user/subscribe/quote", self.client.api_base_url);
        let resp = self.client.http_client.post(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Purchase / Upgrade Tier Subscription
    /// Deducts USDC balance to activate or extend a tier plan for monthly, quarterly, or yearly duration
    /// * `req` - Request payload
    pub async fn subscribe(&self, req: &SubscribeRequest) -> Result<SubscribeResponse, ClientError> {
        let url = format!("{}/v2/user/subscribe", self.client.api_base_url);
        let resp = self.client.http_client.post(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

    /// Validate Promo Code
    /// Validates promo code eligibility, expiration, and calculates the resulting discount
    /// * `req` - Request payload
    pub async fn validate_promo_code(&self, req: &ValidatePromoCodeRequest) -> Result<ValidatePromoCodeResponse, ClientError> {
        let url = format!("{}/v2/user/promo-codes/validate", self.client.api_base_url);
        let resp = self.client.http_client.post(&url).header("X-PolyEdge-Key", &self.client.api_key).json(req).send().await?;
        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            return Err(ClientError::Api { status, body });
        }
        Ok(resp.json().await?)
    }

}

/// PolyEdge Official API Client
pub struct PolyEdgeClient {
    api_key: String,
    api_base_url: String,
    stream_base_url: String,
    http_client: HttpClient,
}

impl PolyEdgeClient {
    pub fn new(api_key: impl Into<String>) -> Self {
        let http_client = HttpClient::builder()
            .no_proxy()
            .build()
            .unwrap_or_else(|_| HttpClient::new());
        Self {
            api_key: api_key.into(),
            api_base_url: "https://api.polyedge.dev".to_string(),
            stream_base_url: "https://stream.polyedge.dev".to_string(),
            http_client,
        }
    }

    pub fn with_urls(mut self, api_base_url: impl Into<String>, stream_base_url: impl Into<String>) -> Self {
        self.api_base_url = api_base_url.into().trim_end_matches('/').to_string();
        self.stream_base_url = stream_base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Streams service handle
    pub fn streams(&self) -> StreamsService<'_> {
        StreamsService { client: self }
    }

    /// Analytics service handle
    pub fn analytics(&self) -> AnalyticsService<'_> {
        AnalyticsService { client: self }
    }

    /// Account service handle
    pub fn account(&self) -> AccountService<'_> {
        AccountService { client: self }
    }

    /// Subscription service handle
    pub fn subscription(&self) -> SubscriptionService<'_> {
        SubscriptionService { client: self }
    }

    /// Direct real-time SSE order stream factory
    pub fn stream(&self, stream_id: impl Into<String>) -> PolyEdgeStream {
        PolyEdgeStream::new(
            stream_id,
            self.api_key.clone(),
            Some(StreamOptions {
                stream_base_url: Some(self.stream_base_url.clone()),
                heartbeat_timeout: None,
                initial_backoff: None,
                max_backoff: None,
            }),
        )
    }
}