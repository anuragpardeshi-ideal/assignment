# Taskflow

A small task manager built with React, TypeScript, Rust (Axum), SQLx, and SQLite. Admin creates and assigns tasks; staff sees only assigned tasks. Login requires a one-time email code before a JWT is issued.

## Start in Docker

Install Docker Desktop or Docker Engine with Compose, then run:

```sh
git clone https://github.com/anuragpardeshi-ideal/assignment.git
cd assignment
make dev-up
```

The first build downloads dependencies and compiles Rust, so it may take several minutes. Open [the app](http://localhost:5173) or [the HTML API guide](http://localhost:5173/docs/). The API runs at `http://localhost:8080`. Run `make dev-logs` if startup is slow.

Click **Create demo users**. The local accounts are:

| User | Email | Password |
| --- | --- | --- |
| Admin | `admin@example.com` | `AdminDemo!2026` |
| James Bond | `jamesbond@example.com` | `BondDemo!2026` |

Sign in as Admin. After submitting the password, click **View development email** to get the 2FA code, then verify. If you cannot use the sample email, click **Skip verification for now** instead. This button works only in local development after a successful password login; it consumes the challenge once and is unavailable in production. Create five tasks and assign three to James Bond. Sign out and sign in as James. His screen shows three tasks from the API. **Test create permission** produces a 403 message. **Refresh tasks** changes `cache.hit` from `false` to `true`.

These passwords and the email viewer work only in development. `make setup` creates an ignored `.env` containing random signing secrets. Do not publish `.env`.

## Useful commands

```sh
make dev-up        # Build and start API + UI with hot reload
make dev-down      # Stop; preserve database
make dev-logs      # Follow logs
make migrate       # Apply SQLx migrations explicitly
./mage migrate     # Equivalent Mage command if Go is installed
make acceptance    # Run the 11-step API flow on a fresh temporary database
make check         # Rust/React lint, tests, and build in Docker
make check-local   # Same checks with Rust and Node installed locally
make e2e          # Browser flow (requires npm ci and Playwright Chromium)
```

For host development, run `make install-rust`, install Node 24, run `npm --prefix frontend ci`, then start `make dev-api` and `make dev-web` in separate terminals. For browser tests run `cd frontend && npx playwright install chromium` once, followed by `make e2e`. The `mage` wrapper can install Mage into `.tools/bin`; then `PATH="$PWD/.tools/bin:$PATH" mage migrate` also works.

## API workflow

Routes are documented in [HTML](docs/index.html) and [OpenAPI JSON](docs/openapi.json). The main calls are `POST /seed/users`, `POST /auth/login`, `GET /dev/email-logs/latest?login_challenge_id=...`, `POST /auth/verify-2fa`, `POST /dev/auth/skip-2fa` (development only), `POST /tasks`, `POST /tasks/assign`, and `GET /tasks/view-my-tasks`. Send `Authorization: Bearer TOKEN` to protected routes. A fresh run of `make acceptance` exercises the full 2FA flow and confirms five total tasks, three James assignments, 403 for staff creation, and cache miss then hit.

### Final James Bond response

This is a sample from the automated fresh-database validation. UUIDs and timestamps change on each run.

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "summary": {
    "total_assigned_tasks": 3
  },
  "tasks": [
    {
      "id": "02bf67f5-b769-4eaf-9342-a9182404a98d",
      "title": "Assessment task 1",
      "description": "Created by the acceptance script.",
      "created_by": "9e226c44-c96b-4d96-bcf5-fba924cfe206",
      "created_by_id": "9e226c44-c96b-4d96-bcf5-fba924cfe206",
      "assigned_to": "jamesbond@example.com",
      "assigned_to_id": "4cee0f1a-0725-42ac-97c4-6657341ff216",
      "status": "todo",
      "priority": "high",
      "created_at": 1797230251,
      "updated_at": 1797230251
    },
    {
      "id": "ee03319b-9d31-4d93-9389-4d72c8ce5711",
      "title": "Assessment task 2",
      "description": "Created by the acceptance script.",
      "created_by": "9e226c44-c96b-4d96-bcf5-fba924cfe206",
      "created_by_id": "9e226c44-c96b-4d96-bcf5-fba924cfe206",
      "assigned_to": "jamesbond@example.com",
      "assigned_to_id": "4cee0f1a-0725-42ac-97c4-6657341ff216",
      "status": "todo",
      "priority": "medium",
      "created_at": 1797230251,
      "updated_at": 1797230251
    },
    {
      "id": "99821752-4c8e-4bec-bab0-57b19f0019b8",
      "title": "Assessment task 3",
      "description": "Created by the acceptance script.",
      "created_by": "9e226c44-c96b-4d96-bcf5-fba924cfe206",
      "created_by_id": "9e226c44-c96b-4d96-bcf5-fba924cfe206",
      "assigned_to": "jamesbond@example.com",
      "assigned_to_id": "4cee0f1a-0725-42ac-97c4-6657341ff216",
      "status": "todo",
      "priority": "low",
      "created_at": 1797230251,
      "updated_at": 1797230251
    }
  ],
  "total": 3,
  "cache": {
    "hit": false
  }
}
```

The next identical request returns the same `user`, `tasks`, and `summary`, with `"cache":{"hit":true}`.

## Code and security

`backend/src/domain` contains entities and rules; `application` contains services and repository interfaces; `infrastructure` implements SQLite, cryptography, email logging and cache; `http` contains controllers and DTOs. `backend/migrations` holds versioned SQL. `frontend/src/api` handles API requests, while pages and reusable components render them. Tests are under `backend/tests`, `frontend/tests`, and `frontend/e2e`.

Passwords use Argon2id. 2FA codes are HMAC-hashed, expire after five minutes, are single-use, and have attempt limits. The JWT is issued only after verification. Admin role checks run server-side. SQLx binds query parameters; input sizes are bounded; React escapes task text. The task cache is per user and invalidated on assignment. For local simplicity it is in memory, so it is not shared between API instances. Development seed and email routes are disabled outside development. This is an assessment app, not a deployed production service; production would need managed account provisioning, SMTP, HTTPS, persistent shared rate limiting/cache, monitoring, and key rotation. See the [HTML guide](docs/index.html) for the OWASP Top 10 mapping.

## Screenshots

![Admin creating and assigning tasks](docs/screenshots/admin.png)

![James Bond viewing three tasks and cached response](docs/screenshots/staff.png)

![Architecture and API documentation](docs/screenshots/guide.png)

AI assistance is described in [AI_USAGE.md](AI_USAGE.md).
