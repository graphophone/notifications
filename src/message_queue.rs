use std::sync::Arc;

use futures_lite::StreamExt;
use lapin::{
    Consumer,
    options::{BasicAckOptions, BasicConsumeOptions, BasicNackOptions, BasicQosOptions},
    types::ShortString,
};
use serde::Deserialize;

use crate::database::NotificationsDb;

#[derive(Deserialize)]
pub struct NotificationMessage {
    pub recipient_id: i64,
    pub actor_id: i64,
    pub notification_type: String,
    pub entity_id: i64,
}

pub async fn build_notifications_consumer(
    conn: &lapin::Connection,
    queue_name: ShortString,
) -> anyhow::Result<Consumer> {
    let channel = conn.create_channel().await?;
    channel
        .queue_declare(
            queue_name.clone(),
            lapin::options::QueueDeclareOptions::durable(),
            Default::default(),
        )
        .await?;

    channel.basic_qos(1, BasicQosOptions::default()).await?;

    let consumer = channel
        .basic_consume(
            queue_name.clone(),
            "".into(),
            BasicConsumeOptions::default(),
            Default::default(),
        )
        .await?;

    Ok(consumer)
}

pub async fn handle_notifications(mut consumer: Consumer, notifications_db: Arc<NotificationsDb>) {
    while let Some(message) = consumer.next().await {
        let message = match message {
            Ok(v) => v,
            Err(_) => {
                tracing::error!("failed to get notifications queue message");
                continue;
            }
        };

        let parsed_message = match serde_json::from_slice::<NotificationMessage>(&message.data) {
            Ok(v) => v,
            Err(_) => {
                tracing::error!("failed to parse notifications queue message");
                message
                    .nack(BasicNackOptions::default())
                    .await
                    .expect("failed to send nack to notifications queue");
                continue;
            }
        };

        if parsed_message.actor_id != parsed_message.recipient_id {
            let res = notifications_db
                .create_notification(
                    parsed_message.recipient_id,
                    parsed_message.actor_id,
                    &parsed_message.notification_type,
                    parsed_message.entity_id,
                )
                .await;
            if let Err(e) = res {
                tracing::error!("failed to create notification: {e}");
                message
                    .nack(BasicNackOptions {
                        requeue: true,
                        ..Default::default()
                    })
                    .await
                    .expect("failed to send nack to notifications queue");
                continue;
            }
        }

        message
            .ack(BasicAckOptions::default())
            .await
            .expect("failed to send ack to notifications queue");
    }
}
