#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = skillpath::router()?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Skillpath is running at http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}
