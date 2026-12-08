fn main() -> std::io::Result<()> {
    // Read local configuration before starting Tokio worker threads. dotenvy
    // preserves variables already present in the process environment.
    let config_ok = match dotenvy::from_path(".env") {
        Ok(()) => true,
        Err(dotenvy::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => true,
        Err(_) => {
            eprintln!(
                "Warning: local configuration could not be loaded. AI coaching will use local guidance."
            );
            false
        }
    };
    run(config_ok)
}

#[tokio::main]
async fn run(config_ok: bool) -> std::io::Result<()> {
    let path = std::env::var_os("SKILLPATH_DB").unwrap_or_else(|| "skillpath.db".into());
    let pool = skillpath::storage::open(std::path::Path::new(&path)).await?;
    let workspace = if config_ok {
        skillpath::configured_workspace_routes(pool)
    } else {
        skillpath::workspace_routes(pool)
    };
    let app = skillpath::router()?.merge(workspace);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!(
        "SkillVector is running at http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await
}
