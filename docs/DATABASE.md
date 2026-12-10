# 🗄️ HookSpy Database Documentation

This document provides detailed information about the HookSpy database schema, including table structures, relationships, and data management.

## Table of Contents

- [Overview](#overview)
- [Database Technology](#database-technology)
- [Schema Overview](#schema-overview)
- [Tables](#tables)
  - [Users](#users-table)
  - [Webhooks](#webhooks-table)
  - [Webhook Requests](#webhook-requests-table)
- [Relationships](#relationships)
- [Indexes](#indexes)
- [Data Management](#data-management)
- [Migrations](#migrations)
- [Backup and Restore](#backup-and-restore)

## Overview

HookSpy uses LibSQL, a SQLite-compatible embedded database, for data persistence. The database stores user information, webhook configurations, and all received webhook requests.

## Database Technology

- **Database**: LibSQL 0.6
- **File**: `hookspy.db` (configurable via `--database-path` flag)
- **Driver**: `libsql` Rust crate
- **Mode**: Local file-based storage
- **Connection**: Async with Arc<Mutex<Connection>> for thread safety

## Schema Overview

```mermaid
erDiagram
    USERS ||--o{ WEBHOOKS : "owns"
    WEBHOOKS ||--o{ WEBHOOK_REQUESTS : "receives"
    
    USERS {
        text id PK "UUID"
        text first_name "User first name"
        text last_name "User last name"
        text email "User email"
        text created_at "ISO 8601 timestamp"
    }
    
    WEBHOOKS {
        text id PK "UUID"
        text user_id FK "References users.id"
        text name "Webhook name"
        text created_at "ISO 8601 timestamp"
    }
    
    WEBHOOK_REQUESTS {
        text id PK "UUID"
        text webhook_id FK "References webhooks.id"
        text method "HTTP method"
        text headers "JSON string"
        text body "Raw request body"
        text received_at "ISO 8601 timestamp"
    }
```

## Tables

### Users Table

Stores user account information obtained from OAuth authentication.

```sql
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    email TEXT NOT NULL,
    created_at TEXT NOT NULL
);
```

#### Columns

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | TEXT | PRIMARY KEY | Unique user identifier (UUID v4) |
| `first_name` | TEXT | NOT NULL | User's first name from OAuth provider |
| `last_name` | TEXT | NOT NULL | User's last name from OAuth provider |
| `email` | TEXT | NOT NULL | User's email address |
| `created_at` | TEXT | NOT NULL | Account creation timestamp (ISO 8601) |

#### Example Data

```sql
INSERT INTO users VALUES (
    '123e4567-e89b-12d3-a456-426614174000',
    'John',
    'Doe',
    'john.doe@example.com',
    '2025-01-15T10:30:00.000Z'
);
```

#### Notes

- User IDs are generated from OAuth provider's user identifier
- Email is not unique by constraint (users can have multiple OAuth accounts)
- Users are created or updated during OAuth callback

---

### Webhooks Table

Stores webhook configurations created by users.

```sql
CREATE TABLE IF NOT EXISTS webhooks (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL
);
```

#### Columns

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | TEXT | PRIMARY KEY | Unique webhook identifier (UUID v4) |
| `user_id` | TEXT | NOT NULL | Owner user ID (references `users.id`) |
| `name` | TEXT | NOT NULL | User-defined webhook name |
| `created_at` | TEXT | NOT NULL | Webhook creation timestamp (ISO 8601) |
| `last_seen_at` | TEXT | | Last time the owner viewed the webhook's requests (ISO 8601) |
| `fault_enabled` | INTEGER | | Fault injection master switch (0/1) |
| `fault_probability` | INTEGER | | Share of requests the fault applies to (0-100) |
| `fault_delay_ms` | INTEGER | | Delay before responding, in milliseconds (0-600000) |
| `fault_action` | TEXT | | `none`, `status` or `drop` |
| `fault_status_code` | INTEGER | | Status returned when `fault_action` is `status` |

The `last_seen_at` and `fault_*` columns were added with `ALTER TABLE` after the
initial `CREATE TABLE`, so they are nullable; NULL reads back as the default
(fault injection off).

#### Example Data

```sql
INSERT INTO webhooks VALUES (
    '550e8400-e29b-41d4-a716-446655440000',
    '123e4567-e89b-12d3-a456-426614174000',
    'GitHub Push Events',
    '2025-01-15T11:00:00.000Z'
);
```

#### Notes

- Webhook IDs are generated using UUID v4
- The `user_id` establishes ownership (not enforced by foreign key constraint)
- Webhook URL is constructed as: `{domain}/api/webhooks/{id}`
- Deleting a webhook cascades to delete all associated requests

---

### Webhook Requests Table

Stores all HTTP requests received by webhooks.

```sql
CREATE TABLE IF NOT EXISTS webhook_requests (
    id TEXT PRIMARY KEY,
    webhook_id TEXT NOT NULL,
    method TEXT NOT NULL,
    headers TEXT NOT NULL,
    body TEXT NOT NULL,
    received_at TEXT NOT NULL,
    FOREIGN KEY (webhook_id) REFERENCES webhooks(id) ON DELETE CASCADE
);
```

#### Columns

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | TEXT | PRIMARY KEY | Unique request identifier (UUID v4) |
| `webhook_id` | TEXT | NOT NULL, FK | Associated webhook ID |
| `method` | TEXT | NOT NULL | HTTP method (GET, POST, etc.) |
| `headers` | TEXT | NOT NULL | JSON-serialized headers object |
| `body` | TEXT | NOT NULL | Raw request body as string |
| `received_at` | TEXT | NOT NULL | Request receipt timestamp (ISO 8601) |
| `caller_ip` | TEXT | | Caller IP (`X-Forwarded-For`, else socket address) |
| `duration_us` | INTEGER | | Server-side processing time in microseconds, excluding any injected delay |
| `fault_applied` | TEXT | | Label describing the fault applied to this request (e.g. `delayed 3000ms + status 503`); NULL when none was |

The `caller_ip`, `duration_us` and `fault_applied` columns were added with
`ALTER TABLE` after the initial `CREATE TABLE`, so they are nullable.

#### Example Data

```sql
INSERT INTO webhook_requests VALUES (
    '770e8400-e29b-41d4-a716-446655440002',
    '550e8400-e29b-41d4-a716-446655440000',
    'POST',
    '{"content-type":"application/json","user-agent":"GitHub-Hookshot/abc123"}',
    '{"event":"push","ref":"refs/heads/main","commits":[]}',
    '2025-01-15T12:00:00.000Z'
);
```

#### Notes

- Request IDs are generated using UUID v4
- Headers are stored as a JSON string (HashMap<String, String>)
- Body is stored as-is (no parsing or validation)
- Foreign key constraint ensures requests are deleted when webhook is deleted
- No automatic cleanup or retention policy (all requests are kept)

---

## Relationships

```mermaid
graph TD
    USER[User] -->|"1:N"| WEBHOOK[Webhook]
    WEBHOOK -->|"1:N"| REQUEST[Webhook Request]
    
    USER_DELETE[Delete User] -.->|Manual| WEBHOOK_DELETE[Delete Webhooks]
    WEBHOOK_DELETE -->|CASCADE| REQUEST_DELETE[Delete Requests]
    
    style USER fill:#e1f5ff
    style WEBHOOK fill:#fff4e1
    style REQUEST fill:#f0ffe1
    style USER_DELETE fill:#ffe1e1
    style WEBHOOK_DELETE fill:#ffe1e1
    style REQUEST_DELETE fill:#ffe1e1
```

### One-to-Many Relationships

1. **User → Webhooks**
   - One user can own multiple webhooks
   - Enforced at application level (not database constraint)
   - Query: `SELECT * FROM webhooks WHERE user_id = ?`

2. **Webhook → Webhook Requests**
   - One webhook can receive multiple requests
   - Enforced by foreign key with CASCADE delete
   - Query: `SELECT * FROM webhook_requests WHERE webhook_id = ?`

### Cascade Behavior

- **Delete Webhook**: Automatically deletes all associated `webhook_requests`
- **Delete User**: Must be handled at application level (delete user's webhooks first)

---

## Indexes

### Current Indexes

Currently, only primary key indexes are automatically created:

- `users.id` (PRIMARY KEY)
- `webhooks.id` (PRIMARY KEY)
- `webhook_requests.id` (PRIMARY KEY)

### Recommended Indexes for Performance

For production deployments with high traffic, consider adding these indexes:

```sql
-- Index for listing user's webhooks
CREATE INDEX idx_webhooks_user_id ON webhooks(user_id);

-- Index for webhook request lookups
CREATE INDEX idx_webhook_requests_webhook_id ON webhook_requests(webhook_id);

-- Index for chronological sorting
CREATE INDEX idx_webhook_requests_received_at ON webhook_requests(received_at DESC);

-- Composite index for user webhook requests
CREATE INDEX idx_webhook_requests_composite 
ON webhook_requests(webhook_id, received_at DESC);
```

### Query Optimization

```sql
-- Efficient query with index
SELECT * FROM webhooks WHERE user_id = ? ORDER BY created_at DESC;

-- Efficient query for recent requests
SELECT * FROM webhook_requests 
WHERE webhook_id = ? 
ORDER BY received_at DESC 
LIMIT 100;
```

---

## Data Management

### Data Access Objects (DAOs)

Database operations are abstracted through DAO structs:

#### UserDao

Located in `backend/src/dao/user.rs`

```rust
pub async fn create_or_update_user(
    conn: Connection,
    id: String,
    first_name: String,
    last_name: String,
    email: String,
) -> Result<User, libsql::Error>
```

#### WebhookDao

Located in `backend/src/dao/webhook.rs`

```rust
pub async fn create_webhook(
    &self,
    conn: Connection,
    user_id: &str,
    name: &str,
) -> Result<Webhook, anyhow::Error>

pub async fn get_webhooks(
    &self,
    conn: Connection,
    user_id: &str,
) -> Result<Vec<Webhook>, anyhow::Error>

pub async fn get_webhook(
    &self,
    conn: Connection,
    user_id: &str,
    webhook_id: &str,
) -> Result<Webhook, anyhow::Error>

pub async fn delete_webhook(
    &self,
    conn: Connection,
    user_id: &str,
    webhook_id: &str,
) -> Result<(), anyhow::Error>

pub async fn create_webhook_request(
    &self,
    conn: Connection,
    webhook_id: String,
    headers: String,
    body: String,
) -> Result<WebhookRequest, anyhow::Error>

pub async fn get_webhook_requests(
    &self,
    conn: Connection,
    webhook_id: &str,
) -> Result<Vec<WebhookRequest>, anyhow::Error>
```

### Connection Management

```rust
// Database connection is wrapped in Arc<Mutex<>> for thread safety
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    // ... other fields
}

// Usage in handlers
let db = state.db.lock().await;
let result = webhook_dao.get_webhook(db.clone(), user_id, webhook_id).await?;
```

---

## Migrations

### Database Initialization

The database schema is initialized automatically on first run:

```rust
// backend/src/model/db.rs
pub async fn init_db(conn: &Connection) -> Result<(), libsql::Error> {
    // Creates tables if they don't exist
    conn.execute("CREATE TABLE IF NOT EXISTS users (...)", ()).await?;
    conn.execute("CREATE TABLE IF NOT EXISTS webhooks (...)", ()).await?;
    conn.execute("CREATE TABLE IF NOT EXISTS webhook_requests (...)", ()).await?;
    Ok(())
}
```

### Schema Changes

Currently, there is no migration system. Schema changes require:

1. Update `init_db()` function with new schema
2. Manual migration of existing database
3. Or delete and recreate database (data loss)

**Recommended for Production**: Implement a migration system like:
- `refinery` crate
- `sea-orm-migration`
- Custom SQL migration files

---

## Backup and Restore

### Manual Backup

```bash
# Copy database file
cp hookspy.db hookspy.db.backup

# With timestamp
cp hookspy.db "hookspy.db.backup.$(date +%Y%m%d_%H%M%S)"
```

### Automated Backup Script

```bash
#!/bin/bash
# backup.sh

DB_PATH="hookspy.db"
BACKUP_DIR="backups"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

mkdir -p "$BACKUP_DIR"
cp "$DB_PATH" "$BACKUP_DIR/hookspy.db.$TIMESTAMP"

# Keep only last 7 days of backups
find "$BACKUP_DIR" -name "hookspy.db.*" -mtime +7 -delete

echo "Backup created: $BACKUP_DIR/hookspy.db.$TIMESTAMP"
```

### Restore from Backup

```bash
# Stop the application
pkill hookspy

# Restore database
cp hookspy.db.backup hookspy.db

# Restart application
./hookspy
```

### SQLite Dump

```bash
# Export to SQL
sqlite3 hookspy.db .dump > hookspy.sql

# Import from SQL
sqlite3 hookspy_new.db < hookspy.sql
```

---

## Database Queries

### Common Queries

#### Get user's webhooks with request count

```sql
SELECT 
    w.id,
    w.name,
    w.created_at,
    COUNT(wr.id) as request_count
FROM webhooks w
LEFT JOIN webhook_requests wr ON w.id = wr.webhook_id
WHERE w.user_id = ?
GROUP BY w.id, w.name, w.created_at
ORDER BY w.created_at DESC;
```

#### Get recent webhook requests

```sql
SELECT *
FROM webhook_requests
WHERE webhook_id = ?
ORDER BY received_at DESC
LIMIT 50;
```

#### Get webhook activity summary

```sql
SELECT 
    DATE(received_at) as date,
    COUNT(*) as request_count
FROM webhook_requests
WHERE webhook_id = ?
GROUP BY DATE(received_at)
ORDER BY date DESC;
```

#### Find webhooks with no requests

```sql
SELECT w.*
FROM webhooks w
LEFT JOIN webhook_requests wr ON w.id = wr.webhook_id
WHERE w.user_id = ?
AND wr.id IS NULL;
```

---

## Data Retention

### Current Policy

- **No automatic cleanup**: All data is retained indefinitely
- **Manual cleanup required**: Users must delete webhooks manually

### Recommended Policies

For production deployments, consider implementing:

1. **Request Retention**
   ```sql
   -- Delete requests older than 30 days
   DELETE FROM webhook_requests
   WHERE received_at < datetime('now', '-30 days');
   ```

2. **Inactive Webhook Cleanup**
   ```sql
   -- Delete webhooks with no requests in 90 days
   DELETE FROM webhooks
   WHERE id NOT IN (
       SELECT DISTINCT webhook_id
       FROM webhook_requests
       WHERE received_at > datetime('now', '-90 days')
   );
   ```

3. **Request Limit Per Webhook**
   ```sql
   -- Keep only last 1000 requests per webhook
   DELETE FROM webhook_requests
   WHERE id NOT IN (
       SELECT id FROM webhook_requests
       WHERE webhook_id = ?
       ORDER BY received_at DESC
       LIMIT 1000
   );
   ```

---

## Database Monitoring

### Database Size

```bash
# Check database file size
ls -lh hookspy.db

# Check table sizes (using sqlite3)
sqlite3 hookspy.db "
SELECT 
    name,
    SUM(pgsize) as size
FROM dbstat
GROUP BY name;
"
```

### Query Performance

```sql
-- Enable query analysis
EXPLAIN QUERY PLAN 
SELECT * FROM webhook_requests WHERE webhook_id = ?;

-- Check table statistics
ANALYZE;
```

### Vacuum Database

```bash
# Reclaim unused space
sqlite3 hookspy.db "VACUUM;"
```

---

## Security Considerations

1. **File Permissions**
   - Database file should be readable/writable only by application user
   - `chmod 600 hookspy.db`

2. **SQL Injection Protection**
   - All queries use parameterized statements
   - No string concatenation for SQL queries

3. **Data Privacy**
   - Webhook requests may contain sensitive data
   - Consider encryption at rest for production
   - Implement data retention policies

4. **Access Control**
   - Users can only access their own webhooks (enforced in application)
   - No direct database access from frontend

---

## Troubleshooting

### Database Locked

**Error**: `database is locked`

**Solution**:
```bash
# Check for multiple connections
lsof hookspy.db

# Ensure only one instance is running
pkill hookspy
```

### Corrupted Database

**Error**: `database disk image is malformed`

**Solution**:
```bash
# Check integrity
sqlite3 hookspy.db "PRAGMA integrity_check;"

# Attempt recovery
sqlite3 hookspy.db ".recover" | sqlite3 hookspy_recovered.db
```

### Performance Issues

**Symptoms**: Slow queries, high CPU usage

**Solutions**:
1. Add indexes (see [Indexes](#indexes) section)
2. Implement data retention policies
3. Run VACUUM to optimize file
4. Consider moving to client/server database for high scale

---

*Last updated: 2025-01-15*