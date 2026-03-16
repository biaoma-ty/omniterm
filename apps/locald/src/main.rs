#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    omniterm_locald::serve().await
}
