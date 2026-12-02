# Development Guide

## 1. เริ่มต้น

```bash
./create-inkwell.sh inkwell
cd inkwell
docker compose up -d postgres
laravel migrate
laravel dev
```

`laravel dev` ของ Laravel Rust เริ่ม HTTP application, queue worker และ Vite Plus dev server ให้พร้อมกัน

## 2. เพิ่ม Feature ใหม่

1. ระบุ user story และ acceptance criteria
2. ออกแบบข้อมูลและ migration ก่อน หากมี persistence
3. เพิ่ม model หรือ relationship เมื่อจำเป็น
4. เพิ่ม pure business rule ใน `src/features/` เฉพาะ logic ที่แยกทดสอบได้
5. เพิ่ม typed input + validation ใน handler module
6. เพิ่ม route และ middleware
7. เพิ่ม Inertia props และ Vue page/component
8. เพิ่ม unit และ HTTP tests
9. อัปเดต `FEATURE_MAP.md`, `DATABASE.md` และ `LEARNING_PATH.md` เมื่อ Feature นั้นเปิดแนวคิดใหม่

## 3. รูปแบบ Handler

Handler ควรทำหน้าที่ orchestration เท่านั้น:
- รับ extractor ที่ชัดเจน (`Params`, `Authenticated`, `Valid`)
- query model เท่าที่จำเป็น
- เรียก domain rule จาก `features/`
- return `Page`, `Redirect` หรือ response ที่เหมาะกับ route

อย่าย้าย business rule ไปฝังใน Vue และอย่าให้ handler รับ `user_id` จาก client เพื่อระบุเจ้าของข้อมูล

## 4. Database

สร้าง migration ผ่าน CLI:

```bash
laravel make:migration add_slug_to_articles_table
```

แก้ schema ในไฟล์ Rust migration แล้วทดสอบ:

```bash
laravel migrate
cargo test
```

อย่าแก้ migration ที่รันบน environment ที่แชร์กันแล้ว ให้สร้าง migration ใหม่

## 5. Frontend

- ใช้ Vue 3 Composition API (`<script setup lang="ts">`)
- ใช้ `Link` สำหรับ Inertia navigation
- ใช้ `useForm` สำหรับ submit form, processing state และ validation errors
- ใช้ server props เป็น source of truth สำหรับข้อมูลที่ persist
- ไม่สร้าง Pinia หรือ client-side router จนกว่าจะมีเหตุผลที่ชัดเจน

## 6. การแก้ปัญหาเบื้องต้น

- `cargo` compile error: อ่าน compile error แรกก่อน มักเป็น root cause; ตรวจ `Cargo.toml` และ API ใน Rust docs version ที่โปรเจ็กต์ pin ไว้
- npm peer dependency error: ตรวจ Node version และ dependency versions ใน `package.json`; อย่าบังคับ `--legacy-peer-deps` โดยไม่เข้าใจผล
- DB connection refused: ตรวจ `docker compose ps`, port 5432 และ `DATABASE_URL`
- migration ไม่ถูกพบ: ตรวจ path `database/migrations/` และการ register `migrations!` ใน `src/app.rs`
- Inertia หา page ไม่พบ: ชื่อ `inertia::render("Folder/Page", ...)` ต้องตรงกับ `resources/js/pages/Folder/Page.vue`

## 7. Beta Upgrade Policy

Laravel Rust ยังเป็น Beta:
- เก็บ `UPSTREAM_REVISION.txt` ไว้เพื่อย้อนดูฐาน starter kit ที่เริ่มต้น
- เก็บ `Cargo.lock` และ `package-lock.json` ใน Git
- ก่อนอัปเดต `laravel-rust` หรือ official starter ให้ทำ branch แยก
- อ่าน release notes, รัน `cargo test`, `npm run check`, `npm run build` และทดสอบ auth flow ก่อน merge
