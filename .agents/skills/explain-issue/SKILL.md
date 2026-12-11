---
name: explain-issue
description: Explain one issue ticket (e.g. .scratch/<feature>/issues/*.md) in plain friendly language. Use when the user asks, in any language, to explain, summarize, or unpack a ticket. Read-only; not for implementing the fix.
---

Read the ticket in full, then restate it in your own words. Stop using jargon and speak coherently. State it simply and concisely, like one friend talking to another.

- If no ticket is named, ask which one.
- Reply in the language the user wrote their message in, not the ticket's language. Explain any unavoidable term inline in plain words.
- Say only what the ticket says. If the cause, file, or method is missing, say the ticket doesn't say. Never invent code locations or estimates.
- Never edit files or claim anything was checked in code.

Use short headings (in the reply language): what it's about, what the problem is, what's wanted, how we know it's done (as things the user can try and observe, not a copied checklist). Add "rough fix" only if the user asks for one, taken from the ticket's own direction and labeled as not checked against code. Add "what the ticket doesn't say" only if an important gap matters.
