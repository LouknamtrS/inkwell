# Architecture Decision Records

## ADR-001: Laravel Rust เป็น Backend Framework เดียว

**Decision:** ใช้ Laravel Rust สำหรับ routing, auth, validation, ORM, migration, session และ testing ทั้งหมด

**Reason:** เป้าหมายการเรียนคือ Laravel Rust โดยตรง ไม่ใช่การประกอบ Axum + ORM + auth เอง Framework ให้แนวคิดแบบ Laravel และ idiomatic Rust มาครบแล้ว

## ADR-002: Vue 3 + Inertia แทน React starter default

**Decision:** ใช้ Vue 3 + TypeScript + Inertia adapter

**Reason:** Laravel Rust รองรับ React, Vue และ Svelte ผ่าน Inertia; starter kit ที่ใช้เป็นฐานตั้งต้นมาด้วย React/Flux จึงแทน adapter และหน้า UI ด้วย Vue เพื่อให้เหมาะกับผู้เรียน

## ADR-003: Official Authentication Starter Kit เป็นฐาน

**Decision:** เริ่มจาก `laravel/laravel-rust-flux-react` เพื่อคง auth routes/handlers/configuration ที่ upstream จัดให้ แล้วเปลี่ยน frontend

**Reason:** ลดความเสี่ยงจากการเขียน password/session/security flow เอง และได้เรียนรู้รูปแบบที่ framework team สนับสนุน

## ADR-004: PostgreSQL เป็นฐานข้อมูลเริ่มต้น

**Decision:** ใช้ PostgreSQL ผ่าน Docker Compose

**Reason:** ตรงกับ default ของ Laravel Rust และลดความแตกต่างระหว่าง local กับ production-like development

## ADR-005: Modular Monolith ไม่ทำ Microservices

**Decision:** Backend อยู่ใน Rust application เดียว แบ่ง `routes`, `handlers`, `features`, `models`

**Reason:** Domain ยังไม่ใหญ่พอให้แยก deploy; การแยก service เพิ่ม network failure, contract และ operational overhead โดยไม่ช่วยการเรียนเบื้องต้น

## ADR-006: ไม่สร้าง Repository Layer ทับ ORM

**Decision:** Handler ใช้ typed model query ผ่าน Laravel Rust โดยตรง ส่วนกฎที่เป็น pure business logic แยกไว้ใน feature modules

**Reason:** ไม่มีหลาย data source หรือ persistence strategy ที่ต่างกัน การสร้าง repository wrapper ที่ pass-through อย่างเดียวเพิ่ม boilerplate และทำให้ผู้เรียนต้องตาม abstraction หลายชั้น

## ADR-007: ขอบเขตบทความ v1 เน้นแกน CRUD + Publish

**Decision:** มี Public Feed, Show, Draft, Edit, Publish, Delete, My Stories

**Reason:** เป็นชุดงานเล็กที่สอน routing, validation, auth, ownership, ORM, migration, Inertia และ testing ได้ครบ ก่อนขยายไป likes/comments/tags/search
