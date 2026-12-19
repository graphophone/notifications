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
}
