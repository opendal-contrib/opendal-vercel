// Copyright 2026 opendal-contrib authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::env;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use opendal_core::{Entry, Error, ErrorKind, HttpTransporter, OperationContext, Operator, Result};
use opendal_http_transport_reqwest::ReqwestTransport;
use opendal_service_vercel_blob::VercelBlob;

const OPERATION_TIMEOUT: Duration = Duration::from_secs(120);
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(30);
const ROUNDTRIP_KEY: &str = "roundtrip.txt";
const COPY_KEY: &str = "copy.txt";
// These exact keys live under the unique per-run root created by live_operator,
// so cleanup only addresses blobs created by this test.
const OWNED_KEYS: [&str; 2] = [ROUNDTRIP_KEY, COPY_KEY];

fn required_env(name: &str) -> Result<String> {
    match env::var(name) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) => Err(Error::new(
            ErrorKind::ConfigInvalid,
            format!("{name} must not be empty"),
        )),
        Err(env::VarError::NotPresent) => Err(Error::new(
            ErrorKind::ConfigInvalid,
            format!("{name} must be set to run the Vercel Blob live test"),
        )),
        Err(env::VarError::NotUnicode(_)) => Err(Error::new(
            ErrorKind::ConfigInvalid,
            format!("{name} must be valid UTF-8"),
        )),
    }
}

fn live_operator() -> Result<Operator> {
    let token = required_env("OPENDAL_VERCEL_BLOB_TOKEN")?;
    let base_root = required_env("OPENDAL_VERCEL_BLOB_ROOT")?;
    let base_root = base_root.trim_matches('/');
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| {
            Error::new(ErrorKind::Unexpected, "system clock is before UNIX_EPOCH").set_source(err)
        })?
        .as_nanos();
    let run_name = format!("opendal-live-test-{}-{nanos}", std::process::id());
    let run_root = if base_root.is_empty() {
        format!("/{run_name}/")
    } else {
        format!("/{base_root}/{run_name}/")
    };

    let ctx = OperationContext::new()
        .with_http_transport(HttpTransporter::new(ReqwestTransport::default()));
    Ok(Operator::new(VercelBlob::default().root(&run_root).token(&token))?.with_context(ctx))
}

fn ensure_listed(entries: &[Entry], key: &str) -> Result<()> {
    let paths: Vec<String> = entries
        .iter()
        .map(|entry| entry.path().to_string())
        .collect();
    if paths.iter().any(|path| path == key) {
        Ok(())
    } else {
        Err(Error::new(
            ErrorKind::Unexpected,
            format!("listing did not include {key}: {paths:?}"),
        ))
    }
}

async fn exercise_operator(op: &Operator, payload: &[u8]) -> Result<()> {
    op.write(ROUNDTRIP_KEY, payload.to_vec()).await?;

    let meta = op.stat(ROUNDTRIP_KEY).await?;
    if meta.content_length() != payload.len() as u64 {
        return Err(Error::new(
            ErrorKind::Unexpected,
            format!(
                "{ROUNDTRIP_KEY} content length mismatch: expected {}, got {}",
                payload.len(),
                meta.content_length()
            ),
        ));
    }

    let body = op.read(ROUNDTRIP_KEY).await?;
    if body.to_bytes().as_ref() != payload {
        return Err(Error::new(
            ErrorKind::Unexpected,
            format!("{ROUNDTRIP_KEY} payload mismatch"),
        ));
    }

    ensure_listed(&op.list("/").await?, ROUNDTRIP_KEY)?;

    op.copy(ROUNDTRIP_KEY, COPY_KEY).await?;
    let copied = op.read(COPY_KEY).await?;
    if copied.to_bytes().as_ref() != payload {
        return Err(Error::new(
            ErrorKind::Unexpected,
            format!("{COPY_KEY} payload mismatch"),
        ));
    }
    ensure_listed(&op.list("/").await?, COPY_KEY)?;

    op.delete(COPY_KEY).await?;
    match op.stat(COPY_KEY).await {
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(err),
        Ok(_) => {
            return Err(Error::new(
                ErrorKind::Unexpected,
                format!("{COPY_KEY} still exists after delete"),
            ));
        }
    }
    Ok(())
}

async fn cleanup_owned_blobs_with_timeout(op: &Operator, timeout: Duration) -> Vec<String> {
    let mut failures = Vec::new();
    for key in OWNED_KEYS {
        match tokio::time::timeout(timeout, op.delete(key)).await {
            Ok(Ok(())) => {}
            Ok(Err(err)) => failures.push(format!("delete {key}: {err}")),
            Err(_) => failures.push(format!("delete {key}: timed out after {timeout:?}")),
        }
    }
    failures
}

fn finish(operation: Result<()>, cleanup_failures: Vec<String>) -> Result<()> {
    if cleanup_failures.is_empty() {
        return operation;
    }

    let cleanup_message = cleanup_failures.join("; ");
    let (kind, message) = match &operation {
        Ok(()) => (
            ErrorKind::Unexpected,
            format!("live test cleanup failed: {cleanup_message}"),
        ),
        Err(err) => (
            err.kind(),
            format!("live operations failed: {err}; cleanup failed: {cleanup_message}"),
        ),
    };
    let mut error = Error::new(kind, message).with_context("cleanup_error", &cleanup_message);
    if let Err(err) = operation {
        error = error.with_context("operation_error", err.to_string());
    }
    Err(error)
}

async fn execute_with_cleanup(
    op: &Operator,
    payload: &[u8],
    operation_timeout: Duration,
    cleanup_timeout: Duration,
) -> Result<()> {
    let operation =
        match tokio::time::timeout(operation_timeout, exercise_operator(op, payload)).await {
            Ok(result) => result,
            Err(_) => Err(Error::new(
                ErrorKind::Unexpected,
                format!("live operations timed out after {operation_timeout:?}"),
            )),
        };

    let cleanup_failures = cleanup_owned_blobs_with_timeout(op, cleanup_timeout).await;
    finish(operation, cleanup_failures)
}

#[tokio::test]
#[ignore = "requires a disposable Vercel Blob scope and live credentials"]
async fn blob_write_stat_read_copy_list_delete() -> Result<()> {
    let op = live_operator()?;
    let payload = b"opendal-vercel-blob-live-test";
    execute_with_cleanup(&op, payload, OPERATION_TIMEOUT, CLEANUP_TIMEOUT).await
}
