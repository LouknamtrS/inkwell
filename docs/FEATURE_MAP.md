# Feature Map: ฟีเจอร์กับ Laravel Rust

| Feature | Laravel Rust capability | ตำแหน่งหลัก |
|---|---|---|
| Register / Login / Logout | Auth, Sessions, Password Hashing, Middleware | `src/http/handlers/auth/`, `src/routes/web.rs`, `src/app.rs` |
| Forgot / Reset Password | Password Broker, Validation, Mail | `src/http/handlers/auth/password_reset_links.rs`, `password_resets.rs` |
| Public Feed | Routing, Typed Model Query, Inertia Props | `src/http/handlers/articles.rs` → `Articles/Index.vue` |
| Read Article | Route Params, ORM Query, `first_or_fail`, Inertia | `articles::show` → `Articles/Show.vue` |
| Create Draft | `Authenticated<User>`, `Valid<T>`, `#[laravel::input]`, `create!` | `articles::store` |
| Edit Draft / Published Story | ORM model update builder, owner-scoped query | `articles::edit`, `articles::update` |
| Publish | Typed ORM update builder, timestamps | `articles::publish` |
| Delete | Model `delete()` consumes the model | `articles::destroy` |
| Author-only access | Auth middleware + authenticated extractor + scoped query | `owned_article` |
| Article table | Rust Migrations + Schema Builder + foreign key + indexes | `database/migrations/` |
| Reading Time / Excerpt | Rust functions, iterators, Unicode grapheme segmentation | `src/features/articles.rs` |
| SPA Navigation | Inertia + Vue 3 adapter | `resources/js/app.ts`, `resources/js/pages/` |
| Form + Validation Errors | Inertia `useForm` + Laravel typed validation | Vue forms + `Valid<ArticleInput>` |
| HTTP regression tests | Laravel Rust testing macro + isolated application | `tests/http.rs` |
| Error page | Inertia error page configured by upstream middleware | `resources/js/pages/Error.vue` |
| Pure rule tests | Native Rust `#[test]` | `src/features/articles.rs` |

## Official auth starter kit ที่ใช้

ตัวโปรเจ็กต์เริ่มจาก `laravel/laravel-rust-flux-react` เพื่อใช้ Authentication handlers และ configuration ที่ทีม Laravel จัดเตรียมไว้ แล้วเปลี่ยน frontend adapter เป็น Vue 3 + Inertia โดยไม่ใช้ PHP backend หรือ Axum service แยก

## สิ่งที่ยังเป็นโจทย์ต่อยอด

| Feature ที่ยังไม่ทำ | ความสามารถที่ควรศึกษาเมื่อ implement |
|---|---|
| Search | Typed query filters, pagination, full-text search |
| Tags / Categories | ORM relationships, many-to-many, migrations |
| Comments | Relationships, authorization, validation |
| Likes | Unique constraints, relationship attach/detach, transactions |
| Image Upload | File Storage, validation, signed/public URLs |
| Markdown | Sanitization, content rendering, security |
| Notifications | Notifications, Mail, Queues |
| Moderation | Policies/authorization, state transitions, audit log |
| Draft autosave | Inertia partial visits, debounce, optimistic UX |
