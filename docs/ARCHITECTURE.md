# สถาปัตยกรรมของ InkWell

## 1. ภาพรวม

InkWell ใช้แนวทาง **modular monolith แบบแบ่งตาม feature**: Laravel Rust เป็น Backend เดียว, Vue 3 เป็นหน้า UI และ Inertia เป็นตัวเชื่อมข้อมูลระหว่าง Handler กับ Vue Page โดยไม่ต้องสร้าง REST API สำหรับหน้าเว็บทุกหน้า

```text
Browser
  │
  │ HTTP / Inertia visit
  ▼
Laravel Rust
  ├── Router + Middleware
  ├── Auth / Session / Validation
  ├── HTTP Handlers
  │     └── Features (กฎธุรกิจที่แยกออกมาทดสอบได้)
  ├── Models / ORM
  ├── Migrations
  └── Inertia Page + Props
          │
          ▼
       Vue 3 Pages
          │
          ▼
       PostgreSQL
```

Laravel Rust ใช้ Axum และ Tokio เป็นพื้นฐานภายใน Framework แต่แอปนี้ไม่สร้าง Axum server เอง และไม่แยก Rust microservice เพิ่ม เพราะจะซ้ำความสามารถที่ Framework จัดเตรียมไว้แล้ว

## 2. โครงสร้าง Backend

- `src/routes/`: ประกาศ URL, HTTP method และ Middleware
- `src/http/handlers/`: รับ request, ใช้ authenticated user, validate input, เรียก ORM และเลือก Inertia page
- `src/features/`: กฎธุรกิจเฉพาะ feature ที่ไม่ควรผูกกับ HTTP/Database เช่น reading time และ excerpt
- `src/models/`: โครงสร้างข้อมูลที่ map กับตารางและ typed query columns
- `database/migrations/`: schema changes ที่ version control ได้

เราไม่สร้าง Repository Interface, Unit of Work, Domain Event Bus หรือ Service Container abstraction เพิ่มตั้งแต่แรก เพราะ ORM และ framework มีความสามารถเหล่านั้นอยู่แล้ว การเพิ่มชั้นโดยไม่มีปัญหาจริงจะทำให้ผู้เริ่มเรียนต้องกระโดดอ่านไฟล์มากขึ้น

## 3. Request Flow: สร้างบทความ

1. Vue `Articles/Editor.vue` ส่ง `POST /stories` ผ่าน Inertia `useForm()`
2. Router ส่ง request เข้า `articles::store` ภายใต้ `Authenticate` middleware
3. `Authenticated<User>` ให้ข้อมูลผู้ใช้ปัจจุบันโดยไม่รับ `user_id` จาก browser
4. `Valid<ArticleInput>` ให้ handler ได้ typed input หลังผ่าน validation
5. `create!` สร้าง `Article` ผ่าน Laravel Rust ORM
6. Handler redirect ไป `articles::mine` ด้วย route-aware redirect macro
7. Laravel Rust render `Articles/Mine` พร้อม props ให้ Vue

## 4. Request Flow: อ่านบทความ

1. Browser เข้า `GET /stories/{id}`
2. Handler ค้นหาด้วย typed model query และกรอง `status = published`
3. `first_or_fail()` คืน 404 เมื่อไม่มีบทความที่เผยแพร่
4. Rust feature คำนวณเวลาอ่าน
5. Inertia ส่ง `article` และ `reading_minutes` ไป Vue `Articles/Show.vue`

## 5. ความปลอดภัย

- การสร้างบทความใช้ ID ของผู้เขียนจาก `Authenticated<User>` เท่านั้น
- การแก้ไข/ลบ/เผยแพร่ใช้ query ที่กรองทั้ง article ID และ owner ID
- ถ้าผู้ใช้เปิด ID ของคนอื่น ระบบตอบ 404 เพื่อไม่เปิดเผยว่ารายการนั้นมีอยู่หรือไม่
- Draft ไม่ถูกส่งใน Public Feed และไม่สามารถเปิดผ่าน Public Show handler
- Validation ทำฝั่ง Backend เสมอ UI validation เป็นเพียงประสบการณ์ใช้งาน ไม่ใช่ trust boundary
- Password/session/authentication handlers มาจาก Official Laravel Rust Auth Starter Kit ไม่เขียนระบบรหัสผ่านเอง

## 6. ขอบเขต Frontend

Vue มีหน้าที่แสดงผลและส่ง user intent เท่านั้น ไม่ตัดสินสิทธิ์การเข้าถึง ไม่กำหนด owner ID และไม่คำนวณค่าที่ต้องเชื่อถือฝั่ง server

## 7. การขยายในอนาคต

เพิ่ม feature ใหม่ภายใต้ `features/<feature>.rs` เมื่อมี logic ที่ทดสอบได้แยกจาก request เช่น slug normalization หรือ moderation rules ส่วน handler ควรทำหน้าที่ orchestration เท่าที่จำเป็น หากต้องมี API สำหรับ mobile/third-party จริงจึงค่อยเพิ่ม `src/routes/api.rs` และ JSON handlers
