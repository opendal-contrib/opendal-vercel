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

## Testing

Run the offline test suite with:

```shell
cargo test --all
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
disposable prefix; the test appends a unique run directory, creates only keys
under it, and deletes the keys it creates.

Export the variables explicitly and run only the live test you intend to use:

```shell
cp .env.example .env
# Fill in disposable scope values in .env, then export them explicitly.
set -a
. ./.env
set +a
cargo test -p opendal-service-vercel-artifacts --test behavior -- --ignored --nocapture
cargo test -p opendal-service-vercel-blob --test behavior -- --ignored --nocapture
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-vercel/blob/main/NOTICE).
