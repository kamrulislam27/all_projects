-- 0001_init.sql — core schema for Monthly Grocery & Shared Expense Tracker (Cloudflare D1 / SQLite)
CREATE TABLE households (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  currency TEXT NOT NULL DEFAULT 'CNY',
  created_at TEXT NOT NULL
);

CREATE TABLE members (
  id TEXT PRIMARY KEY,
  household_id TEXT NOT NULL,
  name TEXT NOT NULL,
  is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (household_id) REFERENCES households(id)
);

CREATE TABLE expenses (
  id TEXT PRIMARY KEY,
  household_id TEXT NOT NULL,
  purchase_date TEXT NOT NULL,
  item_name TEXT NOT NULL,
  quantity REAL NOT NULL CHECK (quantity > 0),
  amount_minor INTEGER NOT NULL CHECK (amount_minor >= 0),
  purchased_from TEXT NOT NULL,
  category TEXT,
  notes TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (household_id) REFERENCES households(id)
);

CREATE TABLE payments (
  id TEXT PRIMARY KEY,
  household_id TEXT NOT NULL,
  member_id TEXT NOT NULL,
  payment_date TEXT NOT NULL,
  amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
  payment_method TEXT,
  notes TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (household_id) REFERENCES households(id),
  FOREIGN KEY (member_id) REFERENCES members(id)
);

CREATE TABLE settlements (
  id TEXT PRIMARY KEY,
  household_id TEXT NOT NULL,
  month TEXT NOT NULL,
  from_member_id TEXT NOT NULL,
  to_member_id TEXT NOT NULL,
  amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
  status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'completed')),
  settlement_date TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (household_id) REFERENCES households(id),
  FOREIGN KEY (from_member_id) REFERENCES members(id),
  FOREIGN KEY (to_member_id) REFERENCES members(id)
);

CREATE TABLE settings (
  id TEXT PRIMARY KEY,
  household_id TEXT NOT NULL,
  setting_key TEXT NOT NULL,
  setting_value TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (household_id) REFERENCES households(id),
  UNIQUE (household_id, setting_key)
);

CREATE INDEX idx_members_household ON members (household_id, created_at, id);
CREATE INDEX idx_expenses_household_date ON expenses (household_id, purchase_date);
CREATE INDEX idx_expenses_household_shop ON expenses (household_id, purchased_from);
CREATE INDEX idx_payments_household_date ON payments (household_id, payment_date);
CREATE INDEX idx_payments_household_member ON payments (household_id, member_id, payment_date);
CREATE INDEX idx_settlements_household_month_status ON settlements (household_id, month, status);
CREATE INDEX idx_settings_household_key ON settings (household_id, setting_key);
