#[tokio::main]
async fn main() -> std::io::Result<()> {
    let path = std::env::var_os("SKILLPATH_DB").unwrap_or_else(|| "skillpath.db".into());
    let pool = skillpath::storage::open(std::path::Path::new(&path)).await?;
    let app = skillpath::router()?.merge(skillpath::workspace_routes(pool));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Skillpath is running at http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}
