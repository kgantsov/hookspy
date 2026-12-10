use anyhow::Ok;
use chrono::DateTime;
use uuid::Uuid;

use crate::{
    model::{
        stats::{Stats, UserWebhookStats},
        webhook::{FaultConfig, Webhook, MAX_FAULT_DELAY_MS},
    },
    schema::webhook::WebhookRequest,
};

/// Reads the five fault columns starting at `offset`. Rows written before the
/// fault columns existed hold NULLs, so each one falls back to its default.
fn fault_from_row(row: &turso::Row, offset: usize) -> anyhow::Result<FaultConfig> {
    let defaults = FaultConfig::default();

    let enabled: Option<i64> = row.get(offset)?;
    let probability: Option<i64> = row.get(offset + 1)?;
    let delay_ms: Option<i64> = row.get(offset + 2)?;
    let action: Option<String> = row.get(offset + 3)?;
    let status_code: Option<i64> = row.get(offset + 4)?;

    Ok(FaultConfig {
        enabled: enabled.unwrap_or(0) != 0,
        probability: probability
            .unwrap_or(defaults.probability as i64)
            .clamp(0, 100) as u8,
        delay_ms: delay_ms
            .unwrap_or(defaults.delay_ms as i64)
            .clamp(0, MAX_FAULT_DELAY_MS as i64) as u64,
        action: action
            .as_deref()
            .map(FaultConfig::action_from_str)
            .unwrap_or_default(),
        status_code: status_code
            .unwrap_or(defaults.status_code as i64)
            .clamp(100, 599) as u16,
    })
}

pub struct WebhookDao {
    pub domain: String,
}

impl WebhookDao {
    pub fn construct_url(&self, domain: &str, id: &str) -> String {
        format!("{}/api/webhooks/{}", domain, id)
    }

    pub async fn create_webhook(
        &self,
        db: turso::Connection,
        user_id: &str,
        name: &str,
    ) -> anyhow::Result<Webhook> {
        let id = Uuid::new_v4().to_string();
        let created_at = chrono::Utc::now().to_rfc3339();

        let fault = FaultConfig::default();

        db.execute(
            "INSERT INTO webhooks (id, user_id, name, created_at, fault_enabled,
                                   fault_probability, fault_delay_ms, fault_action, fault_status_code)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            turso::params![
                id.clone(),
                user_id,
                name,
                created_at.clone(),
                fault.enabled as i64,
                fault.probability as i64,
                fault.delay_ms as i64,
                fault.action_as_str(),
                fault.status_code as i64
            ],
        )
        .await?;

        let url = self.construct_url(&self.domain, &id);

        Ok(Webhook {
            id,
            url,
            name: name.to_string(),
            created_at,
            last_seen_at: None,
            has_unread: false,
            fault,
        })
    }

    pub async fn get_webhook(
        &self,
        db: turso::Connection,
        user_id: &str,
        id: &str,
    ) -> anyhow::Result<Webhook> {
        let mut rows = db
            .query(
                "SELECT w.id, w.name, w.created_at, w.last_seen_at,
                        EXISTS(
                            SELECT 1 FROM webhook_requests wr
                            WHERE wr.webhook_id = w.id
                            AND (w.last_seen_at IS NULL OR wr.received_at > w.last_seen_at)
                        ) as has_unread,
                        w.fault_enabled, w.fault_probability, w.fault_delay_ms,
                        w.fault_action, w.fault_status_code
                 FROM webhooks w WHERE w.user_id = ? AND w.id = ?",
                turso::params![user_id, id],
            )
            .await?;

        let row_opt = rows.next().await?;

        let row = match row_opt {
            Some(row) => row,
            None => {
                return Err(anyhow::anyhow!("webhook not found"));
            }
        };

        let id: String = row.get(0)?;
        let name: String = row.get(1)?;
        let created_at: String = row.get(2)?;
        let last_seen_at: Option<String> = row.get(3)?;
        let has_unread: bool = row.get::<i64>(4)? != 0;
        let fault = fault_from_row(&row, 5)?;
        let url = self.construct_url(&self.domain, &id);

        let webhook = Webhook {
            id,
            url,
            name,
            created_at,
            last_seen_at,
            has_unread,
            fault,
        };

        Ok(webhook)
    }

    pub async fn get_webhooks(
        &self,
        db: turso::Connection,
        user_id: &str,
    ) -> anyhow::Result<Vec<Webhook>> {
        let mut rows = db
            .query(
                "SELECT w.id, w.name, w.created_at, w.last_seen_at,
                        EXISTS(
                            SELECT 1 FROM webhook_requests wr
                            WHERE wr.webhook_id = w.id
                            AND (w.last_seen_at IS NULL OR wr.received_at > w.last_seen_at)
                        ) as has_unread,
                        w.fault_enabled, w.fault_probability, w.fault_delay_ms,
                        w.fault_action, w.fault_status_code
                 FROM webhooks w WHERE w.user_id = ? ORDER BY w.created_at DESC LIMIT 100",
                turso::params![user_id],
            )
            .await?;

        let mut webhooks = Vec::new();

        while let Some(row) = rows.next().await? {
            let id: String = row.get(0)?;
            let name: String = row.get(1)?;
            let created_at: String = row.get(2)?;
            let last_seen_at: Option<String> = row.get(3)?;
            let has_unread: bool = row.get::<i64>(4)? != 0;
            let fault = fault_from_row(&row, 5)?;
            let url = self.construct_url(&self.domain, &id);

            let webhook = Webhook {
                id,
                url,
                name,
                created_at,
                last_seen_at,
                has_unread,
                fault,
            };

            webhooks.push(webhook);
        }

        Ok(webhooks)
    }

    pub async fn get_webhook_user_id(
        &self,
        db: turso::Connection,
        webhook_id: &str,
    ) -> anyhow::Result<String> {
        let mut rows = db
            .query(
                "SELECT user_id FROM webhooks WHERE id = ?",
                turso::params![webhook_id],
            )
            .await?;

        let row = rows
            .next()
            .await?
            .ok_or_else(|| anyhow::anyhow!("webhook not found"))?;

        let user_id: String = row.get(0)?;
        Ok(user_id)
    }

    pub async fn mark_as_seen(
        &self,
        db: turso::Connection,
        user_id: &str,
        webhook_id: &str,
    ) -> anyhow::Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        db.execute(
            "UPDATE webhooks SET last_seen_at = ? WHERE id = ? AND user_id = ?",
            turso::params![now, webhook_id, user_id],
        )
        .await?;
        Ok(())
    }

    pub async fn update_webhook_name(
        &self,
        db: turso::Connection,
        user_id: &str,
        webhook_id: &str,
        name: &str,
    ) -> anyhow::Result<()> {
        db.execute(
            "UPDATE webhooks SET name = ? WHERE id = ? AND user_id = ?",
            turso::params![name, webhook_id, user_id],
        )
        .await?;
        Ok(())
    }

    pub async fn update_fault_config(
        &self,
        db: turso::Connection,
        user_id: &str,
        webhook_id: &str,
        fault: &FaultConfig,
    ) -> anyhow::Result<()> {
        db.execute(
            "UPDATE webhooks SET fault_enabled = ?, fault_probability = ?, fault_delay_ms = ?,
                                 fault_action = ?, fault_status_code = ?
             WHERE id = ? AND user_id = ?",
            turso::params![
                fault.enabled as i64,
                fault.probability as i64,
                fault.delay_ms as i64,
                fault.action_as_str(),
                fault.status_code as i64,
                webhook_id,
                user_id
            ],
        )
        .await?;
        Ok(())
    }

    /// Fault settings for the public ingest path, which has no authenticated
    /// user. Errors when the webhook does not exist.
    pub async fn get_fault_config(
        &self,
        db: turso::Connection,
        webhook_id: &str,
    ) -> anyhow::Result<FaultConfig> {
        let mut rows = db
            .query(
                "SELECT fault_enabled, fault_probability, fault_delay_ms, fault_action,
                        fault_status_code
                 FROM webhooks WHERE id = ?",
                turso::params![webhook_id],
            )
            .await?;

        match rows.next().await? {
            Some(row) => fault_from_row(&row, 0),
            None => Err(anyhow::anyhow!("webhook not found")),
        }
    }

    pub async fn delete_webhook(
        &self,
        db: turso::Connection,
        user_id: &str,
        id: &str,
    ) -> anyhow::Result<()> {
        db.execute(
            "DELETE FROM webhooks WHERE user_id = ? AND id = ?",
            turso::params![user_id, id],
        )
        .await?;

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn create_webhook_request(
        &self,
        db: turso::Connection,
        webhook_id: String,
        headers_json: String,
        body: String,
        caller_ip: Option<String>,
        duration_us: Option<u64>,
        fault_applied: Option<String>,
    ) -> anyhow::Result<WebhookRequest> {
        let id = uuid::Uuid::new_v4().to_string();
        let received_at = chrono::Utc::now().to_rfc3339();

        // Verify webhook exists
        let mut rows = db
            .query(
                "SELECT id FROM webhooks WHERE id = ?",
                turso::params![webhook_id.clone()],
            )
            .await?;

        if rows.next().await?.is_none() {
            return Err(anyhow::anyhow!("webhook not found".to_string()));
        }

        db.execute(
            "INSERT INTO webhook_requests (id, webhook_id, method, headers, body, received_at, caller_ip, duration_us, fault_applied) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            turso::params![
                id.clone(),
                webhook_id.clone(),
                "POST",
                headers_json.clone(),
                body.clone(),
                received_at.clone(),
                caller_ip.clone(),
                duration_us.map(|d| d as i64),
                fault_applied.clone()
            ],
        )
        .await?;

        Ok(WebhookRequest {
            id,
            webhook_id: webhook_id.clone(),
            method: "POST".to_string(),
            headers: headers_json,
            body,
            received_at,
            caller_ip,
            duration_us,
            fault_applied,
        })
    }

    pub async fn get_webhook_requests(
        &self,
        db: turso::Connection,
        webhook_id: &str,
        offset: u64,
        limit: u64,
    ) -> anyhow::Result<Vec<WebhookRequest>> {
        let mut rows = db
            .query(
                "SELECT id, webhook_id, method, headers, body, received_at, caller_ip, duration_us, fault_applied FROM webhook_requests WHERE webhook_id = ? ORDER BY received_at DESC LIMIT ?, ?",
                turso::params![webhook_id, offset, limit],
            )
            .await?;

        let mut requests = Vec::new();
        while let Some(row) = rows.next().await? {
            let id = row.get(0)?;
            let webhook_id = row.get(1)?;
            let method = row.get(2)?;
            let headers = row.get(3)?;
            let body = row.get(4)?;
            let received_at = row.get(5)?;
            let caller_ip = row.get(6)?;
            let duration_us: Option<i64> = row.get(7)?;
            let fault_applied: Option<String> = row.get(8)?;

            requests.push(WebhookRequest {
                id,
                webhook_id,
                method,
                headers,
                body,
                received_at,
                caller_ip,
                duration_us: duration_us.map(|d| d as u64),
                fault_applied,
            });
        }

        Ok(requests)
    }

    pub async fn delete_old_webhook_requests(
        &self,
        db: turso::Connection,
        before: DateTime<chrono::Utc>,
    ) -> anyhow::Result<u64> {
        let rows_deleted = db
            .execute(
                "DELETE FROM webhook_requests WHERE received_at < ?",
                turso::params![before.to_rfc3339()],
            )
            .await?;

        Ok(rows_deleted)
    }

    pub async fn delete_webhook_requests(
        &self,
        db: turso::Connection,
        webhook_id: &str,
    ) -> anyhow::Result<u64> {
        let rows_deleted = db
            .execute(
                "DELETE FROM webhook_requests WHERE webhook_id = ?",
                turso::params![webhook_id],
            )
            .await?;

        Ok(rows_deleted)
    }

    pub async fn get_stats(&self, db: turso::Connection) -> anyhow::Result<Stats> {
        let mut rows = db
            .query("SELECT COUNT(*) FROM users", turso::params![])
            .await?;
        let total_users = rows
            .next()
            .await?
            .map(|r| r.get::<i64>(0).unwrap_or(0))
            .unwrap_or(0) as u64;

        let mut rows = db
            .query("SELECT COUNT(*) FROM webhooks", turso::params![])
            .await?;
        let total_webhooks = rows
            .next()
            .await?
            .map(|r| r.get::<i64>(0).unwrap_or(0))
            .unwrap_or(0) as u64;

        let mut rows = db
            .query("SELECT COUNT(*) FROM webhook_requests", turso::params![])
            .await?;
        let total_requests_received = rows
            .next()
            .await?
            .map(|r| r.get::<i64>(0).unwrap_or(0))
            .unwrap_or(0) as u64;

        let mut rows = db
            .query(
                "SELECT u.email, COUNT(w.id) as cnt \
                 FROM users u \
                 LEFT JOIN webhooks w ON w.user_id = u.id \
                 GROUP BY u.id \
                 ORDER BY cnt DESC",
                turso::params![],
            )
            .await?;

        let mut webhooks_per_user = Vec::new();
        while let Some(row) = rows.next().await? {
            let email: String = row.get(0)?;
            let count: i64 = row.get(1)?;
            webhooks_per_user.push(UserWebhookStats {
                email,
                count: count as u64,
            });
        }

        Ok(Stats {
            total_users,
            total_webhooks,
            total_requests_received,
            webhooks_per_user,
        })
    }
}
