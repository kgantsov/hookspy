# 🔌 HookSpy API Documentation

This document provides detailed information about the HookSpy REST API and WebSocket endpoints.

## Table of Contents

- [Base URL](#base-url)
- [Authentication](#authentication)
- [Response Format](#response-format)
- [Error Handling](#error-handling)
- [Endpoints](#endpoints)
  - [Authentication](#authentication-endpoints)
  - [Webhooks](#webhook-endpoints)
  - [WebSocket](#websocket-endpoints)
- [Examples](#examples)

## Base URL

```
http://localhost:3000/api
```

For production, replace with your domain:
```
https://your-domain.com/api
```

## Authentication

Most endpoints require JWT authentication. The JWT token is provided as an HTTP-only cookie after successful OAuth login.

### Authentication Header

The JWT is automatically sent via cookies. No manual header configuration is needed for authenticated requests from the browser.

For API clients (e.g., curl, Postman), include the cookie:

```
Cookie: jwt=<your-jwt-token>
```

### JWT Claims

```json
{
  "sub": "user-id",
  "exp": 1234567890
}
```

## Response Format

### Success Response

All successful responses return JSON with appropriate HTTP status codes:

```json
{
  "id": "webhook-123",
  "name": "My Webhook",
  "url": "http://localhost:3000/api/webhooks/webhook-123",
  "created_at": "2025-01-15T10:30:00Z"
}
```

### Error Response

Error responses follow this format:

```json
{
  "error": "Error message description"
}
```

## Error Handling

### HTTP Status Codes

| Status Code | Description |
|------------|-------------|
| `200` | OK - Request successful |
| `201` | Created - Resource created successfully |
| `400` | Bad Request - Invalid request parameters |
| `401` | Unauthorized - Missing or invalid authentication |
| `403` | Forbidden - Insufficient permissions |
| `404` | Not Found - Resource not found |
| `500` | Internal Server Error - Server error |

### Common Errors

```json
// Missing authentication
{
  "error": "Unauthorized"
}

// Resource not found
{
  "error": "webhook not found"
}

// Internal server error
{
  "error": "failed to create webhook"
}
```

## Endpoints

### Authentication Endpoints

#### Login

Initiates the OAuth 2.0 login flow.

```http
GET /api/auth/login
```

**Response**: Redirects to OAuth provider

**Example**:
```bash
curl -L http://localhost:3000/api/auth/login
```

---

#### OAuth Callback

Handles the OAuth callback and sets JWT cookie.

```http
GET /api/auth/callback?code={code}&state={state}
```

**Query Parameters**:
- `code` (string, required) - Authorization code from OAuth provider
- `state` (string, required) - State parameter for CSRF protection

**Response**: Redirects to application with JWT cookie set

**Example**:
```
http://localhost:3000/api/auth/callback?code=abc123&state=xyz789
```

---

### Webhook Endpoints

#### Create Webhook

Creates a new webhook for the authenticated user.

```http
POST /api/webhooks
```

**Authentication**: Required

**Request Body**:
```json
{
  "name": "My Test Webhook"
}
```

**Response**: `200 OK`
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "My Test Webhook",
  "url": "http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2025-01-15T10:30:00.123Z"
}
```

**Example**:
```bash
curl -X POST http://localhost:3000/api/webhooks \
  -H "Content-Type: application/json" \
  -H "Cookie: jwt=YOUR_JWT_TOKEN" \
  -d '{"name": "My Test Webhook"}'
```

---

#### List Webhooks

Retrieves all webhooks for the authenticated user.

```http
GET /api/webhooks
```

**Authentication**: Required

**Response**: `200 OK`
```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "name": "My Test Webhook",
    "url": "http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000",
    "created_at": "2025-01-15T10:30:00.123Z"
  },
  {
    "id": "660e8400-e29b-41d4-a716-446655440001",
    "name": "Another Webhook",
    "url": "http://localhost:3000/api/webhooks/660e8400-e29b-41d4-a716-446655440001",
    "created_at": "2025-01-15T11:45:00.456Z"
  }
]
```

**Example**:
```bash
curl http://localhost:3000/api/webhooks \
  -H "Cookie: jwt=YOUR_JWT_TOKEN"
```

---

#### Get Webhook

Retrieves a specific webhook by ID.

```http
GET /api/webhooks/{webhook_id}
```

**Authentication**: Required

**Path Parameters**:
- `webhook_id` (string, required) - The webhook UUID

**Response**: `200 OK`
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "My Test Webhook",
  "url": "http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2025-01-15T10:30:00.123Z"
}
```

**Errors**:
- `404` - Webhook not found or doesn't belong to user

**Example**:
```bash
curl http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Cookie: jwt=YOUR_JWT_TOKEN"
```

---

#### Update Webhook

Renames a webhook and/or replaces its fault injection settings. Omitted top-level
fields are left untouched.

```http
PATCH /api/webhooks/{webhook_id}
```

**Authentication**: Required

**Path Parameters**:
- `webhook_id` (string, required) - The webhook UUID

**Request Body**:
```json
{
  "name": "My Test Webhook",
  "fault": {
    "enabled": true,
    "probability": 50,
    "delay_ms": 3000,
    "action": "status",
    "status_code": 503
  }
}
```

**Fault fields**:

| Field | Type | Description |
|-------|------|-------------|
| `enabled` | bool | Master switch. When `false` the endpoint always responds `200`. |
| `probability` | int (0-100) | Share of incoming requests the fault is applied to. The rest get a normal `200`, so retry-then-succeed paths can be exercised. |
| `delay_ms` | int (0-600000) | How long the request is held before responding. |
| `action` | `none` \| `status` \| `drop` | `none` responds `200` (delay only), `status` responds with `status_code`, `drop` closes the connection without completing a response. |
| `status_code` | int (100-599) | Status used when `action` is `status`. |

**Response**: `200 OK` — the updated webhook

**Errors**:
- `400` - Fault settings out of range, or empty name
- `404` - Webhook not found or doesn't belong to user

**Example**:
```bash
# Emulate a receiver that times out half the time
curl -X PATCH http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Cookie: jwt=YOUR_JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"fault":{"enabled":true,"probability":50,"delay_ms":30000,"action":"none","status_code":500}}'
```

---

#### Delete Webhook

Deletes a webhook and all its associated requests.

```http
DELETE /api/webhooks/{webhook_id}
```

**Authentication**: Required

**Path Parameters**:
- `webhook_id` (string, required) - The webhook UUID

**Response**: `200 OK` (empty response)

**Errors**:
- `404` - Webhook not found or doesn't belong to user

**Example**:
```bash
curl -X DELETE http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Cookie: jwt=YOUR_JWT_TOKEN"
```

---

#### Receive Webhook

Public endpoint to receive webhook requests. This is the URL you provide to external services.

```http
POST /api/webhooks/{webhook_id}
```

**Authentication**: Not required (public endpoint)

**Path Parameters**:
- `webhook_id` (string, required) - The webhook UUID

**Request**: Any HTTP method, headers, and body

**Fault injection**: if the webhook has fault injection enabled (see
[Update Webhook](#update-webhook)) and the probability roll succeeds, the response
is delayed, replaced by the configured status code, or dropped mid-connection. The
request is recorded either way, with a `fault_applied` label describing what was
done to it. `duration_us` measures server-side processing only and excludes any
injected delay.

**Response**: `200 OK`
```json
{
  "id": "770e8400-e29b-41d4-a716-446655440002",
  "webhook_id": "550e8400-e29b-41d4-a716-446655440000",
  "method": "POST",
  "headers": "{\"content-type\":\"application/json\",\"user-agent\":\"curl/7.68.0\"}",
  "body": "{\"event\":\"user.created\",\"data\":{\"id\":123}}",
  "received_at": "2025-01-15T12:00:00.789Z"
}
```

**Example**:
```bash
# External service sends webhook
curl -X POST http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -H "X-Custom-Header: custom-value" \
  -d '{"event":"user.created","data":{"id":123,"name":"John Doe"}}'
```

---

#### Get Webhook Requests

Retrieves all requests received by a specific webhook.

```http
GET /api/webhooks/{webhook_id}/requests
```

**Authentication**: Required

**Path Parameters**:
- `webhook_id` (string, required) - The webhook UUID

**Response**: `200 OK`
```json
[
  {
    "id": "770e8400-e29b-41d4-a716-446655440002",
    "webhook_id": "550e8400-e29b-41d4-a716-446655440000",
    "method": "POST",
    "headers": "{\"content-type\":\"application/json\",\"user-agent\":\"GitHub-Hookshot/abc123\"}",
    "body": "{\"event\":\"push\",\"ref\":\"refs/heads/main\"}",
    "received_at": "2025-01-15T12:00:00.789Z"
  },
  {
    "id": "880e8400-e29b-41d4-a716-446655440003",
    "webhook_id": "550e8400-e29b-41d4-a716-446655440000",
    "method": "POST",
    "headers": "{\"content-type\":\"application/json\"}",
    "body": "{\"event\":\"pull_request\",\"action\":\"opened\"}",
    "received_at": "2025-01-15T12:05:00.123Z"
  }
]
```

**Errors**:
- `404` - Webhook not found or doesn't belong to user

**Example**:
```bash
curl http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000/requests \
  -H "Cookie: jwt=YOUR_JWT_TOKEN"
```

---

### WebSocket Endpoints

#### Webhook Notifications

Subscribe to real-time notifications for a specific webhook.

```
ws://localhost:3000/ws/webhooks/{webhook_id}/notifications
```

**Authentication**: Not enforced (public WebSocket)

**Path Parameters**:
- `webhook_id` (string, required) - The webhook UUID

**Messages**:

When a webhook request is received, all connected clients receive a JSON message:

```json
{
  "id": "770e8400-e29b-41d4-a716-446655440002",
  "webhook_id": "550e8400-e29b-41d4-a716-446655440000",
  "method": "POST",
  "headers": "{\"content-type\":\"application/json\"}",
  "body": "{\"event\":\"user.created\",\"data\":{\"id\":123}}",
  "received_at": "2025-01-15T12:00:00.789Z"
}
```

**Example (JavaScript)**:
```javascript
const ws = new WebSocket('ws://localhost:3000/ws/webhooks/550e8400-e29b-41d4-a716-446655440000/notifications');

ws.onopen = () => {
  console.log('Connected to webhook notifications');
};

ws.onmessage = (event) => {
  const request = JSON.parse(event.data);
  console.log('New webhook request:', request);
};

ws.onerror = (error) => {
  console.error('WebSocket error:', error);
};

ws.onclose = () => {
  console.log('Disconnected from webhook notifications');
};
```

**Example (curl with websocat)**:
```bash
# Install websocat: cargo install websocat
websocat ws://localhost:3000/ws/webhooks/550e8400-e29b-41d4-a716-446655440000/notifications
```

---

## Examples

### Complete Workflow

#### 1. Login and Get JWT

```bash
# Visit login page in browser
open http://localhost:3000/api/auth/login

# After OAuth flow, JWT cookie is set automatically
```

#### 2. Create a Webhook

```bash
curl -X POST http://localhost:3000/api/webhooks \
  -H "Content-Type: application/json" \
  -H "Cookie: jwt=eyJ0eXAiOiJKV1QiLCJhbGc..." \
  -d '{
    "name": "GitHub Push Events"
  }'

# Response:
# {
#   "id": "550e8400-e29b-41d4-a716-446655440000",
#   "name": "GitHub Push Events",
#   "url": "http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000",
#   "created_at": "2025-01-15T10:30:00.123Z"
# }
```

#### 3. Connect to WebSocket

```javascript
// In your browser console or JavaScript file
const ws = new WebSocket(
  'ws://localhost:3000/ws/webhooks/550e8400-e29b-41d4-a716-446655440000/notifications'
);

ws.onmessage = (event) => {
  console.log('Received:', JSON.parse(event.data));
};
```

#### 4. Send a Test Webhook

```bash
curl -X POST http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -H "X-GitHub-Event: push" \
  -d '{
    "ref": "refs/heads/main",
    "commits": [
      {
        "id": "abc123",
        "message": "Initial commit"
      }
    ]
  }'

# The WebSocket will immediately receive this request
```

#### 5. List All Requests

```bash
curl http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000/requests \
  -H "Cookie: jwt=eyJ0eXAiOiJKV1QiLCJhbGc..."
```

#### 6. Delete the Webhook

```bash
curl -X DELETE http://localhost:3000/api/webhooks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Cookie: jwt=eyJ0eXAiOiJKV1QiLCJhbGc..."
```

---

### Testing with Different Services

#### GitHub Webhook

```bash
# Configure in GitHub: Settings > Webhooks > Add webhook
# Payload URL: http://your-domain.com/api/webhooks/YOUR_WEBHOOK_ID
# Content type: application/json
# Events: Choose events to trigger

# Test payload:
curl -X POST http://localhost:3000/api/webhooks/YOUR_WEBHOOK_ID \
  -H "Content-Type: application/json" \
  -H "X-GitHub-Event: push" \
  -H "X-Hub-Signature-256: sha256=..." \
  -d @github-payload.json
```

#### Stripe Webhook

```bash
# Configure in Stripe: Developers > Webhooks > Add endpoint
# Endpoint URL: http://your-domain.com/api/webhooks/YOUR_WEBHOOK_ID

# Test payload:
curl -X POST http://localhost:3000/api/webhooks/YOUR_WEBHOOK_ID \
  -H "Content-Type: application/json" \
  -H "Stripe-Signature: t=...,v1=..." \
  -d '{
    "type": "payment_intent.succeeded",
    "data": {
      "object": {
        "id": "pi_123",
        "amount": 1000
      }
    }
  }'
```

#### Slack Webhook

```bash
# Test Slack outgoing webhook:
curl -X POST http://localhost:3000/api/webhooks/YOUR_WEBHOOK_ID \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d 'token=abc123&team_id=T123&channel_id=C123&text=hello'
```

---

## Data Models

### Webhook

```typescript
interface Webhook {
  id: string;           // UUID v4
  name: string;         // User-defined name
  url: string;          // Full webhook URL
  created_at: string;   // ISO 8601 timestamp
}
```

### Webhook Request

```typescript
interface WebhookRequest {
  id: string;           // UUID v4
  webhook_id: string;   // Associated webhook ID
  method: string;       // HTTP method (usually "POST")
  headers: string;      // JSON string of headers object
  body: string;         // Raw request body
  received_at: string;  // ISO 8601 timestamp
}
```

### Create Webhook Request

```typescript
interface CreateWebhookRequest {
  name: string;  // Webhook name (required)
}
```

---

## Rate Limits

Currently, there are no enforced rate limits. This may change in future versions.

## Pagination

Currently, all list endpoints return all results without pagination. This may change in future versions for large datasets.

## Versioning

The API is currently unversioned. Breaking changes will be communicated through release notes.

---

## Support

For issues or questions:
- GitHub Issues: [github.com/your-repo/hookspy/issues](https://github.com/your-repo/hookspy/issues)
- Documentation: [Full documentation](../README.md)

---

*Last updated: 2025-01-15*