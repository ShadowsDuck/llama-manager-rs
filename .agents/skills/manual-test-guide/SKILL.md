---
name: manual-test-guide
description: Writes step-by-step manual test instructions in the user's language that a human can follow by hand, with exactly what to click, what to type, and what should happen. Use this whenever the user asks how to test a feature or bug fix themselves ("เทสยังไง", "ขอขั้นตอนเทส", "ให้ผมลองเอง", "manual test", "reproduce บัค"), and after finishing a change that automated tests cannot confirm (UI behaviour, real processes, hardware, downloads).
---

# Manual test guide

Turn a change or a bug into a checklist that someone can follow without reading the code. Write it in the language the user is writing in, translating the headings and result form below, and keeping UI labels, commands, file paths and technical terms exactly as they appear.

## Before writing

- Read the diff or the code path being tested. Take button labels, field names, error messages and defaults from the code. A made-up label sends the tester looking for something that does not exist.
- Work out what could break, not only what should work.
- Note what automated tests already proved, so the human only checks what needs a human.
- Do not run the steps and report them as passed. This skill produces instructions; the human produces results.

## Output format

Start with:

- **ทดสอบอะไร**: one sentence
- **เตรียมก่อน**: the command that launches the app, required files, starting state
- **ใช้เวลาและความเสี่ยง**: note any step that deletes data, downloads something large or uses a lot of memory, and how to back up or use throwaway data first

Then one block per case:

### เคส N: <name> (ปกติ / กรณีผิดพลาด / ของเดิมต้องไม่พัง)

1. One action per step. Say which screen, which control, and the exact value to type.
2. ...

- **ต้องเห็น**: something observable (text, state, file, log line)
- **ถือว่าบัคถ้า**: the likely wrong behaviour

Order cases by risk, most important first. Cover the normal path, at least one bad input or interrupted action, and one nearby feature that the change could have broken. Usually 3–6 cases is enough; more than that and people stop testing.

Use concrete values. Write `พิมพ์ --port 9090 ในช่อง Extra args`, not "ใส่ค่าที่ไม่ถูกต้อง". If a value depends on the machine, say how to find it.

## End with a result form

```
เคส 1: ผ่าน / ไม่ผ่าน
ถ้าไม่ผ่าน: ทำถึงขั้นไหน, เห็นอะไร, log หรือภาพหน้าจอ
```

When the user sends back a failure, find the cause before changing code, then give only the cases that need retesting.

## Example

### เคส 1: ใส่ port ซ้ำใน Extra args (กรณีผิดพลาด)

1. เปิดหน้า `Models` แล้วเลือกโมเดลเล็กที่สุด
2. ในช่อง `Extra args` พิมพ์ `--port 9090`
3. กด `Start`

- **ต้องเห็น**: ข้อความบอกว่า `--port` ชนกับค่าที่แอปตั้ง และ server ไม่ถูกเปิด
- **ถือว่าบัคถ้า**: สถานะค้างที่ Loading หรือ server เปิดขึ้นมา
