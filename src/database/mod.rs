use std::time::Duration;

use anyhow::Result;
use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::config::PostgresConfig;

pub mod notifications;

pub struct NotificationsDb {
    pool: PgPool,
}

impl NotificationsDb {
    pub async fn build(conf: &PostgresConfig) -> Result<Self> {
        let db_url = format!(
            "postgres://{}:{}@{}:{}/{}",
            conf.username, conf.password, conf.host, conf.port, conf.database,
        );
        let pool = PgPoolOptions::new()
            .max_connections(50)
            .acquire_timeout(Duration::from_secs(3))
            .idle_timeout(Duration::from_secs(10))
            .connect(&db_url)
            .await?;

        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(NotificationsDb { pool })
    }
}
