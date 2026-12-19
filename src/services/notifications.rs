use std::sync::Arc;

use tonic::{Request, Response, Status, async_trait};

use crate::{
    database::NotificationsDb,
    proto::{
        Empty, GetNotificationsReq, GetUnreadCountReq, MarkNotificationsReadReq, NotificationData,
        NotificationsPage, UnreadCountData, notifications_server::Notifications,
    },
    services::get_page_last_id,
};

pub struct NotificationsService {
    notifications_db: Arc<NotificationsDb>,
}

impl NotificationsService {
    pub fn new(notifications_db: Arc<NotificationsDb>) -> Self {
        NotificationsService { notifications_db }
    }
}

#[async_trait]
impl Notifications for NotificationsService {
    async fn get_notifications(
        &self,
        req: Request<GetNotificationsReq>,
    ) -> Result<Response<NotificationsPage>, Status> {
        let req = req.into_inner();

        let notifications = self
            .notifications_db
            .get_notifications(req.user_id, req.last_id, req.limit)
            .await
            .map_err(|_| Status::internal("failed to get notifications"))?;
        let last_id = get_page_last_id(
            notifications.len(),
            req.limit,
            notifications.last().map(|v| v.notification_id),
        );

        Ok(Response::new(NotificationsPage {
            last_id,
            notifications: notifications
                .into_iter()
                .map(NotificationData::from)
                .collect(),
        }))
    }

    async fn get_unread_count(
        &self,
        req: Request<GetUnreadCountReq>,
    ) -> Result<Response<UnreadCountData>, Status> {
        let req = req.into_inner();

        let unread_count = self
            .notifications_db
            .get_unread_count(req.user_id)
            .await
            .map_err(|_| Status::internal("failed to get unread count"))?;

        Ok(Response::new(UnreadCountData { unread_count }))
    }

    async fn mark_notifications_read(
        &self,
        req: Request<MarkNotificationsReadReq>,
    ) -> Result<Response<Empty>, Status> {
        let req = req.into_inner();

        self.notifications_db
            .mark_notifications_read(req.user_id)
            .await
            .map_err(|_| Status::internal("failed to mark notifications read"))?;

        Ok(Response::new(Empty {}))
    }
}
