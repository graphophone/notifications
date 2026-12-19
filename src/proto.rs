use crate::database::notifications;

tonic::include_proto!("notifications");

impl From<notifications::NotificationData> for NotificationData {
    fn from(notification: notifications::NotificationData) -> Self {
        NotificationData {
            notification_id: notification.notification_id,
            actor_id: notification.actor_id,
            notification_type: notification.notification_type,
            entity_id: notification.entity_id,
            is_read: notification.is_read,
            created_at: notification.created_at.unix_timestamp(),
        }
    }
}
