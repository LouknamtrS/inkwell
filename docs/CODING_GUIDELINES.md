# Coding Guidelines

## Rust

- ใช้ชื่อ `snake_case` สำหรับ module, function และ variable; ใช้ `PascalCase` สำหรับ type
- ใช้ type ที่สื่อความหมาย เช่น `Option<Timestamp>` แทน sentinel values
- ใช้ `Result<T>` และ `?` สำหรับ error propagation; หลีกเลี่ยง `unwrap()`/`expect()` ใน request path
- ยืมข้อมูลด้วย `&T` เมื่อไม่จำเป็นต้องเป็นเจ้าของ
- หลีกเลี่ยง `.clone()` ที่ไม่จำเป็น โดยเฉพาะใน loop หรือข้อมูลขนาดใหญ่
- ใช้ `features/` สำหรับ logic ที่ทดสอบได้โดยไม่ต้อง boot web server
- ใช้ Laravel Rust typed model/query/validation API ก่อน raw SQL หรือ abstraction ที่เขียนเอง
- อย่าใช้ `unsafe` เว้นแต่มีเหตุผลและเอกสารกำกับอย่างชัดเจน

## Backend / Security

- ทุก write route ต้องอยู่ภายใต้ authentication middleware และ/หรือมี authorization extractor ที่เหมาะสม
- ใช้ `Authenticated<User>` เพื่อระบุ actor ฝั่ง server
- query ข้อมูลที่แก้ไขโดย scope owner ใน query เดียวกับ record ID
- Draft ต้องไม่หลุดไป public query
- Validate ทุก field ที่ client ส่งมา แม้ UI จะมี `required`/`maxlength`
- ห้าม serialize password hash, token หรือ secret ไปยัง Inertia props/log
- ใช้ migration สำหรับ schema changes และ index ตาม query pattern จริง

## Vue / TypeScript

- ใช้ Vue SFC และ `<script setup lang="ts">`
- ระบุ prop type ด้วย TypeScript; หลีกเลี่ยง `any`
- ใช้ `useForm` และแสดง field errors จาก server
- อย่าทำ business authorization หรือสร้าง trusted owner IDs ใน browser
- แยก component เมื่อมี reuse หรือ UI complexity จริง ไม่สร้าง component สำหรับ markup สั้น ๆ ทุกชิ้น
- คุม UI ให้เรียบ อ่านง่าย และ responsive

## Architecture

- เริ่มจากเส้นทางที่ง่ายที่สุดที่ยังแยกความรับผิดชอบชัดเจน
- ไม่สร้าง repository/service interface สำหรับเรียก ORM อย่างเดียว
- เพิ่ม service layer เมื่อมี business rule ที่ใช้ซ้ำหรือ orchestration หลายขั้นตอนจริง
- เพิ่ม microservice เมื่อมี deployment/scaling/isolation requirement ไม่ใช่เพียงเพราะเขียน Rust
- ทุก abstraction ใหม่ต้องตอบได้ว่าลด coupling หรือเพิ่ม testability อย่างไร

## Definition of Done

- Acceptance Criteria ผ่าน
- Authorization และ validation ฝั่ง Backend ครบ
- มี tests ครอบคลุม behavior สำคัญ
- `cargo fmt --all -- --check` ผ่าน
- `cargo test` ผ่าน
- `npm run check`, `npm run types:check` และ `npm run build` ผ่าน
- docs และ Feature Map อัปเดตเมื่อจำเป็น


## ภาษาไทยและ Unicode

- หลีกเลี่ยงการนับคำภาษาไทยด้วย `split_whitespace()` เพียงอย่างเดียว เพราะคำในประโยคภาษาไทยมักไม่มีช่องว่างคั่น
- เมื่อตัด excerpt ให้ใช้ grapheme cluster ผ่าน `unicode-segmentation` แทนการตัด byte หรือ Unicode scalar value โดยตรง
- ระบุในเอกสารเสมอเมื่อค่าที่แสดง เช่น reading time เป็น heuristic ไม่ใช่ผลวิเคราะห์ภาษาที่แม่นยำ
