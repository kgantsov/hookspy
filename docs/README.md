# 📚 HookSpy Documentation

Welcome to the HookSpy documentation! This directory contains comprehensive guides and references for understanding, deploying, and contributing to HookSpy.

## 📖 Documentation Overview

```mermaid
graph TB
    START[New to HookSpy?] --> README[📘 Main README]
    README --> ARCH[🏗️ Architecture]
    README --> API[🔌 API Docs]
    
    ARCH --> DB[🗄️ Database]
    ARCH --> DEPLOY[🚀 Deployment]
    
    DEPLOY --> CONTRIB[🤝 Contributing]
    
    API --> CONTRIB
    DB --> CONTRIB
    
    style START fill:#e1f5ff
    style README fill:#ffe1e1
    style ARCH fill:#e1ffe1
    style DEPLOY fill:#fff4e1
```

## 📑 Table of Contents

### Getting Started

1. **[Main README](../README.md)** - Start here!
   - Project overview
   - Quick start guide
   - Features and benefits
   - Installation instructions
   - Usage examples

### Core Documentation

2. **[Architecture Overview](./ARCHITECTURE.md)**
   - System design and components
   - Data flow diagrams
   - Technology stack
   - WebSocket communication
   - Authentication flow
   - Design decisions

3. **[API Documentation](./API.md)**
   - REST API endpoints
   - WebSocket API
   - Authentication
   - Request/response formats
   - Code examples
   - Error handling

4. **[Database Schema](./DATABASE.md)**
   - Table structures
   - Relationships
   - Data management
   - Backup and restore
   - Query examples
   - Performance optimization

### Deployment & Operations

5. **[Deployment Guide](./DEPLOYMENT.md)**
   - Development setup
   - Build process
   - Production deployment
   - Docker deployment
   - Monitoring and logging
   - Security best practices

### Contributing

6. **[Contributing Guide](./CONTRIBUTING.md)**
   - Development workflow
   - Coding standards
   - Testing guidelines
   - Commit conventions
   - Pull request process
   - Community guidelines

## 🚀 Quick Start

### For Users

```bash
# 1. Clone the repository
git clone https://github.com/your-repo/hookspy.git
cd hookspy

# 2. Set up environment
cp .env.example .env
# Edit .env with your OAuth credentials

# 3. Build and run
make build
./backend/target/release/hookspy --domain https://your-domain.com
```

**Next:** Read the [Main README](../README.md) for detailed usage instructions.

### For Developers

```bash
# 1. Install prerequisites
cargo install trunk
rustup target add wasm32-unknown-unknown

# 2. Start development servers
make start_frontend  # Terminal 1
make start_backend   # Terminal 2

# 3. Open browser
open http://localhost:8080
```

**Next:** Read the [Contributing Guide](./CONTRIBUTING.md) to start developing.

### For DevOps

```bash
# 1. Build Docker image
docker build -t hookspy:latest .

# 2. Run with Docker Compose
docker-compose up -d

# 3. Configure reverse proxy
# See DEPLOYMENT.md for Nginx/Caddy configuration
```

**Next:** Read the [Deployment Guide](./DEPLOYMENT.md) for production setup.

## 🗺️ Documentation Map

### By Role

#### **👨‍💻 Developer**
1. [Architecture](./ARCHITECTURE.md) - Understand the system
2. [Contributing](./CONTRIBUTING.md) - Development workflow
3. [API](./API.md) - Endpoint reference
4. [Database](./DATABASE.md) - Schema details

#### **🚀 DevOps Engineer**
1. [Deployment](./DEPLOYMENT.md) - Production setup
2. [Architecture](./ARCHITECTURE.md) - System overview
3. [Database](./DATABASE.md) - Backup and monitoring

#### **📱 API Consumer**
1. [API](./API.md) - Complete API reference
2. [Main README](../README.md) - Quick examples

#### **🔧 System Administrator**
1. [Deployment](./DEPLOYMENT.md) - Installation and maintenance
2. [Database](./DATABASE.md) - Database management
3. [Architecture](./ARCHITECTURE.md) - System components

### By Topic

#### **Architecture & Design**
- [Architecture Overview](./ARCHITECTURE.md)
  - Component diagrams
  - Data flow
  - WebSocket architecture
  - State management

#### **Development**
- [Contributing Guide](./CONTRIBUTING.md)
  - Setup instructions
  - Coding standards
  - Testing guidelines
  - PR process

#### **API Integration**
- [API Documentation](./API.md)
  - Endpoint specifications
  - Authentication
  - WebSocket protocol
  - Usage examples

#### **Data Management**
- [Database Schema](./DATABASE.md)
  - Table definitions
  - Relationships
  - Queries and optimization
  - Backup strategies

#### **Operations**
- [Deployment Guide](./DEPLOYMENT.md)
  - Build process
  - Deployment options
  - Security configuration
  - Monitoring setup

## 🔍 Quick Reference

### Key Concepts

| Concept | Description | Documentation |
|---------|-------------|---------------|
| **Webhook** | Unique endpoint that receives HTTP requests | [API](./API.md#webhook-endpoints) |
| **WebSocket** | Real-time notification channel | [Architecture](./ARCHITECTURE.md#websocket-communication) |
| **OAuth** | Authentication mechanism | [Architecture](./ARCHITECTURE.md#authentication-flow) |
| **LibSQL** | Embedded database | [Database](./DATABASE.md) |
| **Yew** | Frontend framework (Rust/WASM) | [Architecture](./ARCHITECTURE.md#frontend-architecture) |
| **Axum** | Backend web framework | [Architecture](./ARCHITECTURE.md#backend-architecture) |

### Common Tasks

| Task | Quick Link |
|------|-----------|
| Create a webhook | [API - Create Webhook](./API.md#create-webhook) |
| Receive webhook requests | [API - Receive Webhook](./API.md#receive-webhook) |
| Subscribe to notifications | [API - WebSocket](./API.md#webhook-notifications) |
| Deploy to production | [Deployment](./DEPLOYMENT.md#production-deployment) |
| Set up development | [Contributing](./CONTRIBUTING.md#getting-started) |
| Backup database | [Database](./DATABASE.md#backup-and-restore) |

### Architecture Diagrams

| Diagram | Location |
|---------|----------|
| System Overview | [Architecture - System Overview](./ARCHITECTURE.md#system-overview) |
| Component Architecture | [Architecture - Component Architecture](./ARCHITECTURE.md#component-architecture) |
| Database Schema | [Database - Schema Overview](./DATABASE.md#schema-overview) |
| Authentication Flow | [Architecture - Authentication Flow](./ARCHITECTURE.md#authentication-flow) |
| WebSocket Lifecycle | [Architecture - WebSocket Communication](./ARCHITECTURE.md#websocket-communication) |
| Build Process | [Deployment - Build Process](./DEPLOYMENT.md#build-process) |

## 🎯 Learning Paths

### Path 1: Complete Beginner
1. Read [Main README](../README.md) - Understand what HookSpy does
2. Follow Quick Start guide - Get it running locally
3. Read [API Documentation](./API.md) - Learn the endpoints
4. Try creating webhooks and testing them

### Path 2: Frontend Developer
1. Read [Architecture - Frontend](./ARCHITECTURE.md#frontend-architecture)
2. Read [Contributing Guide](./CONTRIBUTING.md) - Setup development
3. Explore `frontend/src/` directory
4. Study component hierarchy and routing

### Path 3: Backend Developer
1. Read [Architecture - Backend](./ARCHITECTURE.md#backend-architecture)
2. Read [Database Schema](./DATABASE.md)
3. Read [API Documentation](./API.md)
4. Explore `backend/src/` directory
5. Understand DAO pattern and handlers

### Path 4: DevOps Engineer
1. Read [Deployment Guide](./DEPLOYMENT.md)
2. Understand build process
3. Review security best practices
4. Set up monitoring and logging
5. Configure reverse proxy

## 🛠️ Tools & Resources

### Development Tools
- **Rust**: https://www.rust-lang.org/
- **Trunk**: https://trunkrs.dev/
- **Yew**: https://yew.rs/
- **Axum**: https://github.com/tokio-rs/axum

### External Documentation
- **LibSQL**: https://github.com/tursodatabase/libsql
- **WebAssembly**: https://webassembly.org/
- **OAuth 2.0**: https://oauth.net/2/

## 📝 Document Maintenance

### Last Updated
- README.md: 2025-01-15
- ARCHITECTURE.md: 2025-01-15
- API.md: 2025-01-15
- DATABASE.md: 2025-01-15
- DEPLOYMENT.md: 2025-01-15
- CONTRIBUTING.md: 2025-01-15

### Contributing to Docs

Found an error or want to improve the documentation?

1. All documentation uses Markdown
2. Diagrams use Mermaid syntax
3. Follow the [Contributing Guide](./CONTRIBUTING.md)
4. Submit PRs with `docs:` prefix in commit message

## 💡 Getting Help

- **Issues**: Found a bug? [Open an issue](https://github.com/your-repo/hookspy/issues)
- **Questions**: Need help? [Start a discussion](https://github.com/your-repo/hookspy/discussions)
- **Security**: Found a vulnerability? Email security@your-domain.com

## 📄 License

This documentation is part of the HookSpy project and is licensed under the MIT License. See [LICENSE](../LICENSE) for details.

---

**Ready to dive in?** Start with the [Main README](../README.md) or jump directly to a specific guide above!