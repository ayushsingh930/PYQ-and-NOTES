# PYQ NOTEBOOK (RGPV Edition) — Module 1 & Module 2 (Rust + Leptos + Axum + SQLite)

Full-stack Rust web application combining:
- **Module 1 (Frontend)**: Leptos (CSR / WebAssembly) + Tailwind CSS with `#0B192C` deep navy desk, `#fbfbf8` ruled engineering paper (`28px` blue lines + left red margin), and GPU-accelerated `60–120 FPS` transitions.
- **Module 2 (Backend & Database)**: Axum + `sqlx` (SQLite) with a scalable relational schema (`universities → courses → branches → semesters → subjects → papers`) seeded with RGPV Bhopal B.Tech papers (2018–2024) across `CS`, `IT`, `ME`, `CE`, `EC`, `EE` and Semesters `1–8`.

## API Endpoints
- `GET /api/universities`
- `GET /api/papers?univ=rgpv&branch=cs&sem=5&q=...`
- `GET /api/papers/:id`

## Run Locally

1. **Start the Axum + SQLite backend** (auto-creates `pyq_notebook.db` and seeds RGPV data):
   ```bash
   cd pyq-notebook-leptos/backend
   cargo run
   ```
   The API listens on `http://127.0.0.1:3001`.

2. **Start the Leptos + Tailwind frontend** (in a second terminal):
   ```bash
   rustup target add wasm32-unknown-unknown
   cargo install trunk
   cd pyq-notebook-leptos
   trunk serve --open
   ```
   The frontend opens at `http://127.0.0.1:8080` and connects directly to the live Axum endpoints.
