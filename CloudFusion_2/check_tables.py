import sqlite3

db_path = r"F:\All Projects\CloudFusion_2\data\cloudfusion.db"

conn = sqlite3.connect(db_path)
cursor = conn.cursor()

# Get all tables
cursor.execute("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
tables = [row[0] for row in cursor.fetchall()]

print("=" * 60)
print(f"Tables in database: {db_path}")
print("=" * 60)

for table in tables:
    print(f"  - {table}")

print(f"\nTotal: {len(tables)} tables")
conn.close()
