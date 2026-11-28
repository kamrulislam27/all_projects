//! Manual migration runner for testing

use sqlx::{Pool, Sqlite};
use std::env;
use std::fs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:test_manual.db".to_string());

    println!("Connecting to: {}", database_url);

    let pool = Pool::<Sqlite>::connect(&database_url).await?;
    println!("✅ Connected!");

    // Enable WAL and foreign keys
    sqlx::query("PRAGMA journal_mode=WAL").execute(&pool).await?;
    sqlx::query("PRAGMA foreign_keys=ON").execute(&pool).await?;
    println!("WAL mode and foreign keys enabled");

    // Read and execute migration
    let migration_sql = fs::read_to_string("./backend/migrations/001_initial_schema.sql")?;
    println!("Loaded {} bytes of SQL", migration_sql.len());

    for statement in migration_sql.split(';') {
        let stmt = statement.trim();
        if !stmt.is_empty() && !stmt.starts_with("--") {
            match sqlx::query(stmt).execute(&pool).await {
                Ok(_) => println!("✅ Applied: {}", &stmt[..50.min(stmt.len())]),
                Err(e) => println!("⚠️  Skipped: {} - {}", &stmt[..50.min(stmt.len())], e),
            }
        }
    }

    // Count tables
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE type='table'")
        .fetch_one(&pool)
        .await?;
    
    println!("\n✅ Database initialized with {} tables!", count);
    println!("Database file: {}", database_url.replace("sqlite:", ""));

    Ok(())
}
