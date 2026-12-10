# ⚡ HookSpy Quick Start Guide

Get up and running with HookSpy in minutes! This guide provides step-by-step instructions with visual diagrams to help you get started quickly.

## 🎯 What You'll Learn

By the end of this guide, you'll be able to:
- ✅ Set up your development environment
- ✅ Run HookSpy locally
- ✅ Create your first webhook
- ✅ Test webhook delivery
- ✅ View requests in real-time

## 📋 Prerequisites Checklist

Before starting, ensure you have:

- [ ] Rust 1.70 or later installed
- [ ] Git installed
- [ ] OAuth provider credentials (Google, GitHub, etc.)
- [ ] A terminal/command prompt
- [ ] 15 minutes of time

## 🚀 Quick Start Flow

```mermaid
graph LR
    A[Install Prerequisites] --> B[Clone Repository]
    B --> C[Configure Environment]
    C --> D[Build Application]
    D --> E[Start Services]
    E --> F[Create Webhook]
    F --> G[Test Webhook]
    
    style A fill:#e1f5ff
    style D fill:#ffe1e1
    style E fill:#e1ffe1
    style G fill:#fff4e1
```

## Step 1: Install Prerequisites

### Install Rust

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow prompts and restart terminal
source $HOME/.cargo/env

# Verify installation
rustc --version
cargo --version
```

Expected output:
```
rustc 1.75.0 (or later)
cargo 1.75.0 (or later)
```

### Install Trunk

```bash
# Install Trunk for frontend builds
cargo install trunk

# Add WebAssembly target
rustup target add wasm32-unknown-unknown

# Verify installation
trunk --version
```

### Visual: Installation Flow

```mermaid
sequenceDiagram
    participant You
    participant Terminal
    participant Rust
    participant Cargo
    
    You->>Terminal: curl rust installer
    Terminal->>Rust: Install rustup
    Rust-->>You: ✅ Rust installed
    
    You->>Cargo: cargo install trunk
    Cargo->>Cargo: Download & build
    Cargo-->>You: ✅ Trunk installed
    
    You->>Rust: rustup target add wasm
    Rust-->>You: ✅ WASM target added
```

## Step 2: Clone and Setup

### Clone Repository

```bash
# Clone the repository
git clone https://github.com/your-username/hookspy.git
cd hookspy

# Verify structure
ls -la
```

You should see:
```
backend/
frontend/
docs/
Makefile
LICENSE
README.md
```

### Project Structure Overview

```mermaid
graph TB
    ROOT[hookspy/]
    ROOT --> BACKEND[backend/]
    ROOT --> FRONTEND[frontend/]
    ROOT --> DOCS[docs/]
    ROOT --> MAKE[Makefile]
    
    BACKEND --> BE_SRC[src/]
    BACKEND --> BE_CARGO[Cargo.toml]
    
    FRONTEND --> FE_SRC[src/]
    FRONTEND --> FE_CARGO[Cargo.toml]
    
    BE_SRC --> HANDLERS[handlers/]
    BE_SRC --> DAO[dao/]
    BE_SRC --> MODELS[model/]
    
    FE_SRC --> PAGES[pages/]
    FE_SRC --> COMPONENTS[components/]
    
    style ROOT fill:#e1f5ff
    style BACKEND fill:#ffe1e1
    style FRONTEND fill:#e1ffe1
```

## Step 3: Configure Environment

### Set Up OAuth Provider

Choose one option:

#### Option A: Google OAuth

1. Go to [Google Cloud Console](https://console.cloud.google.com/)
2. Create new project or select existing
3. Navigate to: APIs & Services → Credentials
4. Create OAuth 2.0 Client ID
5. Set redirect URI: `http://localhost:3000/api/auth/callback`
6. Copy Client ID and Client Secret

#### Option B: GitHub OAuth

1. Go to [GitHub Settings](https://github.com/settings/developers)
2. Click "New OAuth App"
3. Fill in details:
   - Homepage URL: `http://localhost:3000`
   - Callback URL: `http://localhost:3000/api/auth/callback`
4. Copy Client ID and Client Secret

### Create Environment File

```bash
# Create .env file in project root
cat > .env << 'EOF'
# OAuth Configuration (Google)
OAUTH_CLIENT_ID=your-client-id-here.apps.googleusercontent.com
OAUTH_CLIENT_SECRET=your-client-secret-here
OAUTH_AUTH_URL=https://accounts.google.com/o/oauth2/v2/auth
OAUTH_TOKEN_URL=https://oauth2.googleapis.com/token
OAUTH_REDIRECT_URL=http://localhost:3000/api/auth/callback

# JWT Secret (generate a random 32+ character string)
JWT_SECRET=change-this-to-a-random-32-char-string-for-production

# Optional: Logging
RUST_LOG=info
EOF

# Edit the file with your actual credentials
nano .env  # or vim, code, etc.
```

### Generate Strong JWT Secret

```bash
# Generate random secret (Mac/Linux)
openssl rand -base64 32

# Or use this one-liner
cat /dev/urandom | LC_ALL=C tr -dc 'a-zA-Z0-9' | fold -w 32 | head -n 1
```

### Configuration Flow

```mermaid
graph LR
    A[OAuth Provider] -->|Client ID & Secret| B[.env File]
    C[Random Generator] -->|JWT Secret| B
    B -->|Load at Runtime| D[HookSpy Backend]
    
    style A fill:#e1f5ff
    style B fill:#ffe1e1
    style D fill:#e1ffe1
```

## Step 4: Build the Application

### Option A: Quick Build (Recommended for First Time)

```bash
# Build everything with one command
make build
```

This will:
1. ✅ Build the frontend (Trunk)
2. ✅ Optimize WebAssembly
3. ✅ Embed frontend into backend
4. ✅ Build backend binary

**Time**: ~5-10 minutes on first build

### Option B: Manual Build

```bash
# Step 1: Build frontend
cd frontend
trunk build --release
cd ..

# Step 2: Build backend
cd backend
cargo build --release
cd ..
```

### Build Process Visualization

```mermaid
graph TB
    START[make build] --> FE[Build Frontend]
    FE --> TRUNK[trunk build --release]
    TRUNK --> WASM[Compile to WASM]
    WASM --> OPT[Optimize Binary]
    OPT --> DIST[Generate dist/]
    
    DIST --> BE[Build Backend]
    BE --> EMBED[Embed Frontend Assets]
    EMBED --> CARGO[cargo build --release]
    CARGO --> BIN[Final Binary]
    
    BIN --> DONE[✅ Build Complete]
    
    style START fill:#e1f5ff
    style WASM fill:#ffe1e1
    style CARGO fill:#e1ffe1
    style DONE fill:#d4edda
```

## Step 5: Start the Application

You have two options: Development mode or Production mode.

### Option A: Development Mode (Hot Reload)

**Terminal 1 - Frontend:**
```bash
cd frontend
trunk serve
```

Output:
```
📦 Starting build...
✅ Success! Build took 45.2s
📡 Server running at http://127.0.0.1:8080
```

**Terminal 2 - Backend:**
```bash
cd backend
source ../.env  # Load environment variables
cargo run -- -d http://localhost:8080
```

Output:
```
INFO Server running on http://0.0.0.0:3000
```

**Access**: Open browser at `http://localhost:8080`

### Option B: Production Mode

```bash
# Run the compiled binary
./backend/target/release/hookspy \
  --address 0.0.0.0:3000 \
  --domain http://localhost:3000 \
  --database-path hookspy.db
```

**Access**: Open browser at `http://localhost:3000`

### Service Communication

```mermaid
graph TB
    subgraph "Development Mode"
        BROWSER1[Browser :8080] --> TRUNK[Trunk Dev Server]
        TRUNK --> WASM1[WASM App]
        WASM1 -.->|API Calls| BACKEND1[Backend :3000]
    end
    
    subgraph "Production Mode"
        BROWSER2[Browser :3000] --> BINARY[Single Binary]
        BINARY --> STATIC[Embedded Frontend]
        BINARY --> API[REST API]
        BINARY --> WS[WebSocket]
    end
    
    style BROWSER1 fill:#e1f5ff
    style BROWSER2 fill:#e1f5ff
    style BACKEND1 fill:#ffe1e1
    style BINARY fill:#e1ffe1
```

## Step 6: First Login

### Login Flow

```mermaid
sequenceDiagram
    participant B as Browser
    participant H as HookSpy
    participant O as OAuth Provider
    
    B->>H: Visit http://localhost:8080
    H->>B: Show Login Page
    B->>H: Click "Login"
    H->>O: Redirect to OAuth
    O->>B: Show Login Form
    B->>O: Enter Credentials
    O->>H: Redirect with Code
    H->>O: Exchange Code for Token
    O->>H: Return User Info
    H->>B: Set JWT Cookie
    B->>H: Redirect to Dashboard
    H->>B: Show Webhooks Page
```

### Steps:

1. **Open Browser**: Navigate to `http://localhost:8080`
2. **Click Login**: You'll see a login button
3. **OAuth Login**: Authorize with your OAuth provider
4. **Redirect**: You'll be redirected back to HookSpy
5. **Dashboard**: You should now see the webhooks dashboard

### Troubleshooting Login

| Issue | Solution |
|-------|----------|
| Redirect fails | Check `OAUTH_REDIRECT_URL` in `.env` |
| "Invalid credentials" | Verify OAuth Client ID and Secret |
| "JWT error" | Ensure `JWT_SECRET` is set (32+ chars) |
| Page won't load | Check both frontend and backend are running |

## Step 7: Create Your First Webhook

### Via UI

1. **Click "Create Webhook"** button
2. **Enter name**: e.g., "Test Webhook"
3. **Click "Create"**
4. **Copy URL**: e.g., `http://localhost:3000/api/webhooks/550e8400-...`

### Via API

```bash
# Get JWT token from browser (Developer Tools → Application → Cookies)
export JWT_TOKEN="your-jwt-token-here"

# Create webhook
curl -X POST http://localhost:3000/api/webhooks \
  -H "Content-Type: application/json" \
  -H "Cookie: jwt=$JWT_TOKEN" \
  -d '{"name": "My First Webhook"}'
```

Response:
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "My First Webhook",
  "url": "http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2025-01-15T12:00:00.000Z"
}
```

### Webhook Creation Flow

```mermaid
sequenceDiagram
    participant U as User
    participant UI as Frontend
    participant API as Backend API
    participant DB as Database
    participant WS as WebSocket
    
    U->>UI: Click "Create Webhook"
    UI->>API: POST /api/webhooks
    API->>API: Generate UUID
    API->>DB: INSERT webhook
    DB-->>API: Success
    API-->>UI: Return webhook data
    UI->>WS: Connect to webhook/:id/notifications
    WS-->>UI: Connected
    UI-->>U: Show webhook URL
```

## Step 8: Test Your Webhook

### Send Test Request

```bash
# Copy your webhook URL from the UI, then:
curl -X POST http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -H "X-Custom-Header: test-value" \
  -d '{
    "event": "test",
    "timestamp": "2025-01-15T12:00:00Z",
    "data": {
      "message": "Hello from HookSpy!"
    }
  }'
```

### Real-Time Update Flow

```mermaid
sequenceDiagram
    participant Ext as External Service
    participant API as HookSpy API
    participant DB as Database
    participant Notif as Notification Manager
    participant WS as WebSocket
    participant UI as Browser UI
    
    Ext->>API: POST /webhooks/:id
    API->>DB: Save request
    DB-->>API: ✅ Saved
    API->>Notif: Notify subscribers
    Notif->>WS: Send to connected clients
    WS->>UI: WebSocket message
    UI->>UI: Update request list
    UI->>UI: Show notification
    API-->>Ext: 200 OK
    
    Note over UI: Request appears instantly!
```

### What You Should See

**In the UI:**
1. 🔔 Real-time notification appears
2. 📋 Request added to the list
3. 📝 Click to see full details:
   - Headers
   - Body (formatted JSON)
   - Timestamp
   - Request method

**In the Terminal (backend):**
```
INFO Webhook request received: 550e8400-e29b-41d4-a716-446655440000
INFO Notifying 1 subscribers
```

## Step 9: Explore Advanced Features

### View Request Details

Click on any request in the list to see:
- **Headers**: All HTTP headers as JSON
- **Body**: Request body (formatted if JSON)
- **Metadata**: Timestamp, method, ID
- **Copy Button**: Copy webhook URL

### Multiple Webhooks

```bash
# Create multiple webhooks for different services
curl -X POST http://localhost:3000/api/webhooks \
  -H "Content-Type: application/json" \
  -H "Cookie: jwt=$JWT_TOKEN" \
  -d '{"name": "GitHub Webhooks"}'

curl -X POST http://localhost:3000/api/webhooks \
  -H "Content-Type: application/json" \
  -H "Cookie: jwt=$JWT_TOKEN" \
  -d '{"name": "Stripe Webhooks"}'
```

### Integration Examples

#### GitHub Webhook
```bash
# Configure in GitHub repo settings:
# Payload URL: http://your-domain.com/api/webhooks/YOUR_ID
# Content type: application/json
# Events: Choose which events to trigger
```

#### Stripe Webhook
```bash
# Configure in Stripe dashboard:
# Endpoint URL: http://your-domain.com/api/webhooks/YOUR_ID
# Events: Select events to listen for
```

## 🎉 You're All Set!

### What You've Accomplished

✅ Installed and configured HookSpy
✅ Built the application from source
✅ Started the development servers
✅ Logged in via OAuth
✅ Created your first webhook
✅ Tested webhook delivery
✅ Viewed real-time request updates

### Next Steps

1. **Read the Documentation**
   - [Architecture Overview](./ARCHITECTURE.md)
   - [API Documentation](./API.md)
   - [Database Schema](./DATABASE.md)

2. **Deploy to Production**
   - [Deployment Guide](./DEPLOYMENT.md)
   - Set up reverse proxy (Nginx/Caddy)
   - Configure HTTPS with Let's Encrypt

3. **Start Developing**
   - [Contributing Guide](./CONTRIBUTING.md)
   - Explore the codebase
   - Submit your first PR

4. **Integrate with Services**
   - GitHub webhooks
   - Stripe events
   - Twilio callbacks
   - Custom integrations

## 🐛 Troubleshooting

### Common Issues

#### "Cannot connect to backend"
```bash
# Check backend is running
curl http://localhost:3000/api/health

# Should return: OK
```

#### "OAuth error: redirect_uri_mismatch"
```bash
# Fix: Update .env file
OAUTH_REDIRECT_URL=http://localhost:3000/api/auth/callback

# Verify in OAuth provider settings
```

#### "Database locked"
```bash
# Only one instance can access the database
pkill hookspy
rm hookspy.db-shm hookspy.db-wal
```

#### "Frontend not loading"
```bash
# Rebuild frontend
cd frontend
trunk build --release

# Rebuild backend to embed new frontend
cd ../backend
cargo build --release
```

#### "WebSocket connection failed"
```bash
# Check browser console for errors
# Ensure WebSocket URL is correct:
# ws://localhost:3000/ws/webhooks/:id/notifications
```

### Debug Mode

```bash
# Enable detailed logging
export RUST_LOG=debug

# Run with backtrace
RUST_BACKTRACE=1 cargo run
```

### Get Help

- 📖 [Full Documentation](./README.md)
- 🐛 [Report Issues](https://github.com/your-repo/hookspy/issues)
- 💬 [Discussions](https://github.com/your-repo/hookspy/discussions)

## 📚 Additional Resources

### Video Tutorials (Coming Soon)
- Installation walkthrough
- Creating your first webhook
- Integration examples

### Example Projects
- GitHub webhook logger
- Stripe payment notifications
- Multi-service webhook aggregator

### Community
- Join our Discord (coming soon)
- Follow on Twitter
- Subscribe to newsletter

## 🎯 Quick Command Reference

```bash
# Development
make start_frontend       # Start frontend dev server
make start_backend        # Start backend dev server

# Building
make build_frontend       # Build frontend only
make build_backend        # Build backend only
make build               # Build everything

# Testing
cargo test --all         # Run all tests
cargo fmt --all          # Format code
cargo clippy --all       # Lint code

# Production
./backend/target/release/hookspy --help  # See all options
```

## 💡 Pro Tips

1. **Use `.env.local` for local overrides**
   ```bash
   cp .env .env.local
   # Git ignores .env.local
   ```

2. **Create a shell alias**
   ```bash
   alias hookspy='cd ~/projects/hookspy && make start_backend'
   ```

3. **Use `cargo-watch` for auto-reload**
   ```bash
   cargo install cargo-watch
   cargo watch -x run
   ```

4. **Keep browser DevTools open**
   - Network tab shows API calls
   - Console shows WebSocket messages
   - Application tab shows JWT cookie

5. **Test with realistic payloads**
   - Use actual webhook examples from services
   - Test with large payloads
   - Try different content types

---

**Congratulations!** You're now ready to use HookSpy for testing webhooks. Happy coding! 🚀

*Last updated: 2025-01-15*