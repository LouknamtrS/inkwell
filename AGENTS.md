# InkWell — Agent / Contributor Instructions

Before changing code, read:

1. `docs/ARCHITECTURE.md`
2. `docs/CODING_GUIDELINES.md`
3. `docs/FEATURE_MAP.md`
4. Relevant section in `docs/LEARNING_PATH.md`

## Project constraints

- Backend must remain Laravel Rust. Do not add Laravel PHP, Composer, or an independent Axum application.
- Keep the backend as one Laravel Rust application. Do not introduce microservices without a documented requirement.
- Frontend is Vue 3 + TypeScript + Inertia. Do not reintroduce React/Flux or a separate frontend router.
- Use Laravel Rust's route, auth, validation, model, migration, Inertia, and testing APIs before adding third-party infrastructure.
- Keep handlers thin. Pure domain rules belong in `src/features/` and should have native Rust unit tests.
- Derive the author from `Authenticated<User>`, never from a request field.
- Scope private article queries by both record ID and current user ID.
- Never make a draft reachable through the public feed or public show route.
- Do not return secrets or password hashes in Inertia props.
- Update the Thai docs and feature map when a change teaches a new Laravel Rust capability or Rust concept.

## Required verification

Run `cargo fmt --all -- --check`, `cargo test`, `npm run check`, `npm run types:check`, and `npm run build` for meaningful changes. If a command cannot run, report the exact blocker rather than claiming it passed.
