# 🤝 Contributing to HookSpy

Thank you for your interest in contributing to HookSpy! This document provides guidelines and instructions for contributing to the project.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Project Structure](#project-structure)
- [Coding Standards](#coding-standards)
- [Testing Guidelines](#testing-guidelines)
- [Commit Guidelines](#commit-guidelines)
- [Pull Request Process](#pull-request-process)
- [Documentation](#documentation)
- [Community](#community)

## Code of Conduct

### Our Pledge

We are committed to providing a welcoming and inspiring community for all. Please be respectful and constructive in all interactions.

### Expected Behavior

- Be respectful and inclusive
- Welcome newcomers and help them get started
- Focus on what is best for the community
- Show empathy towards other community members

### Unacceptable Behavior

- Harassment, trolling, or discriminatory comments
- Personal or political attacks
- Public or private harassment
- Publishing others' private information

## Getting Started

### Prerequisites

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Trunk for frontend development
cargo install trunk

# Install WebAssembly target
rustup target add wasm32-unknown-unknown

# Install useful development tools
cargo install cargo-watch  # Auto-rebuild on changes
cargo install cargo-expand # Macro expansion
```

### Fork and Clone

```bash
# Fork the repository on GitHub
# Then clone your fork
git clone https://github.com/YOUR_USERNAME/hookspy.git
cd hookspy

# Add upstream remote
git remote add upstream https://github.com/ORIGINAL_OWNER/hookspy.git
```

### Development Setup

```bash
# Create environment file
cp .env.example .env
# Edit .env with your OAuth credentials

# Start frontend dev server (Terminal 1)
cd frontend
trunk serve

# Start backend dev server (Terminal 2)
cd backend
source ../.env
cargo run -- -d http://localhost:8080
```

## Development Workflow

```mermaid
graph TB
    START[Start] --> FORK[Fork Repository]
    FORK --> CLONE[Clone Fork]
    CLONE --> BRANCH[Create Feature Branch]
    BRANCH --> CODE[Write Code]
    CODE --> TEST[Run Tests]
    TEST --> COMMIT[Commit Changes]
    COMMIT --> PUSH[Push to Fork]
    PUSH --> PR[Create Pull Request]
    
    PR --> REVIEW{Code Review}
    REVIEW -->|Changes Requested| CODE
    REVIEW -->|Approved| MERGE[Merge to Main]
    
    style START fill:#e1f5ff
    style CODE fill:#ffe1e1
    style TEST fill:#e1ffe1
    style MERGE fill:#fff4e1
```

### Branch Naming Convention

Use descriptive branch names with prefixes:

- `feature/` - New features
- `fix/` - Bug fixes
- `docs/` - Documentation updates
- `refactor/` - Code refactoring
- `test/` - Test additions or modifications
- `chore/` - Maintenance tasks

Examples:
```bash
git checkout -b feature/webhook-filters
git checkout -b fix/websocket-reconnection
git checkout -b docs/api-examples
```

## Project Structure

### Backend Structure

```
backend/
├── src/
│   ├── auth/           # Authentication & authorization
│   │   ├── jwt.rs      # JWT token handling
│   │   └── oauth.rs    # OAuth 2.0 implementation
│   ├── dao/            # Data Access Objects
│   │   ├── user.rs     # User database operations
│   │   └── webhook.rs  # Webhook database operations
│   ├── handlers/       # HTTP request handlers
│   │   ├── auth.rs     # Auth endpoints
│   │   ├── webhook.rs  # Webhook CRUD endpoints
│   │   ├── ws.rs       # WebSocket handler
│   │   └── error.rs    # Error handling
│   ├── model/          # Domain models
│   │   ├── db.rs       # Database initialization
│   │   ├── user.rs     # User model
│   │   └── webhook.rs  # Webhook models
│   ├── notification/   # Real-time notifications
│   │   └── notification.rs
│   ├── schema/         # Request/response schemas
│   ├── app.rs          # Application state
│   ├── config.rs       # Configuration
│   ├── lib.rs          # Library exports
│   └── main.rs         # Entry point
└── Cargo.toml
```

### Frontend Structure

```
frontend/
├── src/
│   ├── components/     # Reusable UI components
│   ├── pages/          # Page components
│   │   ├── login_page.rs
│   │   ├── webhook_page.rs
│   │   └── webhooks_layout.rs
│   ├── lib.rs
│   ├── main.rs         # Entry point
│   ├── routes.rs       # Routing configuration
│   └── style.css       # Global styles
└── Cargo.toml
```

## Coding Standards

### Rust Code Style

Follow the official Rust style guide:

```bash
# Format code before committing
cargo fmt --all

# Check for common mistakes
cargo clippy --all-targets --all-features -- -D warnings
```

### Code Organization

#### Backend

```rust
// Use explicit imports
use axum::extract::State;
use serde::{Deserialize, Serialize};

// Group imports: std, external crates, internal modules
use std::sync::Arc;

use axum::Router;
use tokio::sync::Mutex;

use crate::model::webhook::Webhook;

// Document public APIs
/// Creates a new webhook for the authenticated user.
///
/// # Arguments
/// * `state` - Application state
/// * `user` - Authenticated user from JWT
/// * `payload` - Webhook creation request
///
/// # Returns
/// Created webhook with generated URL
pub async fn create_webhook(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreateWebhookRequest>,
) -> Result<Json<Webhook>, ApiError> {
    // Implementation
}
```

#### Frontend

```rust
use yew::prelude::*;

/// WebhookList component displays all webhooks for a user
#[function_component(WebhookList)]
pub fn webhook_list() -> Html {
    let webhooks = use_state(Vec::new);
    
    html! {
        <div class="webhook-list">
            // Component JSX
        </div>
    }
}
```

### Error Handling

Always use proper error handling:

```rust
// ✅ Good
let webhook = webhook_dao
    .get_webhook(db, user_id, webhook_id)
    .await
    .map_err(|err| {
        error!("Failed to query webhook: {}", err);
        ApiError::InternalServerError("failed to get webhook".to_string())
    })?;

// ❌ Bad
let webhook = webhook_dao
    .get_webhook(db, user_id, webhook_id)
    .await
    .unwrap(); // Never use unwrap in production code
```

### Logging

Use structured logging with tracing:

```rust
use tracing::{info, error, debug};

info!(webhook_id = %webhook_id, "Creating webhook");
error!("Failed to connect to database: {}", err);
debug!(user_id = %user_id, "User authenticated");
```

## Testing Guidelines

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webhook_url_generation() {
        let domain = "http://example.com".to_string();
        let webhook_id = "test-123";
        let expected = "http://example.com/api/webhooks/test-123";
        
        assert_eq!(generate_webhook_url(&domain, webhook_id), expected);
    }
}
```

### Integration Tests

```rust
// backend/tests/integration_test.rs
#[tokio::test]
async fn test_create_webhook() {
    let app = create_test_app().await;
    
    let response = app
        .request(
            Request::builder()
                .method("POST")
                .uri("/api/webhooks")
                .header("content-type", "application/json")
                .body(r#"{"name":"Test Webhook"}"#)
                .unwrap()
        )
        .await;
    
    assert_eq!(response.status(), StatusCode::OK);
}
```

### Running Tests

```bash
# Run all tests
cargo test --all

# Run specific test
cargo test test_webhook_url_generation

# Run with output
cargo test -- --nocapture

# Run backend tests only
cd backend && cargo test

# Run frontend tests only
cd frontend && cargo test
```

## Commit Guidelines

### Commit Message Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

#### Types

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or modifying tests
- `chore`: Maintenance tasks

#### Examples

```bash
feat(webhook): add webhook filtering by date range

Add ability to filter webhook requests by date range.
Users can now specify start and end dates to narrow
down the request history.

Closes #123

---

fix(websocket): reconnect on connection loss

WebSocket connections now automatically reconnect
when the connection is lost, improving reliability
for real-time updates.

---

docs(api): add examples for webhook endpoints

Added curl examples for all webhook-related API
endpoints to improve developer experience.
```

### Commit Best Practices

- Write clear, concise commit messages
- One logical change per commit
- Reference issue numbers when applicable
- Keep commits focused and atomic
- Don't commit commented-out code
- Don't commit debug statements

## Pull Request Process

### Before Creating a PR

```bash
# 1. Update your fork
git fetch upstream
git checkout main
git merge upstream/main

# 2. Rebase your feature branch
git checkout feature/your-feature
git rebase main

# 3. Run tests
cargo test --all

# 4. Format code
cargo fmt --all

# 5. Run clippy
cargo clippy --all-targets --all-features
```

### PR Checklist

- [ ] Code follows the project's style guidelines
- [ ] Self-review of code completed
- [ ] Comments added for complex logic
- [ ] Documentation updated (if applicable)
- [ ] Tests added/updated
- [ ] All tests pass
- [ ] No new warnings
- [ ] Commit messages follow guidelines

### PR Template

```markdown
## Description
Brief description of the changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## How Has This Been Tested?
Describe the tests you ran

## Screenshots (if applicable)
Add screenshots here

## Checklist
- [ ] My code follows the style guidelines
- [ ] I have performed a self-review
- [ ] I have commented my code
- [ ] I have updated the documentation
- [ ] My changes generate no new warnings
- [ ] I have added tests
- [ ] All tests pass
```

### Review Process

```mermaid
sequenceDiagram
    participant C as Contributor
    participant R as Reviewer
    participant M as Maintainer
    
    C->>R: Submit PR
    R->>R: Review Code
    
    alt Changes Needed
        R->>C: Request Changes
        C->>C: Make Changes
        C->>R: Update PR
        R->>R: Re-review
    end
    
    R->>M: Approve PR
    M->>M: Final Check
    M->>C: Merge to Main
```

## Documentation

### When to Update Docs

- Adding new features
- Changing API behavior
- Adding new configuration options
- Changing deployment process
- Adding new dependencies

### Documentation Files

- `README.md` - Project overview and quick start
- `docs/ARCHITECTURE.md` - System architecture
- `docs/API.md` - API documentation
- `docs/DATABASE.md` - Database schema
- `docs/DEPLOYMENT.md` - Deployment guide
- `docs/CONTRIBUTING.md` - This file

### Code Documentation

```rust
/// Creates a new webhook for the authenticated user.
///
/// This endpoint generates a unique webhook URL that can be used
/// to receive HTTP requests from external services.
///
/// # Arguments
///
/// * `state` - Application state containing database connection
/// * `user` - Authenticated user extracted from JWT token
/// * `payload` - Request payload containing webhook name
///
/// # Returns
///
/// * `Ok(Json<Webhook>)` - Successfully created webhook
/// * `Err(ApiError)` - Database error or authentication failure
///
/// # Examples
///
/// ```
/// POST /api/webhooks
/// {
///   "name": "My Webhook"
/// }
/// ```
pub async fn create_webhook(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreateWebhookRequest>,
) -> Result<Json<Webhook>, ApiError> {
    // Implementation
}
```

## Community

### Getting Help

- **GitHub Issues**: Report bugs or request features
- **Discussions**: Ask questions and share ideas
- **Pull Requests**: Contribute code improvements

### Communication Guidelines

- Be respectful and constructive
- Provide context and examples
- Search existing issues before creating new ones
- Use clear, descriptive titles
- Follow up on your issues and PRs

### Recognition

Contributors will be recognized in:
- Release notes
- Contributors list
- Project README

## Development Tips

### Auto-reload During Development

```bash
# Backend auto-reload
cargo install cargo-watch
cd backend
cargo watch -x run

# Frontend already has hot-reload via trunk serve
```

### Debugging

```bash
# Enable debug logging
RUST_LOG=debug cargo run

# Specific module logging
RUST_LOG=hookspy::handlers=debug cargo run

# Backtrace on panic
RUST_BACKTRACE=1 cargo run
```

### Performance Profiling

```bash
# Build with optimizations
cargo build --release

# Profile with perf (Linux)
perf record --call-graph dwarf ./target/release/hookspy
perf report
```

## License

By contributing to HookSpy, you agree that your contributions will be licensed under the MIT License.

---

Thank you for contributing to HookSpy! 🎉

*Last updated: 2025-01-15*