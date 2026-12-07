mod clusters;
mod helpers;
mod namespace;
mod pod;
mod router;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = router::main_router();

    let listener = TcpListener::bind("127.0.0.1:3000").await?;

    println!("KubeDesk API: http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
