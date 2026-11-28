import sqlite3

db_path = r"F:\All Projects\CloudFusion_2\data\cloudfusion.db"
migration_path = r"F:\All Projects\CloudFusion_2\backend\migrations\002_additional_tables.sql"

conn = sqlite3.connect(db_path)
cursor = conn.cursor()

print("=" * 60)
print("EXECUTING MIGRATION")
print("=" * 60)
print(f"Executing migration: {migration_path}")
print("=" * 60)
print("EXECUTING MIGRATION")
print("=" * 60)

with open(migration_path, 'r') as f:
    sql_script = f.read()

# Execute all SQL statements
cursor.executescript(sql_script)

conn.commit()

# Verify tables created
cursor.execute("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
tables = [row[0] for row in cursor.fetchall()]

print("\n[SUCCESS] All tables successfully created!")
print(f"\nTotal tables now: {len(tables)}")
for table in tables:
    print(f"  - {table}")

conn.close()
