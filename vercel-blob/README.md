# Apache OpenDAL™ Vercel Blob Service

[![CI](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-vercel-blob` provides access to Vercel Blob storage for applications
built with Apache OpenDAL™.


## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-vercel-blob
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_vercel_blob::{register_vercel_blob_service, VercelBlob};

fn build_operator(builder: VercelBlob) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_vercel_blob_service(OperatorRegistry::get());
}
```

`register_for_uri` is only needed for scheme-driven construction through
`Operator::from_uri` or `Operator::via_iter`.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the
[`opendal-core` composition example](https://crates.io/crates/opendal-core).

## Documentation

- [Service configuration and examples](https://opendal.apache.org/services/vercel-blob)
- [Rust API documentation](https://docs.rs/opendal-service-vercel-blob)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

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
