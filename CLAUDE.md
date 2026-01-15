# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
# Full build (WASM template + CLI)
./scripts/build.sh

# Build CLI only
cargo build --release -p docfind

# Run tests
cargo test

# Run a single test
cargo test test_search_single_word
```

Prerequisites: Rust, wasm-pack, Node.js (for esbuild)

## Architecture

This is a Rust workspace with three crates that work together to create a client-side document search engine:

### Crates

- **core** (`docfind_core`) - Shared library with two feature flags:
  - `cli` feature: Enables `build_index()` for indexing documents using RAKE keyword extraction
  - `wasm` feature: Enables `search()` for querying the index with fuzzy matching

- **cli** (`docfind`) - CLI tool that:
  1. Builds an index from JSON documents using `docfind_core`
  2. Parses a pre-compiled WASM template (`wasm/pkg/docfind_bg.wasm`)
  3. Patches the WASM binary to embed the index by modifying memory and data sections
  4. Outputs `docfind.js` + `docfind_bg.wasm` with embedded index

- **wasm** (`docfind-wasm`) - WASM module that exposes `search()` to JavaScript. Contains placeholder globals (`INDEX_BASE`, `INDEX_LEN`) that the CLI patches with actual values.

### Data Flow

1. **Build time**: `documents.json` → CLI → index embedded in WASM data segment
2. **Runtime**: Browser loads WASM → `OnceLock` deserializes index on first search → FST fuzzy search → FSST decompression → results

### Key Data Structures

- **Index**: FST map (keyword → index) + FSST-compressed document strings + keyword-to-document mapping with scores + parallel vectors for dates/categories/pagetypes
- **Document strings**: Stored as 4 consecutive strings per document (title, category, href, body) in `FsstStrVec`
- **Scoring**: Keywords from metadata get score 100, title words get 90, RAKE-extracted body keywords get their RAKE score

### Search API

The `search()` function accepts:
- `query`: Search string
- `max_results`: Maximum results to return
- `sort`: `SortOrder::Relevance` (default), `SortOrder::DateDesc`, or `SortOrder::DateAsc`
- `category`: Optional category filter
- `pagetype`: Optional pagetype filter

WASM bindings accept sort as string: `"relevance"`, `"date_desc"`, `"date_asc"`
