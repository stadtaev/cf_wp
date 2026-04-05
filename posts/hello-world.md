---
title: Hello World
date: 2026-04-04
tags: [meta, first-post]
description: The very first post on tadtaev.dev
---

# Hello World

Welcome to **tadtaev.dev**. This blog is rendered entirely client-side using a custom WASM markdown engine built with Rust and [comrak](https://github.com/kivikakk/comrak).

## How it works

1. You write a `.md` file
2. Drop it in the `posts/` folder
3. Push to git
4. The browser fetches the markdown and renders it via WebAssembly

No build step. No static site generator. Just files.

## Code example

```rust
#[wasm_bindgen]
pub fn render(markdown: &str) -> String {
    let html = markdown_to_html(body, &options);
    serde_json::to_string(&result).unwrap_or_default()
}
```

## GFM features

- [x] Task lists work
- [ ] Like this one
- ~~Strikethrough~~ too

| Feature | Status |
|---------|--------|
| Tables | Working |
| Autolinks | Working |
| Frontmatter | Working |

That's it. Simple.
