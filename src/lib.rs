use std::sync::Arc;

use anyhow::Result;

use crate::{config::Config, database::NotificationsDb};

pub mod config;
mod database;
mod proto;

pub async fn run(conf: Config) -> Result<()> {
    let notifications_db = Arc::new(NotificationsDb::build(&conf.database).await?);

    Ok(())
}
