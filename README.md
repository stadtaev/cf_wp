# tadtaev.dev

Personal site with a client-side blog powered by a WASM markdown renderer.

## Architecture

```
browser → fetch .md → WASM (comrak) → HTML → DOM
```

- **No build step for posts** — write markdown, commit, push, live
- **No static site generator** — the browser renders markdown via WebAssembly
- **No server** — everything is static files on Cloudflare Pages

## Structure

```
index.html              homepage (with dino game)
blog.html               blog shell — loads WASM, routes, renders posts
pkg/                    compiled WASM + JS glue (committed, deployed)
posts/                  blog posts as markdown files
  .manifest             auto-generated list of post slugs (git hook)
md-renderer/            Rust crate (comrak → WASM)
scripts/
  build-renderer.sh     rebuild WASM after changing renderer code
```

## Write a post

1. Create `posts/my-post.md`:

```markdown
---
title: My Post
date: 2026-04-05
tags: [example]
description: A short summary
---

Your content here.
```

2. Commit and push:

```bash
git add posts/my-post.md
git commit -m "new post"
git push
```

The pre-commit hook auto-generates `.manifest`. Done.

## Change the renderer

```bash
# edit md-renderer/src/lib.rs
./scripts/build-renderer.sh
git add pkg/ && git commit -m "update renderer" && git push
```

## Setup after cloning

```bash
./scripts/install-hooks.sh
```

This points git to use the pre-commit hook that auto-generates `.manifest`.

## Requirements

- [Rust](https://rustup.rs/) + `wasm32-unknown-unknown` target
- [wasm-pack](https://rustwasm.github.io/wasm-pack/)

## Stack

- **Renderer**: Rust + [comrak](https://github.com/kivikakk/comrak) (GFM, frontmatter, syntax highlighting)
- **Frontend**: vanilla JS, no framework
- **Hosting**: any static host (Cloudflare Pages, Netlify, GitHub Pages, etc.)
