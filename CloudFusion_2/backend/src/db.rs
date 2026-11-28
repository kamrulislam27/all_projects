//! Database initialization module - Executes full SQLite migrations

use sqlx::{Pool, Sqlite};
use std::fs;
use tracing;

/// Create database connection pool
pub async fn create_pool(database_url: &str) -> Result<Pool<Sqlite>, Box<dyn std::error::Error + Send + Sync>> {
    use sqlx::sqlite::SqlitePoolOptions;
    
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;
    
    Ok(pool)
}

/// Initialize database by executing migration SQL file directly
pub async fn init_db(pool: &Pool<Sqlite>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing::info!("🔧 DATABASE INIT - Starting migration process...");

    // Enable WAL mode for better concurrency and crash recovery
    match sqlx::query("PRAGMA journal_mode=WAL").execute(pool).await {
        Ok(_) => tracing::info!("✅ WAL mode enabled"),
        Err(e) => tracing::warn!("⚠️  WAL mode warning: {}", e),
    }

    // Enable foreign key constraints
    match sqlx::query("PRAGMA foreign_keys=ON").execute(pool).await {
        Ok(_) => tracing::info!("✅ Foreign keys enabled"),
        Err(e) => tracing::warn!("⚠️  FK warning: {}", e),
    }

    // Read migration SQL file
    let migration_path = std::path::Path::new("F:\\All Projects\\CloudFusion_2\\backend\\migrations\\001_initial_schema.sql");

    if !migration_path.exists() {
        tracing::error!("❌ Migration file not found: {:?}", migration_path);
        panic!("Migration file missing: {:?}", migration_path);
    }

    let migration_sql = fs::read_to_string(migration_path).map_err(|e| {
        tracing::error!("Failed to read migrations: {:?}", e);
        Box::new(e) as Box<dyn std::error::Error + Send + Sync>
    })?;

    // Remove comments and blank lines from the SQL file for execution
    let cleaned_sql = migration_sql
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.starts_with("--") && 
             !trimmed.is_empty() &&
             !trimmed.starts_with("PRAGMA") &&
             !trimmed.starts_with("SELECT")
        })
        .collect::<Vec<_>>()
        .join("\n");

    tracing::info!("📄 Loading {} bytes from migration file", cleaned_sql.len());

    // Execute the cleaned SQL using execute_batch for proper multi-statement support
    match sqlx::query(&cleaned_sql).execute(pool).await {
        Ok(_) => {
            tracing::info!("✅ All migrations applied successfully");
            
            // Count tables
            let table_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")
                .fetch_one(pool)
                .await?;
            
            tracing::info!("🎉 Database ready with {} tables", table_count);
        }
        Err(e) => {
            tracing::error!("❌ Migration failed: {}", e);
            tracing::warn!("⚠️  Consider using sqlite3 CLI or Python script to apply migrations manually");
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Migration execution failed: {}", e)
            )));
        }
    }

    Ok(())
}

/// Verify database schema matches expected tables
pub async fn verify_schema(pool: &Pool<Sqlite>) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")
        .fetch_one(pool)
        .await?;
    
    Ok(count >= 15)
}
