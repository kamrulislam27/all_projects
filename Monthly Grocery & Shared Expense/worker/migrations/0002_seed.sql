-- 0002_seed.sql — default household and the three household members.
-- Stable IDs: renaming a member later must never break historical expense/payment/settlement links.
INSERT INTO households (id, name, currency, created_at)
VALUES ('household-main', 'My Household', '¥', '2026-01-01T00:00:00.000Z');

INSERT INTO members (id, household_id, name, is_active, created_at, updated_at)
VALUES
  ('member-1', 'household-main', 'Person 1', 1, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z'),
  ('member-2', 'household-main', 'Person 2', 1, '2026-01-01T00:00:01.000Z', '2026-01-01T00:00:01.000Z'),
  ('member-3', 'household-main', 'Person 3', 1, '2026-01-01T00:00:02.000Z', '2026-01-01T00:00:02.000Z');

INSERT INTO settings (id, household_id, setting_key, setting_value, updated_at)
VALUES
  ('setting-accounting-period', 'household-main', 'accountingPeriod', 'calendar month', '2026-01-01T00:00:00.000Z'),
  ('setting-app-config', 'household-main', 'appConfig', '{}', '2026-01-01T00:00:00.000Z');
