# InkWell — Laravel Rust + Vue 3 + Inertia

InkWell คือโปรเจ็กต์ฝึกพัฒนาเว็บเผยแพร่บทความในแนวคิดแบบ Medium โดยใช้ **Laravel Rust เป็น Backend Framework จริงทั้งระบบ** และใช้ **Vue 3 + Inertia เป็น Frontend**

> Laravel Rust ยังอยู่ในสถานะ Beta ณ วันที่จัดทำ โปรเจ็กต์นี้ตั้งใจใช้เป็น Learning Project ไม่ควรนำขึ้น Production โดยไม่ทบทวน API/ข้อจำกัดของ Beta และรันชุดทดสอบใน environment จริงก่อน

## สิ่งที่ได้ในรุ่นเริ่มต้น

- Authentication จาก Official Laravel Rust Auth Starter Kit: สมัครสมาชิก, Login, Logout, Forgot Password และ Reset Password
- หน้า Public Feed แสดงบทความที่เผยแพร่แล้ว
- หน้าอ่านบทความ
- สร้างและแก้ไข Draft
- Publish และ Delete บทความ
- หน้า My Stories แสดงบทความของผู้ใช้ปัจจุบัน
- ตรวจสิทธิ์เจ้าของบทความฝั่ง Backend
- คำนวณ Reading Time และสร้าง Excerpt ด้วย Rust
- Vue 3 + TypeScript + Inertia + Tailwind CSS
- Rust unit tests และ Laravel HTTP feature tests (smoke tests สำหรับ guest access; เพิ่มกรณี author/validation ก่อนใช้งานจริง)
- เอกสารภาษาไทย, Feature Map, Coding Guidelines และ Learning Path

## วิธีสร้างโปรเจ็กต์จริงบนเครื่อง

ZIP นี้เป็น **Project Bootstrap Kit** ซึ่งจะดึง Official Laravel Rust Authentication Starter Kit มาเป็นฐาน แล้วปรับเป็น InkWell โดยอัตโนมัติ เพราะ environment ที่ใช้จัดเตรียมไฟล์นี้ไม่สามารถเข้าถึง GitHub เพื่อ clone/compile โครงการต้นทางได้โดยตรง ดังนั้น ZIP นี้ยังไม่ใช่ source tree ที่ผ่าน `cargo check`; ตัวสร้างจะประกอบ source tree จริงและติดตั้ง dependencies บนเครื่องของคุณ

### 1) ติดตั้งเครื่องมือ

- Rust 1.99 หรือใหม่กว่า ผ่าน rustup
- Laravel CLI รุ่นที่รองรับ Laravel Rust
- Node.js ตาม engine ของ starter kit: `^22.18.0 || ^24.11.0 || >=26.0.0`
- npm และ Git
- Docker Desktop (ทางเลือก หากต้องการใช้ PostgreSQL ผ่าน Compose)

### 2) สร้าง InkWell

แตก ZIP นี้ แล้วเปิด Terminal ในโฟลเดอร์ที่แตกไฟล์:

```bash
chmod +x create-inkwell.sh
./create-inkwell.sh inkwell
```

สคริปต์จะ:
1. Clone Official Laravel Rust Authentication Starter Kit
2. เก็บ upstream commit SHA ไว้ใน `UPSTREAM_REVISION.txt`
3. ปรับ Backend routes/models/migrations และเพิ่ม feature articles
4. ถอด React/Flux frontend ออก แล้วติดตั้ง Vue 3 + Inertia adapter
5. ติดตั้ง npm dependencies
6. สร้าง `.env` และ APP_KEY สำหรับ local development
7. เริ่ม Git repository ของ InkWell แยกจาก upstream

### 3) เริ่ม PostgreSQL

```bash
cd inkwell
docker compose up -d postgres
```

หรือใช้ PostgreSQL ที่ติดตั้งในเครื่อง แล้วปรับ `DATABASE_URL` ใน `.env`

### 4) สร้างตารางและรันแอป

```bash
laravel migrate
laravel dev
```

เปิด <http://127.0.0.1:8000> แล้วสมัครสมาชิกที่ `/register`

> ใช้ mail driver แบบ `log` ใน local development สำหรับทดลอง flow reset password; ลิงก์ reset จะถูกเขียนลง log ตามค่า mailer ที่กำหนดใน `.env`

## คำสั่งที่ใช้บ่อย

```bash
# Rust tests
cargo test

# Rust formatting
cargo fmt --all -- --check

# Rust lint (หาก dependencies และ features ใน beta รองรับใน environment)
cargo clippy --all-targets -- -D warnings

# Frontend lint / format / type checks
npm run check
npm run types:check

# Frontend production build
npm run build

# ดู routes ที่ Laravel Rust register ไว้
laravel route:list
```

## เอกสารประกอบ

- [`AGENTS.md`](AGENTS.md) — กติกาสำหรับผู้ร่วมพัฒนาและ Coding Agents
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — ภาพรวมสถาปัตยกรรมและ Request Flow
- [`docs/FEATURE_MAP.md`](docs/FEATURE_MAP.md) — ฟีเจอร์ใช้ความสามารถใดของ Laravel Rust
- [`docs/LEARNING_PATH.md`](docs/LEARNING_PATH.md) — เส้นทางเรียน Rust ผ่านโค้ดจริง
- [`docs/DEVELOPMENT_GUIDE.md`](docs/DEVELOPMENT_GUIDE.md) — วิธีเพิ่มฟีเจอร์และรันระบบ
- [`docs/CODING_GUIDELINES.md`](docs/CODING_GUIDELINES.md) — ข้อตกลงการเขียนโค้ด
- [`docs/TESTING.md`](docs/TESTING.md) — แนวทางทดสอบ
- [`docs/DATABASE.md`](docs/DATABASE.md) — โครงสร้างข้อมูลและ Migration
- [`docs/DECISIONS.md`](docs/DECISIONS.md) — เหตุผลในการตัดสินใจออกแบบ

## ขอบเขตที่ยังไม่รวม

รอบนี้ยังไม่ได้ `cargo check` หรือรัน Runtime ของ Laravel Rust ใน environment ที่สร้าง ZIP; หลัง bootstrap บนเครื่องที่มี toolchain ให้รันชุดคำสั่งใน `docs/TESTING.md` ก่อนเริ่มเรียนจาก Feature Flow

รุ่นแรกมุ่งให้เข้าใจ Framework และพื้นฐาน Rust ก่อน จึงยังไม่รวม Comment, Like, Tag/Category, Image Upload, Markdown rendering, Search, Notification และระบบ Moderation วางเป็นโจทย์ต่อยอดไว้ใน Learning Path แล้ว
