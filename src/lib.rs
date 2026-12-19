use std::sync::Arc;

use anyhow::Result;
use tonic::transport::Server;

use crate::{
    config::Config,
    database::NotificationsDb,
    message_queue::{build_notifications_consumer, handle_notifications},
    proto::notifications_server::NotificationsServer,
    services::notifications::NotificationsService,
};

pub mod config;
mod database;
mod message_queue;
mod proto;
mod services;

pub async fn run(conf: Config) -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(if cfg!(debug_assertions) {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .init();

    let addr = "0.0.0.0:8080".parse()?;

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
    tokio::spawn(handle_notifications(
        notifications_consumer,
        Arc::clone(&notifications_db),
    ));

    let notifications_service = NotificationsService::new(Arc::clone(&notifications_db));

    println!("starting notifications service");
    Server::builder()
        .add_service(NotificationsServer::new(notifications_service))
        .serve(addr)
        .await?;

    println!("stopping notifications service");
    Ok(())
}
