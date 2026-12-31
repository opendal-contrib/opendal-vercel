# opendal-vercel

[![CI](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE)

> **Note:** This project is independently developed and released as a community-maintained project outside the Apache Software Foundation (ASF). It is derived from Apache OpenDAL. The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

Vercel Artifacts and Vercel Blob service crates for applications built with Apache OpenDAL 0.60.

## Crates

| Crate | Path | Release | API docs |
| :--- | :--- | :--- | :--- |
| `opendal-service-vercel-artifacts` | [`vercel-artifacts`](./vercel-artifacts) | [crates.io](https://crates.io/crates/opendal-service-vercel-artifacts) | [docs.rs](https://docs.rs/opendal-service-vercel-artifacts/0.60.0) |
| `opendal-service-vercel-blob` | [`vercel-blob`](./vercel-blob) | [crates.io](https://crates.io/crates/opendal-service-vercel-blob) | [docs.rs](https://docs.rs/opendal-service-vercel-blob/0.60.0) |

## Compatibility

| Crate | `opendal-core` | Minimum Rust |
| :--- | :--- | :--- |
| `opendal-service-vercel-artifacts` 0.60 | 0.60 | 1.95 |
| `opendal-service-vercel-blob` 0.60 | 0.60 | 1.95 |

## Development

```shell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## Testing

Run the offline test suite with:

```shell
cargo test --workspace
```

The offline tests use in-process scripted HTTP transports with the real service
builders and operators. They do not read credentials or make network requests,
including on pull request CI.

Live behavior tests are opt-in and ignored by default. They require a dedicated,
disposable Vercel scope and variables from [`.env.example`](./.env.example);
tests never load `.env` files automatically, and `.env` is gitignored. For Vercel
Artifacts, use a disposable team/project and token; the test writes unique
artifact keys, and because this service has no delete operation those artifacts
are left to expire. For Vercel Blob, set `OPENDAL_VERCEL_BLOB_ROOT` to a
disposable prefix; the test appends a unique run directory, operates only on
exact keys under it, and attempts bounded cleanup of those keys regardless of
whether the operations succeed, fail, mismatch, or time out.

Copy `.env.example` to `.env` and fill in only the service you intend to test,
leaving the other service's token empty. Export the variables explicitly and
run only the matching live test from the repository root:

```shell
cp .env.example .env
# Fill in only the service you intend to test in .env.
```

Vercel Artifacts:

```shell
set -a
. ./.env
set +a
cargo test -p opendal-service-vercel-artifacts --test behavior -- --ignored --nocapture
```

Vercel Blob:

```shell
set -a
. ./.env
set +a
cargo test -p opendal-service-vercel-blob --test behavior -- --ignored --nocapture
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-vercel/blob/main/NOTICE).
