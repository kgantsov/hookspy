# 🏗️ HookSpy Architecture

This document provides a comprehensive overview of the HookSpy architecture, including system components, data flow, and key design decisions.

## Table of Contents

- [System Overview](#system-overview)
- [High-Level Architecture](#high-level-architecture)
- [Backend Architecture](#backend-architecture)
- [Frontend Architecture](#frontend-architecture)
- [Data Flow](#data-flow)
- [Database Schema](#database-schema)
- [Authentication Flow](#authentication-flow)
- [WebSocket Communication](#websocket-communication)
- [Technology Stack](#technology-stack)

## System Overview

HookSpy is a full-stack Rust application designed for testing and inspecting webhooks in real-time. The system consists of three main components:

1. **Backend Server** - Axum-based REST API with WebSocket support
2. **Frontend SPA** - Yew-based WebAssembly application
3. **Database** - LibSQL embedded database

```mermaid
graph TB
    subgraph "External Services"
        EXT[External Webhook Sender]
    end
    
    subgraph "HookSpy System"
        FE[Frontend<br/>Yew/WASM]
        BE[Backend<br/>Axum]
        DB[(LibSQL<br/>Database)]
        WS[WebSocket<br/>Manager]
        AUTH[OAuth<br/>Provider]
    end
    
    subgraph "User"
        BROWSER[Web Browser]
    end
    
    BROWSER -->|HTTPS| FE
    FE -->|REST API| BE
    FE -.->|WebSocket| WS
    WS -->|Notifications| FE
    BE -->|Read/Write| DB
    BE -->|OAuth Flow| AUTH
    EXT -->|POST Webhook| BE
    BE -->|Notify| WS
    
    style FE fill:#f9f,stroke:#333,stroke-width:2px
    style BE fill:#bbf,stroke:#333,stroke-width:2px
    style DB fill:#bfb,stroke:#333,stroke-width:2px
```

## High-Level Architecture

```mermaid
C4Context
    title System Context Diagram for HookSpy

    Person(user, "Developer", "Uses HookSpy to test webhooks")
    System(hookspy, "HookSpy", "Webhook testing and inspection platform")
    System_Ext(oauth, "OAuth Provider", "Handles authentication")
    System_Ext(external, "External Service", "Sends webhooks to test")

    Rel(user, hookspy, "Creates webhooks, views requests")
    Rel(hookspy, oauth, "Authenticates users")
    Rel(external, hookspy, "Sends webhook requests")
```

### Component Architecture

```mermaid
graph TB
    subgraph "Frontend Layer"
        ROUTER[Yew Router]
        PAGES[Pages/Components]
        WS_CLIENT[WebSocket Client]
        HTTP_CLIENT[HTTP Client]
    end
    
    subgraph "Backend Layer"
        API[REST API Handlers]
        WS_SERVER[WebSocket Handler]
        AUTH_MIDDLEWARE[JWT Middleware]
        OAUTH_HANDLER[OAuth Handler]
    end
    
    subgraph "Business Logic Layer"
        DAO[Data Access Objects]
        MODELS[Domain Models]
        NOTIF[Notification Manager]
    end
    
    subgraph "Data Layer"
        LIBSQL[(LibSQL)]
    end
    
    ROUTER --> PAGES
    PAGES --> HTTP_CLIENT
    PAGES --> WS_CLIENT
    HTTP_CLIENT --> API
    WS_CLIENT -.-> WS_SERVER
    API --> AUTH_MIDDLEWARE
    API --> OAUTH_HANDLER
    API --> DAO
    WS_SERVER --> NOTIF
    DAO --> MODELS
    DAO --> LIBSQL
    NOTIF -.-> WS_SERVER
    
    style ROUTER fill:#ffe6f0
    style API fill:#e6f3ff
    style DAO fill:#e6ffe6
    style LIBSQL fill:#fff9e6
```

## Backend Architecture

### Directory Structure

```
backend/
├── src/
│   ├── auth/              # Authentication & Authorization
│   │   ├── jwt.rs         # JWT token handling
│   │   └── oauth.rs       # OAuth 2.0 client
│   ├── dao/               # Data Access Objects
│   │   ├── user.rs        # User database operations
│   │   └── webhook.rs     # Webhook database operations
│   ├── handlers/          # HTTP Request Handlers
│   │   ├── auth.rs        # Authentication endpoints
│   │   ├── webhook.rs     # Webhook CRUD endpoints
│   │   ├── ws.rs          # WebSocket handler
│   │   └── error.rs       # Error handling
│   ├── model/             # Domain Models
│   │   ├── db.rs          # Database initialization
│   │   ├── user.rs        # User model
│   │   └── webhook.rs     # Webhook models
│   ├── notification/      # Real-time Notifications
│   │   └── notification.rs # Pub/Sub notification manager
│   ├── schema/            # Request/Response Schemas
│   ├── app.rs             # Application state
│   ├── config.rs          # Configuration management
│   ├── lib.rs             # Library exports
│   └── main.rs            # Application entry point
└── Cargo.toml
```

### Request Handling Flow

```mermaid
sequenceDiagram
    participant Client
    participant Router
    participant Middleware
    participant Handler
    participant DAO
    participant DB
    participant Notifier

    Client->>Router: HTTP Request
    Router->>Middleware: Route to handler
    
    alt Protected Endpoint
        Middleware->>Middleware: Verify JWT
        alt Invalid Token
            Middleware-->>Client: 401 Unauthorized
        end
    end
    
    Middleware->>Handler: Authenticated Request
    Handler->>DAO: Business Logic
    DAO->>DB: Query/Insert
    DB-->>DAO: Result
    DAO-->>Handler: Data
    
    alt Webhook Received
        Handler->>Notifier: Notify subscribers
        Notifier-->>Client: WebSocket message
    end
    
    Handler-->>Client: HTTP Response
```

### State Management

```mermaid
graph LR
    subgraph "AppState (Shared)"
        DB_CONN[Database Connection<br/>Arc<Mutex<Connection>>]
        NOTIF[Notification Manager<br/>Arc<Mutex<Notification>>]
        DOMAIN[Domain URL<br/>String]
        CONFIG[OAuth Config<br/>Config]
    end
    
    HANDLER1[Handler 1]
    HANDLER2[Handler 2]
    HANDLER3[Handler N]
    
    HANDLER1 -.->|Clone| DB_CONN
    HANDLER1 -.->|Clone| NOTIF
    HANDLER2 -.->|Clone| DB_CONN
    HANDLER2 -.->|Clone| CONFIG
    HANDLER3 -.->|Clone| NOTIF
    HANDLER3 -.->|Clone| DOMAIN
    
    style DB_CONN fill:#bbf
    style NOTIF fill:#fbf
    style DOMAIN fill:#bfb
    style CONFIG fill:#ffb
```

## Frontend Architecture

### Component Hierarchy

```mermaid
graph TD
    APP[App Component]
    ROUTER[BrowserRouter]
    SWITCH[Route Switch]
    
    LOGIN[LoginPage]
    LAYOUT[WebhooksLayout]
    EMPTY[EmptyState]
    WEBHOOK[WebhookPage]
    
    SIDEBAR[Sidebar Component]
    HEADER[Header Component]
    LIST[WebhookList Component]
    DETAIL[RequestDetail Component]
    
    APP --> ROUTER
    ROUTER --> SWITCH
    SWITCH --> LOGIN
    SWITCH --> LAYOUT
    LAYOUT --> SIDEBAR
    LAYOUT --> HEADER
    LAYOUT --> EMPTY
    LAYOUT --> WEBHOOK
    WEBHOOK --> LIST
    WEBHOOK --> DETAIL
    
    style APP fill:#f96
    style LAYOUT fill:#69f
    style WEBHOOK fill:#6f9
```

### Routing Structure

```mermaid
graph LR
    ROOT["/"]
    LOGIN["/login"]
    WEBHOOKS["/webhooks"]
    WEBHOOK["/webhooks/:id"]
    NOT_FOUND["/404"]
    
    ROOT -->|Redirect| LOGIN
    LOGIN -->|After Auth| WEBHOOKS
    WEBHOOKS -->|Select Webhook| WEBHOOK
    WEBHOOK -->|View Details| WEBHOOK
    
    style ROOT fill:#fcc
    style LOGIN fill:#cfc
    style WEBHOOKS fill:#ccf
    style WEBHOOK fill:#fcf
```

## Data Flow

### Creating a Webhook

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Backend
    participant Database
    participant OAuth

    User->>Frontend: Click "Create Webhook"
    
    alt Not Authenticated
        Frontend->>Backend: GET /api/auth/login
        Backend->>OAuth: Redirect to OAuth
        OAuth->>User: Login page
        User->>OAuth: Enter credentials
        OAuth->>Backend: GET /api/auth/callback?code=xxx
        Backend->>OAuth: Exchange code for token
        OAuth-->>Backend: Access token
        Backend->>Backend: Create JWT
        Backend-->>Frontend: Set JWT cookie
    end
    
    Frontend->>Backend: POST /api/webhooks<br/>{name: "My Webhook"}
    Backend->>Backend: Verify JWT
    Backend->>Database: INSERT webhook
    Database-->>Backend: webhook_id
    Backend-->>Frontend: {id, name, url, created_at}
    Frontend->>Frontend: Update UI
    Frontend-->>User: Display webhook URL
```

### Receiving a Webhook Request

```mermaid
sequenceDiagram
    participant External as External Service
    participant Backend
    participant Database
    participant Notifier
    participant WebSocket
    participant Frontend

    External->>Backend: POST /api/webhooks/:id<br/>Headers + Body
    Backend->>Backend: Extract headers & body
    Backend->>Database: INSERT webhook_request
    Database-->>Backend: request_id
    Backend->>Notifier: Notify(webhook_id, request_data)
    Notifier->>WebSocket: Send to all subscribers
    WebSocket-->>Frontend: WebSocket message
    Frontend->>Frontend: Update request list
    Backend-->>External: 200 OK + request details
```

### Real-time Notification Flow

```mermaid
graph TB
    subgraph "Notification Manager"
        SUBS[Subscribers Map<br/>HashMap<webhook_id, Vec<session>>]
        SESSION[Session: (session_id, mpsc::Sender)]
    end
    
    subgraph "WebSocket Connections"
        WS1[WebSocket 1<br/>Session A]
        WS2[WebSocket 2<br/>Session B]
        WS3[WebSocket 3<br/>Session C]
    end
    
    WEBHOOK[Webhook Received]
    HANDLER[Webhook Handler]
    
    WEBHOOK --> HANDLER
    HANDLER -->|notify| SUBS
    SUBS -->|find subscribers| SESSION
    SESSION -.->|mpsc channel| WS1
    SESSION -.->|mpsc channel| WS2
    SESSION -.->|mpsc channel| WS3
    
    style SUBS fill:#fbb
    style SESSION fill:#bfb
    style WS1 fill:#bbf
    style WS2 fill:#bbf
    style WS3 fill:#bbf
```

## Database Schema

```mermaid
erDiagram
    USERS ||--o{ WEBHOOKS : owns
    WEBHOOKS ||--o{ WEBHOOK_REQUESTS : receives
    
    USERS {
        text id PK
        text first_name
        text last_name
        text email
        text created_at
    }
    
    WEBHOOKS {
        text id PK
        text user_id FK
        text name
        text created_at
    }
    
    WEBHOOK_REQUESTS {
        text id PK
        text webhook_id FK
        text method
        text headers
        text body
        text received_at
    }
```

### Database Operations

```mermaid
graph LR
    subgraph "DAO Layer"
        USER_DAO[UserDao]
        WEBHOOK_DAO[WebhookDao]
    end
    
    subgraph "Database Operations"
        CREATE[Create]
        READ[Read]
        UPDATE[Update]
        DELETE[Delete]
    end
    
    subgraph "LibSQL"
        DB[(hookspy.db)]
    end
    
    USER_DAO --> CREATE
    USER_DAO --> READ
    WEBHOOK_DAO --> CREATE
    WEBHOOK_DAO --> READ
    WEBHOOK_DAO --> DELETE
    
    CREATE --> DB
    READ --> DB
    UPDATE --> DB
    DELETE --> DB
    
    style USER_DAO fill:#f9f
    style WEBHOOK_DAO fill:#9ff
    style DB fill:#9f9
```

## Authentication Flow

### OAuth 2.0 Flow

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Backend
    participant OAuth Provider
    participant Database

    User->>Frontend: Click "Login"
    Frontend->>Backend: GET /api/auth/login
    Backend->>Backend: Generate state & PKCE
    Backend-->>Frontend: Redirect URL
    Frontend->>OAuth Provider: Redirect to authorization
    OAuth Provider-->>User: Login form
    User->>OAuth Provider: Submit credentials
    OAuth Provider->>Frontend: Redirect to callback<br/>?code=xxx&state=yyy
    Frontend->>Backend: GET /api/auth/callback?code=xxx
    Backend->>OAuth Provider: POST /token<br/>(exchange code)
    OAuth Provider-->>Backend: Access token
    Backend->>OAuth Provider: GET /userinfo
    OAuth Provider-->>Backend: User profile
    Backend->>Database: Upsert user
    Backend->>Backend: Generate JWT
    Backend-->>Frontend: Set-Cookie: jwt=xxx
    Frontend-->>User: Redirect to dashboard
```

### JWT Middleware

```mermaid
graph TB
    REQUEST[Incoming Request]
    EXTRACT[Extract JWT from Cookie]
    VALIDATE[Validate JWT Signature]
    DECODE[Decode Claims]
    CHECK[Check Expiration]
    INJECT[Inject AuthUser]
    HANDLER[Route Handler]
    ERROR[401 Unauthorized]
    
    REQUEST --> EXTRACT
    EXTRACT -->|Missing| ERROR
    EXTRACT -->|Present| VALIDATE
    VALIDATE -->|Invalid| ERROR
    VALIDATE -->|Valid| DECODE
    DECODE --> CHECK
    CHECK -->|Expired| ERROR
    CHECK -->|Valid| INJECT
    INJECT --> HANDLER
    
    style REQUEST fill:#e6f3ff
    style HANDLER fill:#e6ffe6
    style ERROR fill:#ffe6e6
```

## WebSocket Communication

### Connection Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Connecting: Client connects
    Connecting --> Connected: Upgrade successful
    Connected --> Subscribed: Register session
    Subscribed --> Active: Ready for notifications
    Active --> Active: Receive messages
    Active --> Disconnecting: Client closes/Error
    Disconnecting --> Cleanup: Unsubscribe session
    Cleanup --> [*]: Connection closed
    
    Active --> Sending: Webhook received
    Sending --> Active: Message sent
```

### WebSocket Message Flow

```mermaid
sequenceDiagram
    participant Client
    participant WS Handler
    participant Notifier
    participant Channel
    participant Send Task

    Client->>WS Handler: Connect WS
    WS Handler->>WS Handler: Generate session_id
    WS Handler->>Channel: Create mpsc channel
    WS Handler->>Notifier: Subscribe(webhook_id, session_id, tx)
    WS Handler->>Send Task: Spawn send task
    
    loop Active Connection
        Note over Client,WS Handler: Client can send messages
        Client->>WS Handler: Text message
        WS Handler->>WS Handler: Log message
        
        Note over Notifier,Channel: Webhook received
        Notifier->>Channel: Send notification
        Channel->>Send Task: Receive from channel
        Send Task->>Client: Forward to WebSocket
    end
    
    Client->>WS Handler: Close
    WS Handler->>Notifier: Unsubscribe(session_id)
    WS Handler->>Send Task: Abort task
    WS Handler->>Client: Connection closed
```

## Technology Stack

### Backend Technologies

```mermaid
graph TB
    subgraph "Web Framework"
        AXUM[Axum 0.7<br/>Web Framework]
        TOKIO[Tokio<br/>Async Runtime]
    end
    
    subgraph "Database"
        LIBSQL[LibSQL 0.6<br/>Embedded DB]
    end
    
    subgraph "Authentication"
        OAUTH2[oauth2 5.0<br/>OAuth Client]
        JWT_LIB[jwt 0.16<br/>JWT Handling]
        HMAC[hmac/sha2<br/>Cryptography]
    end
    
    subgraph "Serialization"
        SERDE[Serde<br/>Serialization]
        JSON[serde_json<br/>JSON Support]
    end
    
    subgraph "Utilities"
        UUID[uuid<br/>ID Generation]
        CHRONO[chrono<br/>Date/Time]
        CLAP[clap<br/>CLI Parsing]
    end
    
    AXUM --> TOKIO
    AXUM --> SERDE
    OAUTH2 --> JWT_LIB
    JWT_LIB --> HMAC
    
    style AXUM fill:#4a90e2
    style LIBSQL fill:#7ed321
    style OAUTH2 fill:#f5a623
    style SERDE fill:#bd10e0
```

### Frontend Technologies

```mermaid
graph TB
    subgraph "Framework"
        YEW[Yew 0.22<br/>Rust WASM Framework]
        ROUTER[Yew Router<br/>Client Routing]
    end
    
    subgraph "WebAssembly"
        WASM[wasm-bindgen<br/>JS Interop]
        WEB_SYS[web-sys<br/>Web APIs]
    end
    
    subgraph "Networking"
        GLOO[gloo-net<br/>HTTP Client]
        FUTURES[futures-util<br/>WebSocket]
    end
    
    subgraph "Data"
        SERDE_FE[Serde<br/>Serialization]
        CHRONO_FE[chrono<br/>Date/Time]
    end
    
    YEW --> ROUTER
    YEW --> WASM
    WASM --> WEB_SYS
    YEW --> GLOO
    YEW --> FUTURES
    YEW --> SERDE_FE
    
    style YEW fill:#e91e63
    style WASM fill:#9c27b0
    style GLOO fill:#00bcd4
```

## Deployment Architecture

```mermaid
graph TB
    subgraph "Single Binary Deployment"
        BINARY[hookspy binary]
        EMBEDDED[Embedded Frontend<br/>rust-embed]
        STATIC[Static Assets<br/>HTML/CSS/JS/WASM]
    end
    
    subgraph "Runtime"
        PROCESS[Process]
        DB_FILE[(hookspy.db)]
        ENV[Environment Variables]
    end
    
    CLIENT[Web Browser]
    
    BINARY --> EMBEDDED
    EMBEDDED --> STATIC
    BINARY --> PROCESS
    PROCESS --> DB_FILE
    PROCESS --> ENV
    CLIENT -->|HTTP/WS| PROCESS
    
    style BINARY fill:#4CAF50
    style PROCESS fill:#2196F3
    style CLIENT fill:#FF9800
```

### Build Process

```mermaid
graph LR
    SRC_FE[Frontend Source]
    SRC_BE[Backend Source]
    
    TRUNK[Trunk Build]
    DIST[dist/ folder]
    EMBED[rust-embed]
    CARGO[Cargo Build]
    
    RELEASE[Release Binary]
    
    SRC_FE --> TRUNK
    TRUNK --> DIST
    DIST --> EMBED
    SRC_BE --> EMBED
    EMBED --> CARGO
    CARGO --> RELEASE
    
    style TRUNK fill:#ff6b6b
    style CARGO fill:#4ecdc4
    style RELEASE fill:#45b7d1
```

## Key Design Decisions

### 1. **Embedded Frontend**
- **Why**: Simplifies deployment to a single binary
- **How**: Using `rust-embed` to bundle frontend assets at compile time
- **Trade-off**: Requires full rebuild for frontend changes in production

### 2. **LibSQL Database**
- **Why**: Lightweight, embeddable, SQLite-compatible
- **How**: Async operations with connection pooling via Arc<Mutex>
- **Trade-off**: Single-file database, not suitable for high-scale distributed deployments

### 3. **WebSocket for Real-time Updates**
- **Why**: Instant notification of webhook requests
- **How**: In-memory pub/sub with session management
- **Trade-off**: Notifications are not persisted; lost if server restarts

### 4. **JWT Authentication**
- **Why**: Stateless authentication, scales horizontally
- **How**: JWT signed with HMAC-SHA256
- **Trade-off**: Cannot invalidate tokens before expiration

### 5. **Full Rust Stack**
- **Why**: Type safety, performance, memory safety
- **How**: Yew for frontend, Axum for backend
- **Trade-off**: Smaller ecosystem compared to JavaScript

## Performance Considerations

- **Async I/O**: All I/O operations use Tokio async runtime
- **Connection Pooling**: Database connections wrapped in Arc<Mutex>
- **WebSocket Efficiency**: Direct mpsc channels for notification delivery
- **WASM Optimization**: Release builds use aggressive optimization (`opt-level = 'z'`, LTO)
- **Static Asset Serving**: Compiled into binary with proper MIME types

## Security Considerations

- **OAuth 2.0**: Delegated authentication to trusted providers
- **JWT Secret**: Configurable secret for token signing (minimum 32 characters)
- **HTTPS**: Recommended for production deployments
- **CORS**: Configured appropriately for cross-origin requests
- **SQL Injection**: Protected via parameterized queries
- **User Isolation**: Webhooks are user-scoped; users can only access their own data

---

*This architecture document is maintained alongside the codebase. For implementation details, refer to the inline code documentation.*