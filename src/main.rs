use notifications::config::Config;

#[tokio::main]
async fn main() {
    let conf = Config::build("config/config.local.yaml").expect("failed to read config");

    notifications::run(conf)
        .await
        .expect("failed when running notifications service");
}
