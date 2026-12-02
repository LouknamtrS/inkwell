# Learning Path: เรียน Rust ผ่าน InkWell

เป้าหมายคือเข้าใจ Rust จากโค้ดที่ใช้งานจริง ไม่ใช่ท่อง syntax อย่างเดียว แนะนำเรียนวันละ 30–45 นาที และทำตามลำดับ

## Phase 1 — อ่าน Rust data model

ไฟล์: `src/models/article.rs`

สิ่งที่ต้องเรียน:
- `struct`: รวมข้อมูลที่เป็น Article ไว้ใน type เดียว
- `String` และ `i64`: type ของข้อมูล ไม่ได้เป็นค่าที่ยืดหยุ่นแบบ dynamic
- `Option<T>`: ฟิลด์ที่ไม่มีค่าได้ เช่น `excerpt` และ `published_at`
- `#[model]`, `#[default]`: attribute macro ที่ Laravel Rust ใช้สร้างความสามารถ ORM จาก struct

แบบฝึกหัด: อธิบายว่าทำไม `published_at` เป็น `Option<Timestamp>` แต่ `title` เป็น `String` และลองเพิ่ม field `subtitle: Option<String>` พร้อม migration

## Phase 2 — Ownership และ Borrowing

ไฟล์: `src/features/articles.rs`

- `&str` คือการยืมข้อความมาอ่านโดยไม่ย้าย ownership
- `String` คือข้อความที่เป็นเจ้าของหน่วยความจำ
- `&Article` คือการยืม Article มาอ่าน
- `article.title.clone()` สร้าง String ใหม่ที่เป็นเจ้าของของตัวเอง
- iterator methods เช่น `split_whitespace`, `map`, `collect` ทำงานกับข้อมูลโดยไม่ต้องสร้าง loop แบบ imperative ทุกครั้ง

แบบฝึกหัด: เขียนฟังก์ชัน `normalize_title(input: &str) -> String` ที่ trim และยุบ whitespace โดยไม่แก้ input เดิม

## Phase 3 — Unicode, Iterator และ Collection

ไฟล์: `src/features/articles.rs`

- `Vec<_>` เก็บหลายค่าใน contiguous collection
- `iter()` ยืม element ทีละตัว
- `map()` แปลง element
- `collect::<Vec<_>>()` สร้าง Vec ใหม่จาก iterator
- `unicode-segmentation` ช่วยตัดข้อความตาม grapheme cluster ไม่ตัดสระ/วรรณยุกต์ไทยกลางชุด
- Reading time ใช้ heuristic: คำภาษาอังกฤษนับจาก whitespace ส่วนภาษาไทยประมาณ 1 คำต่อ 4 grapheme cluster เพราะภาษาไทยไม่ได้เว้นวรรคทุกคำ
- วิธีประมาณนี้เหมาะกับการแสดงเวลาอ่านคร่าว ๆ เท่านั้น ไม่ใช่ตัวตัดคำภาษาไทยที่แม่นยำ

แบบฝึกหัด: เพิ่ม unit test สำหรับ excerpt ที่มีภาษาไทย, emoji และข้อความที่มี newline แล้วทดลองปรับ heuristic กับบทความไทย/อังกฤษผสม

## Phase 4 — Result, Error Handling และ `?`

ไฟล์: `src/http/handlers/articles.rs`

- `laravel::Result<T>` ใช้แทน success หรือ framework error
- `?` ส่งต่อ error กลับ caller โดยไม่ต้องเขียน `match` ทุกจุด
- `first_or_fail()` ทำให้ flow ที่ต้องมี record ไม่ต้องจัดการ `Option<Article>` ซ้ำเอง
- `Valid<ArticleInput>` เป็น typed input ที่ผ่าน validation ก่อน handler ทำงาน

แบบฝึกหัด: เพิ่ม field `subtitle` แล้วทดสอบกรณี validation ผ่าน/ไม่ผ่าน

## Phase 5 — Async/Await

ไฟล์: `src/http/handlers/articles.rs`

- Database access เป็น async operation
- `.await` ให้ task รอผล operation โดยไม่ block thread แบบ synchronous I/O
- `async fn` คืน Future ที่ runtime ของ Tokio จัดตารางการทำงาน

แบบฝึกหัด: เพิ่ม query count หรือ query เพิ่มอย่างมีเหตุผล แล้วดูว่าตรงไหนจำเป็นต้อง `.await`

## Phase 6 — Attribute Macro และ Typed ORM

ไฟล์: `src/models/article.rs`, `articles.rs`, migration

- `#[model]` สร้าง typed model API
- `#[laravel::input(fills = Article)]` ประกาศ form struct ที่เติม model columns ได้
- `#[validate(...)]` กำหนด validation ที่ compiler และ framework รู้จัก
- `create!` และ update builder เชื่อม input กับ ORM โดยไม่ต้องรับ field ทุกตัวจาก client

แบบฝึกหัด: เพิ่ม `reading_minutes` เป็นค่าคำนวณใน props โดยไม่ persist ลง DB ก่อน แล้วอภิปรายว่าควร cache/persist เมื่อไร

## Phase 7 — Test-Driven Change

เริ่มจาก `src/features/articles.rs` แล้วเพิ่ม unit tests ก่อนแก้ rule จากนั้นใช้ `tests/http.rs` ทดสอบ behavior ระดับ HTTP

แบบฝึกหัด: เพิ่ม test ว่า guest ไม่สามารถ POST `/stories` และ test ว่าผู้ใช้ A ไม่สามารถแก้บทความของผู้ใช้ B

## Phase 8 — ต่อขยายเป็นแอปเผยแพร่บทความ

แนะนำลำดับ: Search → Tags → Comments → Likes → Markdown → Upload → Notifications → Moderation

ก่อนเริ่มแต่ละ Feature ให้เขียน acceptance criteria, migration plan, authorization rule และ test cases สั้น ๆ ก่อนลงมือ

## วิธีเรียนที่แนะนำ

1. เปิดไฟล์ตาม phase และอ่านจากบนลงล่าง
2. อธิบายโค้ดด้วยคำของตัวเองก่อนแก้
3. เปลี่ยนทีละเรื่องและเพิ่ม test ให้ตรง behavior
4. รัน `cargo test` และ `npm run check` ทุกครั้ง
5. จดสิ่งที่เรียนรู้ลง `docs/LEARNING_NOTES.md` ของตัวเอง
