# COCOMO II.2000 & COCOMO 81 Engineering Report — Isekai Japanese School (`cyberia-org/isekaijapanese`)

- **Repository**: `https://github.com/cyberia-org/isekaijapanese`
- **Live Site**: `https://cyberia-org.github.io/isekaijapanese/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Interactive Japanese Mini-Quiz
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`1,190 SLOC`) | All Tracked Text (`1,230 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **1,190 SLOC** (10 files) | **1,230 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `3.56 PM` · `5.50 mo` · **$40,048** (`34,04,064 INR`) | `3.69 PM` · `5.56 mo` · **$41,531** (`35,30,103 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.68 PM` · `4.33 mo` · **$18,915** (`16,07,790 INR`) | `1.74 PM` · `4.38 mo` · **$19,616** (`16,67,320 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.76 PM` · `3.36 mo` · **$8,507** (`7,23,071 INR`) | `0.78 PM` · `3.40 mo` · **$8,822** (`7,49,843 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **733** |
| Rust (`crates/isekai-core`, `crates/isekai-wasm`) | 2 | **373** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **84** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **40** |
| **Code, Configs & Build Subtotal** | **10** | **1,190** |
| **All Tracked Text Total** | **13** | **1,230** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 1.190 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.190 | 2.88 | 437.9 | 3.74 | 0.77 | **$32,411** | **27,54,907** |
| Basic COCOMO 81 — Semi-Detached | 1.190 | 3.65 | 554.1 | 3.93 | 0.93 | **$41,010** | **34,85,823** |
| COCOMO II.2000 — Nominal | 1.190 | 3.56 | 541.1 | 5.50 | 0.65 | **$40,048** | **34,04,064** |
| COCOMO II.2000 — Classical Calibrated | 1.190 | 1.68 | 255.6 | 4.33 | 0.39 | **$18,915** | **16,07,790** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **1.190** | **0.76** | **114.9** | **3.36** | **0.23** | **$8,507** | **7,23,071** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 1.230 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.230 | 2.98 | 453.4 | 3.79 | 0.79 | **$33,556** | **28,52,220** |
| Basic COCOMO 81 — Semi-Detached | 1.230 | 3.78 | 575.0 | 3.98 | 0.95 | **$42,557** | **36,17,316** |
| COCOMO II.2000 — Nominal | 1.230 | 3.69 | 561.1 | 5.56 | 0.66 | **$41,531** | **35,30,103** |
| COCOMO II.2000 — Classical Calibrated | 1.230 | 1.74 | 265.0 | 4.38 | 0.40 | **$19,616** | **16,67,320** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **1.230** | **0.78** | **119.2** | **3.40** | **0.23** | **$8,822** | **7,49,843** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/isekaijapanese`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/isekaijapanese`](https://github.com/cyberia-org/isekaijapanese) (Public, `225 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **0.75 MB** (`767.7 KB`) |
| **Raw Brain On-Disk Footprint** | 0.97 MB (`997.6 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **13,577** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.72 KB/SLOC` (`12.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `3.41x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$7,247** (`6,16,014 INR`, `0.64 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.88% share)** | **$3** (`264 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 114.9 KB | 0.11 MB | 15.0% |
| Steps, Tasks & Messages | 61.1 KB | 0.06 MB | 8.0% |
| Scratch Scripts (`scratch/`) | 87.4 KB | 0.09 MB | 11.4% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 504.4 KB | 0.49 MB | 65.7% |

<!-- END_BRAIN_DATA_ADDENDUM -->
