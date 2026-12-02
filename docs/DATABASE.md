# Database Design

## articles

| Column | Type | Nullable | Meaning |
|---|---|---:|---|
| id | bigint | no | Primary key |
| user_id | bigint FK users.id | no | Author |
| title | string | no | Article title |
| excerpt | text | yes | Optional introduction |
| body | text | no | Article body as plain text in v1 |
| status | string | no | `draft` or `published`, default `draft` |
| published_at | timestamp | yes | First/most recent publish timestamp |
| created_at | timestamp | no | Created time |
| updated_at | timestamp | no | Last update time |

## Indexes

- `(user_id, status)`: helps author story listing and ownership/status-filtered access
- `(status, published_at)`: supports public feed filter and newest-first ordering

## Relationship

`articles.user_id` references `users.id` with cascade delete. In this first release the handlers use the foreign key directly to make ownership checks explicit and easy to study. A formal `#[belongs_to]` relationship can be added as a learning exercise when author name/avatar is needed on story pages.

## Migration ownership

The table is declared in `database/migrations/2026_12_02_000001_create_articles_table.rs`. Laravel Rust compiles Rust migrations into the application and records executed migration names in the migrations table. Never edit an already shared/applied migration; create a new migration instead.
