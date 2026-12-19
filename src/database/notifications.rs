use sqlx::types::time;

use crate::database::NotificationsDb;

impl NotificationsDb {
    pub async fn create_notification(
        &self,
        recipient_id: i64,
        actor_id: i64,
        notification_type: &str,
        entity_id: i64,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r"
            INSERT INTO notifications (recipient_id, actor_id, notification_type, entity_id)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (recipient_id, actor_id, notification_type, entity_id) DO NOTHING",
            recipient_id,
            actor_id,
            notification_type,
            entity_id,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
    pub async fn get_notifications(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
    ) -> sqlx::Result<Vec<NotificationData>> {
        sqlx::query_as!(
            NotificationData,
            r"
            SELECT
                id notification_id,
                actor_id,
                notification_type,
                entity_id,
                is_read,
                created_at
            FROM notifications
            WHERE recipient_id = $1
                  AND id < $2
            ORDER BY id DESC
            LIMIT $3;",
            user_id,
            last_id.unwrap_or(i64::MAX),
            limit,
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_unread_count(&self, user_id: i64) -> sqlx::Result<i64> {
        sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) "unread_count!"
            FROM notifications
            WHERE recipient_id = $1
                  AND NOT is_read;"#,
            user_id,
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn mark_notifications_read(&self, user_id: i64) -> sqlx::Result<()> {
        sqlx::query!(
            r"
            UPDATE notifications
            SET is_read = TRUE
            WHERE recipient_id = $1
                  AND NOT is_read;",
            user_id,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

pub struct NotificationData {
    pub notification_id: i64,
    pub actor_id: i64,
    pub notification_type: String,
    pub entity_id: i64,
    pub is_read: bool,
    pub created_at: time::OffsetDateTime,
}
