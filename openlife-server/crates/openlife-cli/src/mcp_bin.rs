#[tokio::main]
async fn main() {
    if let Err(err) = openlife_cli::mcp::run().await {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}
