use std::sync::Arc;

use anyhow::Result;

use crate::{
    config::Config,
    database::NotificationsDb,
    message_queue::{build_notifications_consumer, handle_notifications},
};

pub mod config;
mod database;
mod message_queue;
mod proto;

pub async fn run(conf: Config) -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(if cfg!(debug_assertions) {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .init();

    let rabbitmq_conn = lapin::Connection::connect(
        &conf.rabbitmq.addr,
        lapin::ConnectionProperties::default().enable_auto_recover(),
    )
    .await?;

    let notifications_db = Arc::new(NotificationsDb::build(&conf.database).await?);

    let notifications_consumer = build_notifications_consumer(
        &rabbitmq_conn,
        conf.rabbitmq.notifications_queue.clone().into(),
    )
    .await?;
    handle_notifications(notifications_consumer, Arc::clone(&notifications_db)).await;

    Ok(())
}
