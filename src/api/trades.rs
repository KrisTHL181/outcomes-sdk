//! Trades (fill history) API methods.

use crate::{
    client::OutcomesSdkClient,
    endpoints,
    error::SdkError,
    models::trade::{MarketActivitiesData, MarketActivitiesRequest, MarketActivity, TradesResponse},
};

impl OutcomesSdkClient {
    /// `GET /api/v5/predictions/trades` — Query the authenticated user's trade (fill) history.
    ///
    /// # Parameters
    ///
    /// - `market_id` — Filter by market ID.
    /// - `side` — Filter by direction: `"BUY"` or `"SELL"`.
    /// - `start_time` — Inclusive start timestamp (ms).
    /// - `end_time` — Exclusive end timestamp (ms).
    /// - `cursor` — Pagination cursor from the previous response.
    /// - `limit` — Items per page (max 100, default 20).
    pub async fn get_trades(
        &self,
        market_id: Option<&str>,
        side: Option<&str>,
        start_time: Option<i64>,
        end_time: Option<i64>,
        cursor: Option<&str>,
        limit: Option<i32>,
    ) -> Result<TradesResponse, SdkError> {
        let start_time_str = start_time.map(|v| v.to_string());
        let end_time_str = end_time.map(|v| v.to_string());
        let limit_str = limit.map(|v| v.to_string());
        let mut params: Vec<(&str, &str)> = Vec::new();
        if let Some(v) = market_id {
            params.push(("marketId", v));
        }
        if let Some(v) = side {
            params.push(("side", v));
        }
        if let Some(ref v) = start_time_str {
            params.push(("startTime", v));
        }
        if let Some(ref v) = end_time_str {
            params.push(("endTime", v));
        }
        if let Some(v) = cursor {
            params.push(("cursor", v));
        }
        if let Some(ref v) = limit_str {
            params.push(("limit", v));
        }
        self.http_get(endpoints::TRADES, &params).await
    }

    /// `POST /api/v5/predictions/markets/activities` — Recent public trades
    /// for a market. Public endpoint; works on an unauthenticated client.
    ///
    /// Returns trades for **all** tokens of the market (YES and NO), newest
    /// first. Filter on [`MarketActivity::token_id`] for a single instrument.
    ///
    /// # Parameters
    ///
    /// - `market_id` — Market ID, e.g. `"101937"`.
    /// - `page_size` — Number of trades (max 50; larger values are rejected
    ///   with code `10001`).
    pub async fn get_market_activities(
        &self,
        market_id: &str,
        page_size: i32,
    ) -> Result<Vec<MarketActivity>, SdkError> {
        let req = MarketActivitiesRequest {
            market_id,
            page_size,
        };
        let data: MarketActivitiesData = self
            .http_post_public(endpoints::MARKET_ACTIVITIES, &req)
            .await?;
        Ok(data.activities)
    }
}
