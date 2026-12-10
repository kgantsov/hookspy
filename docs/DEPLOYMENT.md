# 🚀 HookSpy Deployment Guide

This document provides comprehensive instructions for deploying HookSpy in various environments, from local development to production.

## Table of Contents

- [Development Setup](#development-setup)
- [Build Process](#build-process)
- [Deployment Options](#deployment-options)
- [Production Deployment](#production-deployment)
- [Docker Deployment](#docker-deployment)
- [Environment Configuration](#environment-configuration)
- [Monitoring and Logging](#monitoring-and-logging)
- [Security Best Practices](#security-best-practices)

## Development Setup

### Prerequisites

```bash
# Install Rust (1.70+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Trunk (frontend build tool)
cargo install trunk

# Install wasm target
rustup target add wasm32-unknown-unknown

# Verify installations
rustc --version
cargo --version
trunk --version
```

### Local Development Workflow

```mermaid
graph LR
    START[Start Development] --> FRONTEND[Start Frontend<br/>trunk serve]
    START --> BACKEND[Start Backend<br/>cargo run]
    
    FRONTEND --> WATCH1[Watch Mode<br/>Port 8080]
    BACKEND --> WATCH2[Watch Mode<br/>Port 3000]
    
    WATCH1 -.->|Hot Reload| BROWSER[Browser]
    WATCH2 -.->|API Calls| BROWSER
    
    CODE[Code Changes] --> WATCH1
    CODE --> WATCH2
    
    style START fill:#e1f5ff
    style FRONTEND fill:#ffe1e1
    style BACKEND fill:#e1ffe1
    style BROWSER fill:#fff4e1
```

#### Step 1: Environment Variables

Create a `.env` file in the project root:

```bash
# OAuth Configuration (required)
OAUTH_CLIENT_ID=your_oauth_client_id
OAUTH_CLIENT_SECRET=your_oauth_client_secret
OAUTH_AUTH_URL=https://accounts.google.com/o/oauth2/v2/auth
OAUTH_TOKEN_URL=https://oauth2.googleapis.com/token
OAUTH_REDIRECT_URL=http://localhost:3000/api/auth/callback

# JWT Secret (required, minimum 32 characters)
JWT_SECRET=your-super-secret-jwt-key-at-least-32-chars-long

# Optional: Logging
RUST_LOG=debug
```

#### Step 2: Start Frontend Dev Server

```bash
# Terminal 1: Frontend with hot reload
cd frontend
trunk serve

# Frontend will be available at http://localhost:8080
# Auto-reloads on file changes
```

#### Step 3: Start Backend Server

```bash
# Terminal 2: Backend with database
cd backend
source ../.env  # Load environment variables
cargo run -- -d http://localhost:8080

# Backend API at http://localhost:3000/api
# Proxies frontend from http://localhost:8080
```

#### Step 4: Access Application

Open your browser at `http://localhost:8080`

---

## Build Process

### Build Workflow Diagram

```mermaid
graph TB
    START[Start Build] --> BUILD_FE[Build Frontend]
    
    BUILD_FE --> TRUNK[trunk build --release]
    TRUNK --> OPTIMIZE[Optimize WASM<br/>opt-level = 'z'<br/>LTO enabled]
    OPTIMIZE --> DIST[Generate dist/ folder<br/>HTML, CSS, JS, WASM]
    
    DIST --> EMBED[Embed Assets]
    EMBED --> RUST_EMBED[rust-embed macro<br/>Compile-time embedding]
    
    BUILD_BE[Build Backend] --> CARGO[cargo build --release]
    RUST_EMBED --> CARGO
    
    CARGO --> BINARY[Single Executable<br/>backend/target/release/hookspy]
    
    style START fill:#e1f5ff
    style TRUNK fill:#ffe1f0
    style RUST_EMBED fill:#f0ffe1
    style BINARY fill:#fff4e1
```

### Full Build Command

```bash
# From project root
make build

# This executes:
# 1. cd frontend && trunk build --release
# 2. cd backend && cargo build --release
```

### Manual Build Steps

```bash
# Step 1: Build frontend
cd frontend
trunk build --release
cd ..

# Step 2: Build backend (embeds frontend)
cd backend
cargo build --release
cd ..

# Binary location: backend/target/release/hookspy
```

### Build Artifacts

```
backend/target/release/
├── hookspy              # Main executable (50-100 MB)
└── hookspy.d            # Debug symbols

frontend/dist/           # Embedded in binary
├── index.html
├── hookspy-ui.js
├── hookspy-ui_bg.wasm   # WebAssembly binary
└── style.css
```

---

## Deployment Options

### Deployment Architecture Options

```mermaid
graph TB
    subgraph "Option 1: Single Server"
        BINARY1[HookSpy Binary]
        DB1[(SQLite DB)]
        BINARY1 --> DB1
    end
    
    subgraph "Option 2: Reverse Proxy"
        NGINX[Nginx/Caddy]
        BINARY2[HookSpy Binary]
        DB2[(SQLite DB)]
        NGINX --> BINARY2
        BINARY2 --> DB2
    end
    
    subgraph "Option 3: Container"
        DOCKER[Docker Container]
        VOLUME[(Volume Mount)]
        DOCKER --> VOLUME
    end
    
    CLIENT[Clients] --> BINARY1
    CLIENT --> NGINX
    CLIENT --> DOCKER
    
    style BINARY1 fill:#e1f5ff
    style NGINX fill:#ffe1e1
    style DOCKER fill:#e1ffe1
```

---

## Production Deployment

### System Requirements

- **OS**: Linux (Ubuntu 20.04+, Debian 11+, etc.)
- **CPU**: 1 core minimum, 2+ recommended
- **RAM**: 512 MB minimum, 1 GB+ recommended
- **Disk**: 500 MB for binary + database storage
- **Network**: Public IP or domain name

### Deployment Steps

#### 1. Build on Development Machine

```bash
# Build for production
make build

# Binary is at: backend/target/release/hookspy
```

#### 2. Transfer to Server

```bash
# Using SCP
scp backend/target/release/hookspy user@server:/opt/hookspy/

# Or build directly on server
ssh user@server
git clone https://github.com/your-repo/hookspy
cd hookspy
make build
```

#### 3. Create Service User

```bash
# Create dedicated user
sudo useradd -r -s /bin/false hookspy

# Create directories
sudo mkdir -p /opt/hookspy
sudo mkdir -p /var/lib/hookspy
sudo mkdir -p /var/log/hookspy

# Set ownership
sudo chown -R hookspy:hookspy /opt/hookspy
sudo chown -R hookspy:hookspy /var/lib/hookspy
sudo chown -R hookspy:hookspy /var/log/hookspy
```

#### 4. Create Environment File

```bash
sudo nano /opt/hookspy/.env
```

```bash
OAUTH_CLIENT_ID=your_production_client_id
OAUTH_CLIENT_SECRET=your_production_client_secret
OAUTH_AUTH_URL=https://accounts.google.com/o/oauth2/v2/auth
OAUTH_TOKEN_URL=https://oauth2.googleapis.com/token
OAUTH_REDIRECT_URL=https://your-domain.com/api/auth/callback
JWT_SECRET=your-production-jwt-secret-min-32-chars
RUST_LOG=info
```

```bash
# Secure the file
sudo chmod 600 /opt/hookspy/.env
sudo chown hookspy:hookspy /opt/hookspy/.env
```

#### 5. Create Systemd Service

```bash
sudo nano /etc/systemd/system/hookspy.service
```

```ini
[Unit]
Description=HookSpy Webhook Testing Service
After=network.target

[Service]
Type=simple
User=hookspy
Group=hookspy
WorkingDirectory=/opt/hookspy
EnvironmentFile=/opt/hookspy/.env

ExecStart=/opt/hookspy/hookspy \
    --address 0.0.0.0:3000 \
    --domain https://your-domain.com \
    --database-path /var/lib/hookspy/hookspy.db

Restart=always
RestartSec=10

# Security settings
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/hookspy /var/log/hookspy

# Logging
StandardOutput=journal
StandardError=journal
SyslogIdentifier=hookspy

[Install]
WantedBy=multi-user.target
```

#### 6. Start Service

```bash
# Reload systemd
sudo systemctl daemon-reload

# Enable service to start on boot
sudo systemctl enable hookspy

# Start service
sudo systemctl start hookspy

# Check status
sudo systemctl status hookspy

# View logs
sudo journalctl -u hookspy -f
```

### Reverse Proxy Setup

#### Nginx Configuration

```bash
sudo nano /etc/nginx/sites-available/hookspy
```

```nginx
upstream hookspy {
    server 127.0.0.1:3000;
}

server {
    listen 80;
    server_name your-domain.com;
    
    # Redirect to HTTPS
    return 301 https://$server_name$request_uri;
}

server {
    listen 443 ssl http2;
    server_name your-domain.com;
    
    # SSL Configuration
    ssl_certificate /etc/letsencrypt/live/your-domain.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/your-domain.com/privkey.pem;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers HIGH:!aNULL:!MD5;
    
    # Logging
    access_log /var/log/nginx/hookspy-access.log;
    error_log /var/log/nginx/hookspy-error.log;
    
    # Proxy settings
    location / {
        proxy_pass http://hookspy;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        # WebSocket support
        proxy_read_timeout 86400;
    }
    
    # Increase body size for large webhook payloads
    client_max_body_size 10M;
}
```

```bash
# Enable site
sudo ln -s /etc/nginx/sites-available/hookspy /etc/nginx/sites-enabled/

# Test configuration
sudo nginx -t

# Reload Nginx
sudo systemctl reload nginx
```

#### Caddy Configuration

```bash
sudo nano /etc/caddy/Caddyfile
```

```caddy
your-domain.com {
    reverse_proxy localhost:3000
    
    # Automatic HTTPS with Let's Encrypt
    # WebSocket support is automatic
    
    # Logging
    log {
        output file /var/log/caddy/hookspy.log
    }
}
```

```bash
# Reload Caddy
sudo systemctl reload caddy
```

---

## Docker Deployment

### Dockerfile

Create `Dockerfile` in project root:

```dockerfile
# Build stage for frontend
FROM rust:1.75-slim as frontend-builder

WORKDIR /app

# Install trunk and wasm target
RUN cargo install trunk
RUN rustup target add wasm32-unknown-unknown

# Copy frontend
COPY frontend ./frontend
WORKDIR /app/frontend

# Build frontend
RUN trunk build --release

# Build stage for backend
FROM rust:1.75-slim as backend-builder

WORKDIR /app

# Copy backend source
COPY backend ./backend
COPY --from=frontend-builder /app/frontend/dist ./frontend/dist

WORKDIR /app/backend

# Build backend
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -r -s /bin/false hookspy

# Create directories
RUN mkdir -p /app /data && \
    chown -R hookspy:hookspy /app /data

# Copy binary
COPY --from=backend-builder /app/backend/target/release/hookspy /app/hookspy
RUN chown hookspy:hookspy /app/hookspy

USER hookspy
WORKDIR /app

# Expose port
EXPOSE 3000

# Volume for database
VOLUME ["/data"]

# Run application
ENTRYPOINT ["/app/hookspy"]
CMD ["--address", "0.0.0.0:3000", "--database-path", "/data/hookspy.db"]
```

### Docker Compose

Create `docker-compose.yml`:

```yaml
version: '3.8'

services:
  hookspy:
    build: .
    container_name: hookspy
    restart: unless-stopped
    
    ports:
      - "3000:3000"
    
    environment:
      - OAUTH_CLIENT_ID=${OAUTH_CLIENT_ID}
      - OAUTH_CLIENT_SECRET=${OAUTH_CLIENT_SECRET}
      - OAUTH_AUTH_URL=${OAUTH_AUTH_URL}
      - OAUTH_TOKEN_URL=${OAUTH_TOKEN_URL}
      - OAUTH_REDIRECT_URL=${OAUTH_REDIRECT_URL}
      - JWT_SECRET=${JWT_SECRET}
      - RUST_LOG=info
    
    volumes:
      - hookspy-data:/data
    
    command: >
      --address 0.0.0.0:3000
      --domain https://your-domain.com
      --database-path /data/hookspy.db

volumes:
  hookspy-data:
    driver: local
```

### Docker Commands

```bash
# Build image
docker build -t hookspy:latest .

# Run container
docker run -d \
  --name hookspy \
  -p 3000:3000 \
  -v hookspy-data:/data \
  --env-file .env \
  hookspy:latest \
  --domain https://your-domain.com

# Using Docker Compose
docker-compose up -d

# View logs
docker logs -f hookspy

# Stop container
docker stop hookspy

# Backup database
docker cp hookspy:/data/hookspy.db ./hookspy.db.backup
```

---

## Environment Configuration

### Required Variables

| Variable | Description | Example |
|----------|-------------|---------|
| `OAUTH_CLIENT_ID` | OAuth provider client ID | `123456789.apps.googleusercontent.com` |
| `OAUTH_CLIENT_SECRET` | OAuth provider secret | `GOCSPX-abc123...` |
| `OAUTH_AUTH_URL` | OAuth authorization URL | `https://accounts.google.com/o/oauth2/v2/auth` |
| `OAUTH_TOKEN_URL` | OAuth token exchange URL | `https://oauth2.googleapis.com/token` |
| `OAUTH_REDIRECT_URL` | OAuth callback URL | `https://your-domain.com/api/auth/callback` |
| `JWT_SECRET` | JWT signing secret (min 32 chars) | `your-secret-key-min-32-chars` |

### Optional Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `RUST_LOG` | Logging level | `info` |

### OAuth Provider Setup

#### Google OAuth

1. Go to [Google Cloud Console](https://console.cloud.google.com/)
2. Create a new project or select existing
3. Enable Google+ API
4. Go to Credentials → Create Credentials → OAuth 2.0 Client ID
5. Configure consent screen
6. Add authorized redirect URI: `https://your-domain.com/api/auth/callback`
7. Copy Client ID and Client Secret

#### GitHub OAuth

1. Go to GitHub Settings → Developer settings → OAuth Apps
2. Create new OAuth App
3. Authorization callback URL: `https://your-domain.com/api/auth/callback`
4. Copy Client ID and generate Client Secret

---

## Monitoring and Logging

### Systemd Logs

```bash
# Real-time logs
sudo journalctl -u hookspy -f

# Last 100 lines
sudo journalctl -u hookspy -n 100

# Since specific time
sudo journalctl -u hookspy --since "2025-01-15 10:00:00"

# Errors only
sudo journalctl -u hookspy -p err
```

### Application Metrics

```bash
# Check service status
sudo systemctl status hookspy

# Check resource usage
ps aux | grep hookspy
htop -p $(pgrep hookspy)

# Database size
du -h /var/lib/hookspy/hookspy.db
```

### Health Check Endpoint

```bash
# Check if service is responding
curl http://localhost:3000/api/health

# Expected: 200 OK
```

### Monitoring Script

Create `/opt/hookspy/monitor.sh`:

```bash
#!/bin/bash

URL="http://localhost:3000/api/health"
MAX_RETRIES=3

for i in $(seq 1 $MAX_RETRIES); do
    if curl -f -s -o /dev/null "$URL"; then
        echo "$(date): Service is healthy"
        exit 0
    fi
    sleep 5
done

echo "$(date): Service is unhealthy, restarting..."
systemctl restart hookspy
```

Add to crontab:

```bash
# Run every 5 minutes
*/5 * * * * /opt/hookspy/monitor.sh >> /var/log/hookspy/monitor.log 2>&1
```

---

## Security Best Practices

### Checklist

- [ ] Use HTTPS in production (Let's Encrypt)
- [ ] Set strong JWT_SECRET (32+ random characters)
- [ ] Restrict database file permissions (600)
- [ ] Run service as non-root user
- [ ] Enable systemd security features
- [ ] Configure firewall (allow only 80, 443)
- [ ] Regular security updates
- [ ] Monitor logs for suspicious activity
- [ ] Implement rate limiting (Nginx/Caddy)
- [ ] Regular database backups
- [ ] Rotate JWT secrets periodically
- [ ] Use environment variables (never hardcode secrets)

### Firewall Configuration

```bash
# UFW (Ubuntu/Debian)
sudo ufw allow 22/tcp   # SSH
sudo ufw allow 80/tcp   # HTTP
sudo ufw allow 443/tcp  # HTTPS
sudo ufw enable

# Firewalld (CentOS/RHEL)
sudo firewall-cmd --permanent --add-service=ssh
sudo firewall-cmd --permanent --add-service=http
sudo firewall-cmd --permanent --add-service=https
sudo firewall-cmd --reload
```

### SSL/TLS with Let's Encrypt

```bash
# Install Certbot
sudo apt install certbot python3-certbot-nginx

# Obtain certificate (Nginx)
sudo certbot --nginx -d your-domain.com

# Auto-renewal
sudo certbot renew --dry-run

# Cron job (already configured by certbot)
0 12 * * * /usr/bin/certbot renew --quiet
```

---

## Troubleshooting

### Service Won't Start

```bash
# Check status
sudo systemctl status hookspy

# Check logs
sudo journalctl -u hookspy -n 50

# Common issues:
# - Missing environment variables
# - Database permission issues
# - Port already in use
```

### Database Errors

```bash
# Check permissions
ls -la /var/lib/hookspy/

# Fix permissions
sudo chown hookspy:hookspy /var/lib/hookspy/hookspy.db
sudo chmod 600 /var/lib/hookspy/hookspy.db
```

### WebSocket Connection Issues

Check Nginx/Caddy configuration for WebSocket support:
- `proxy_http_version 1.1`
- `proxy_set_header Upgrade $http_upgrade`
- `proxy_set_header Connection "upgrade"`

---

*Last updated: 2025-01-15*