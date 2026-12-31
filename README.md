# opendal-vercel

[![CI](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

Vercel Artifacts and Vercel Blob services for Apache OpenDAL™ (community-supported).

## Crates

| Crate | Path |
| :--- | :--- |
| `opendal-service-vercel-artifacts` | [`vercel-artifacts`](./vercel-artifacts) |
| `opendal-service-vercel-blob` | [`vercel-blob`](./vercel-blob) |

## Development

```shell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-vercel/blob/main/NOTICE).
