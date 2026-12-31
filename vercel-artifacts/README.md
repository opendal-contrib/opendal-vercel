# opendal-service-vercel-artifacts

[![CI](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-vercel/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE)
[![Crates.io](https://img.shields.io/crates/v/opendal-service-vercel-artifacts.svg)](https://crates.io/crates/opendal-service-vercel-artifacts)
[![docs.rs](https://img.shields.io/docsrs/opendal-service-vercel-artifacts)](https://docs.rs/opendal-service-vercel-artifacts/0.60.0)

> **Note:** This project is independently developed and released as a community-maintained project outside the Apache Software Foundation (ASF). It is derived from Apache OpenDAL. The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-vercel-artifacts` provides access to the Vercel Remote Cache artifact
service for applications built with Apache OpenDAL 0.60.

## Compatibility

| Crate version | `opendal-core` | Minimum Rust |
| :--- | :--- | :--- |
| 0.60.0 | 0.60 | 1.95 |

## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-vercel-artifacts
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_vercel_artifacts::{
    register_vercel_artifacts_service, VercelArtifacts, VERCEL_ARTIFACTS_SCHEME,
};

fn build_operator(builder: VercelArtifacts) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_vercel_artifacts_service(OperatorRegistry::get());
}

fn build_from_options(access_token: &str) -> Result<Operator> {
    Operator::via_iter(
        VERCEL_ARTIFACTS_SCHEME,
        [("access_token".to_string(), access_token.to_string())],
    )
}
```

`register_vercel_artifacts_service` registers the `vercel-artifacts` scheme
(`VERCEL_ARTIFACTS_SCHEME`) with the registry. Registration is only needed before
scheme-driven construction through `Operator::from_uri` or `Operator::via_iter`;
direct construction through `Operator::new` does not require registration.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`; see the
[`opendal-core` API documentation](https://docs.rs/opendal-core/0.60.0/opendal_core/).

## Documentation

- [Crate on crates.io](https://crates.io/crates/opendal-service-vercel-artifacts)
- [Rust API documentation (0.60.0)](https://docs.rs/opendal-service-vercel-artifacts/0.60.0)

## Testing

Offline tests run with `cargo test -p opendal-service-vercel-artifacts` and use an
in-process HTTP transport; they do not require credentials or network access.

Live behavior tests are ignored by default and require an explicitly disposable
Vercel Artifacts token/team/project. Export
`OPENDAL_VERCEL_ARTIFACTS_ACCESS_TOKEN` and, if needed, the optional
`OPENDAL_VERCEL_ARTIFACTS_ENDPOINT`, `OPENDAL_VERCEL_ARTIFACTS_TEAM_ID`, and
`OPENDAL_VERCEL_ARTIFACTS_TEAM_SLUG` variables (see the root `.env.example`), then
run from the repository root:

```shell
cargo test -p opendal-service-vercel-artifacts --test behavior -- --ignored --nocapture
```

The test writes unique artifact keys and reads them back. This service has no
delete operation, so use a disposable scope and let the generated artifacts
expire. Tests do not load `.env` files automatically and PR CI never runs the
ignored live test.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-vercel/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-vercel/blob/main/NOTICE).
