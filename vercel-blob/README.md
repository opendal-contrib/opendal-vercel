# opendal-service-vercel-blob

[![CI](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE)
[![Crates.io](https://img.shields.io/crates/v/opendal-service-vercel-blob.svg)](https://crates.io/crates/opendal-service-vercel-blob)
[![docs.rs](https://img.shields.io/docsrs/opendal-service-vercel-blob)](https://docs.rs/opendal-service-vercel-blob/0.60.0)

> **Note:** This project is independently developed and released as a community-maintained project outside the Apache Software Foundation (ASF). It is derived from Apache OpenDAL. The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-vercel-blob` provides access to Vercel Blob storage for applications
built with Apache OpenDAL 0.60.

## Compatibility

| Crate version | `opendal-core` | Minimum Rust |
| :--- | :--- | :--- |
| 0.60.0 | 0.60 | 1.95 |

## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-vercel-blob
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_vercel_blob::{
    register_vercel_blob_service, VercelBlob, VERCEL_BLOB_SCHEME,
};

fn build_operator(builder: VercelBlob) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_vercel_blob_service(OperatorRegistry::get());
}

fn build_from_options(token: &str) -> Result<Operator> {
    Operator::via_iter(
        VERCEL_BLOB_SCHEME,
        [("token".to_string(), token.to_string())],
    )
}
```

`register_vercel_blob_service` registers the `vercel-blob` scheme
(`VERCEL_BLOB_SCHEME`) with the registry. Registration is only needed before
scheme-driven construction through `Operator::from_uri` or `Operator::via_iter`;
direct construction through `Operator::new` does not require registration.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`; see the
[`opendal-core` API documentation](https://docs.rs/opendal-core/0.60.0/opendal_core/).

## Documentation

- [Crate on crates.io](https://crates.io/crates/opendal-service-vercel-blob)
- [Rust API documentation (0.60.0)](https://docs.rs/opendal-service-vercel-blob/0.60.0)

## Testing

Offline tests run with `cargo test -p opendal-service-vercel-blob` and use an
in-process HTTP transport; they do not require credentials or network access.

Live behavior tests are ignored by default and require an explicitly disposable
Vercel Blob scope. Export `OPENDAL_VERCEL_BLOB_ROOT` and
`OPENDAL_VERCEL_BLOB_TOKEN` (see the root `.env.example`), then run from the
repository root:

```shell
cargo test -p opendal-service-vercel-blob --test behavior -- --ignored --nocapture
```

The test appends a unique run directory under the configured root, operates only
on exact keys under that directory, and attempts bounded cleanup of those keys
regardless of operation success, error, mismatch, or timeout. Cleanup failures
are returned with any operation errors. Tests do not load `.env` files
automatically and PR CI never runs the ignored live test.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-vercel/blob/main/NOTICE).
