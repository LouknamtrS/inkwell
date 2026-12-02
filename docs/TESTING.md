# Testing Guide

## 1. เป้าหมายของแต่ละระดับ

- **Unit tests**: ทดสอบ pure Rust rules โดยไม่ต้อง Database/HTTP เช่น reading time และ excerpt
- **Laravel HTTP tests**: boot application แบบ isolated และทดสอบ route, middleware, validation, redirects และ authorization
- **Frontend checks**: TypeScript, lint, formatting และ production bundle

## 2. คำสั่ง

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
npm run check
npm run types:check
npm run build
```

## 3. Tests ที่มีในโปรเจ็กต์

- `src/features/articles.rs`: ทดสอบ minimum reading time, rounding, Thai text heuristic, grapheme-safe excerpt และ whitespace normalization
- `tests/http.rs`: ตรวจว่า guest ถูก redirect เมื่อเข้า My Stories และเมื่อพยายามสร้างบทความ

## 4. Test cases ที่ควรเพิ่มก่อนปล่อย Feature

| Scenario | Expected result |
|---|---|
| Guest เข้า `/my/stories` | Redirect ไป login |
| Guest POST `/stories` | Redirect ไป login |
| Authenticated create with empty title | Validation error |
| Author create story | สร้างเป็น `draft` และผูกกับ user ที่ login |
| Guest open published story | แสดง Inertia page |
| Guest/author open draft public URL | 404 |
| Author A edits article owned by B | 404; no data change |
| Author publishes own draft | status เป็น published และมี published_at |
| Author deletes own article | row ถูกลบ |

## 5. Laravel Rust HTTP Test Pattern

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_private_pages(app: Application) {
    app.get("/my/stories")
        .await
        .assert_redirect_to("/login");
}
```

ใช้ `#[laravel::test]` เพื่อให้ framework boot application สำหรับ test และใช้ `app.get/post/put/delete` ทดสอบ HTTP จริงโดยไม่ต้องเปิด server port แยก
