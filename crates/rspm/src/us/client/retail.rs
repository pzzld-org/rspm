//! Named endpoints for the US retail API. Preserve the full wire envelope
//! for routes with evolving fields. No caller-controlled host or method.
use super::{MarketEnvelope, UsClient, UsMarket, endpoint, read};
use crate::{Error, Result};
use reqwest::Method;
use serde_json::{Value, json};

impl UsClient {
    /// Look up a market by venue ID through the public gateway.
    pub async fn market_by_id(&self, id: &str) -> Result<UsMarket> {
        let url = endpoint(&self.gateway_base, &["v1", "market", "id", id], &[])?;
        Ok(self.get::<MarketEnvelope>(url, false).await?.market)
    }

    /// Historical prices. Use a positive fidelity with either a fixed interval
    /// or a timestamp range. The two required parameters cannot be shadowed.
    pub async fn price_history(
        &self,
        symbol: &str,
        fidelity: std::num::NonZeroU32,
        query: &[(&str, String)],
    ) -> Result<Value> {
        if symbol.trim().is_empty()
            || fidelity.get() > i32::MAX as u32
            || query
                .iter()
                .any(|(key, _)| matches!(*key, "symbol" | "fidelity"))
        {
            return Err(Error::invalid(
                "invalid or duplicate history symbol or fidelity",
            ));
        }
        let mut url = endpoint(&self.gateway_base, &["v1", "price-history"], query)?;
        url.query_pairs_mut()
            .append_pair("symbol", symbol)
            .append_pair("fidelity", &fidelity.to_string());
        self.get(url, false).await
    }

    /// Cancel open orders only for the named markets. A missing filter could
    /// cancel the entire account, so require a separate explicit call for that.
    pub async fn cancel_open_orders(&self, slugs: &[&str]) -> Result<Value> {
        if slugs.is_empty() || slugs.iter().any(|s| s.trim().is_empty()) {
            return Err(Error::invalid(
                "expected at least one non-empty market slug",
            ));
        }
        self.post(
            endpoint(&self.api_base, &["v1", "orders", "open", "cancel"], &[])?,
            &json!({"slugs":slugs}),
        )
        .await
    }

    /// Cancel all open orders in this account, across every market.
    pub async fn cancel_all_open_orders(&self) -> Result<Value> {
        self.post(
            endpoint(&self.api_base, &["v1", "orders", "open", "cancel"], &[])?,
            &json!({}),
        )
        .await
    }

    async fn signed_action(
        &self,
        method: Method,
        path: &[&str],
        body: Option<&Value>,
    ) -> Result<Value> {
        let url = endpoint(&self.api_base, path, &[])?;
        let mut request = self.request(method, &url, true)?;
        if let Some(value) = body {
            if !value.is_object() {
                return Err(Error::invalid("expected a JSON object"));
            }
            request = request.body(serde_json::to_vec(value)?);
        }
        read(request.send().await?).await
    }

    /// `GET /v1/events` through the public gateway.
    pub async fn events(&self, query: &[(&str, String)]) -> Result<Value> {
        let url = endpoint(&self.gateway_base, &["v1", "events"], query)?;
        self.get(url, false).await
    }

    /// `GET /v1/events/{id}` through the public gateway.
    pub async fn event_by_id(&self, id: &str) -> Result<Value> {
        let url = endpoint(&self.gateway_base, &["v1", "events", id], &[])?;
        self.get(url, false).await
    }

    /// `GET /v1/events/slug/{slug}` through the public gateway.
    pub async fn event_by_slug(&self, slug: &str) -> Result<Value> {
        let url = endpoint(&self.gateway_base, &["v1", "events", "slug", slug], &[])?;
        self.get(url, false).await
    }

    /// `GET /v1/partners/{partner_key}/events/{external_id}` through the public gateway.
    pub async fn partner_event(&self, partner_key: &str, external_id: &str) -> Result<Value> {
        let url = endpoint(
            &self.gateway_base,
            &["v1", "partners", partner_key, "events", external_id],
            &[],
        )?;
        self.get(url, false).await
    }

    /// `GET /v1/markets/{slug}/bbo` through the public gateway.
    pub async fn market_bbo(&self, slug: &str) -> Result<Value> {
        let url = endpoint(&self.gateway_base, &["v1", "markets", slug, "bbo"], &[])?;
        self.get(url, false).await
    }

    /// `GET /v2/orders/open` with an account signature.
    pub async fn open_orders_v2(&self, query: &[(&str, String)]) -> Result<Value> {
        let url = endpoint(&self.api_base, &["v2", "orders", "open"], query)?;
        self.get(url, true).await
    }

    /// `GET /v2/order/{order_id}` with an account signature.
    pub async fn order_v2(&self, order_id: &str) -> Result<Value> {
        let url = endpoint(&self.api_base, &["v2", "order", order_id], &[])?;
        self.get(url, true).await
    }

    /// `POST /v2/orders` with an account signature. Sent once.
    pub async fn create_order_v2(&self, body: &Value) -> Result<Value> {
        self.signed_action(Method::POST, &["v2", "orders"], Some(body))
            .await
    }

    /// `POST /v2/order/{order_id}/modify` with an account signature. Sent once.
    pub async fn modify_order_v2(&self, order_id: &str, body: &Value) -> Result<Value> {
        self.signed_action(
            Method::POST,
            &["v2", "order", order_id, "modify"],
            Some(body),
        )
        .await
    }

    /// `POST /v1/order/{order_id}/modify` with an account signature. Sent once.
    pub async fn modify_order(&self, order_id: &str, body: &Value) -> Result<Value> {
        self.signed_action(
            Method::POST,
            &["v1", "order", order_id, "modify"],
            Some(body),
        )
        .await
    }

    /// `POST /v1/order/close-position` with an account signature. Sent once.
    pub async fn close_position(&self, body: &Value) -> Result<Value> {
        self.signed_action(Method::POST, &["v1", "order", "close-position"], Some(body))
            .await
    }

    /// `POST /v1/orders/batched` with an account signature. Sent once.
    pub async fn create_orders(&self, body: &Value) -> Result<Value> {
        self.signed_action(Method::POST, &["v1", "orders", "batched"], Some(body))
            .await
    }

    /// `POST /v1/orders/batched/cancel` with an account signature. Sent once.
    pub async fn cancel_orders(&self, body: &Value) -> Result<Value> {
        self.signed_action(
            Method::POST,
            &["v1", "orders", "batched", "cancel"],
            Some(body),
        )
        .await
    }

    /// `POST /v1/orders/batched/modify` with an account signature. Sent once.
    pub async fn modify_orders(&self, body: &Value) -> Result<Value> {
        self.signed_action(
            Method::POST,
            &["v1", "orders", "batched", "modify"],
            Some(body),
        )
        .await
    }

    /// `GET /v1/rfqs` with an account signature.
    pub async fn rfqs(&self, query: &[(&str, String)]) -> Result<Value> {
        let url = endpoint(&self.api_base, &["v1", "rfqs"], query)?;
        self.get(url, true).await
    }

    /// `POST /v1/rfqs` with an account signature. Sent once.
    pub async fn create_rfq(&self, body: &Value) -> Result<Value> {
        self.signed_action(Method::POST, &["v1", "rfqs"], Some(body))
            .await
    }

    /// `GET /v1/rfqs/quotes` with an account signature.
    pub async fn quotes(&self, query: &[(&str, String)]) -> Result<Value> {
        let url = endpoint(&self.api_base, &["v1", "rfqs", "quotes"], query)?;
        self.get(url, true).await
    }

    /// `POST /v1/rfqs/quotes` with an account signature. Sent once.
    pub async fn create_quote(&self, body: &Value) -> Result<Value> {
        self.signed_action(Method::POST, &["v1", "rfqs", "quotes"], Some(body))
            .await
    }

    /// `GET /v1/rfqs/trades` with an account signature.
    pub async fn rfq_trades(&self, query: &[(&str, String)]) -> Result<Value> {
        let url = endpoint(&self.api_base, &["v1", "rfqs", "trades"], query)?;
        self.get(url, true).await
    }

    /// `GET /v1/rfqs/user-id` with an account signature.
    pub async fn rfq_user_id(&self) -> Result<Value> {
        let url = endpoint(&self.api_base, &["v1", "rfqs", "user-id"], &[])?;
        self.get(url, true).await
    }

    /// `DELETE /v1/rfqs/{rfq_id}` with an account signature. Sent once.
    pub async fn delete_rfq(&self, rfq_id: &str) -> Result<Value> {
        self.signed_action(Method::DELETE, &["v1", "rfqs", rfq_id], None)
            .await
    }

    /// `DELETE /v1/rfqs/{rfq_id}/quotes/{quote_id}` with an account signature. Sent once.
    pub async fn delete_quote(&self, rfq_id: &str, quote_id: &str) -> Result<Value> {
        self.signed_action(
            Method::DELETE,
            &["v1", "rfqs", rfq_id, "quotes", quote_id],
            None,
        )
        .await
    }

    /// `PUT /v1/rfqs/{rfq_id}/quotes/{quote_id}/accept` with an account signature. Sent once.
    pub async fn accept_quote(&self, rfq_id: &str, quote_id: &str, body: &Value) -> Result<Value> {
        self.signed_action(
            Method::PUT,
            &["v1", "rfqs", rfq_id, "quotes", quote_id, "accept"],
            Some(body),
        )
        .await
    }

    /// `PUT /v1/rfqs/{rfq_id}/quotes/{quote_id}/confirm` with an account signature. Sent once.
    pub async fn confirm_quote(&self, rfq_id: &str, quote_id: &str, body: &Value) -> Result<Value> {
        self.signed_action(
            Method::PUT,
            &["v1", "rfqs", rfq_id, "quotes", quote_id, "confirm"],
            Some(body),
        )
        .await
    }
}
