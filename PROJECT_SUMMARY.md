# achievers-kcet-prep-hub: project understanding

This document describes the repository at [`ff56fb2dfd7b`](https://github.com/ANTOJERRIN/achievers-kcet-prep-hub/tree/ff56fb2dfd7b3df0d7c06d93ebc130c4e9bcadee). It is a source review inspired by the evidence-first approach in [REA](https://github.com/ANTOJERRIN/Reverse-engineer); the REA tool was not run. It describes the code inspected, not a live deployment or a complete audit.

## Problem and purpose

Help Class 11–12 students prepare for KCET through lessons and timed practice.

## Stack and responsibilities

- **Frontend:** React, TypeScript, Vite, Tailwind and component library.
- **Backend:** Python Django handles authentication, content and attempts; a Rust service enriches the dashboard via Django.
- **Data and database:** SQLite by default locally; PostgreSQL is configurable. Django models and migrations define the schema.

## Main workflow

Staff publish subjects, lessons and questions in Django admin → student registers or signs in → reads published content → starts/resumes a timed attempt, saves answers and submits → Django grades and records progress → Rust enriches dashboard study steps.

## Limits and open questions

Dashboard requests are routed to Rust, other API calls to Django. Production configuration and authentication depend on deployment; no live environment was inspected.

Further investigation should trace additional paths and run relevant checks before treating this overview as exhaustive or relying on deployment behavior.

## Evidence inspected

- [`src/lib/prep-api.ts`](https://github.com/ANTOJERRIN/achievers-kcet-prep-hub/blob/ff56fb2dfd7b3df0d7c06d93ebc130c4e9bcadee/src/lib/prep-api.ts)
- [`backend/prep/models.py`](https://github.com/ANTOJERRIN/achievers-kcet-prep-hub/blob/ff56fb2dfd7b3df0d7c06d93ebc130c4e9bcadee/backend/prep/models.py)
- [`backend/rust/src/main.rs`](https://github.com/ANTOJERRIN/achievers-kcet-prep-hub/blob/ff56fb2dfd7b3df0d7c06d93ebc130c4e9bcadee/backend/rust/src/main.rs)
- [`README.md`](https://github.com/ANTOJERRIN/achievers-kcet-prep-hub/blob/ff56fb2dfd7b3df0d7c06d93ebc130c4e9bcadee/README.md)
