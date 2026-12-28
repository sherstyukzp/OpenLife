#[tokio::main]
async fn main() {
    if let Err(err) = openlife_cli::run_cli().await {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}
