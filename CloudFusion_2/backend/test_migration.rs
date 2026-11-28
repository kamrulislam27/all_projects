fn main() {
    println!("🔧 Testing SQLx migration...");
    
    let db_path = "F:\\All Projects\\CloudFusion_2\\backend\\cloudfusion.db";
    
    // Create empty database file first
    std::fs::write(db_path, b"").expect("Failed to create DB file");
    println!("✅ Created database file: {}", db_path);
    
    // Read migrations
    let migration_sql = std::fs::read_to_string("migrations/001_initial_schema.sql")
        .expect("Failed to load migrations");
    
    println!("📄 Loaded {} bytes of SQL", migration_sql.len());
    
    // Count statements
    let statements: Vec<&str> = migration_sql
        .split(';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && !s.starts_with("--"))
        .collect();
    
    println!("🔧 Found {} SQL statements to execute", statements.len());
    println!("\nFirst 5 statements:");
    for (i, stmt) in statements.iter().take(5).enumerate() {
        println!("  [{}] {}", i + 1, &stmt[..60.min(stmt.len())]);
    }
    
    println!("\n⚠️  To actually run migrations, use:");
    println!("   $env:CLOUDFUSION_ENV='development'");
    println!("   $env:DATABASE_URL='sqlite:cloudfusion.db'");
    println!("   cd backend");
    println!("   cargo build && .\\target\\debug\\cloudfusion-backend.exe");
}
