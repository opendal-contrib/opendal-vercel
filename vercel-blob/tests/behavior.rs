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

use opendal_core::{ErrorKind, HttpTransporter, OperationContext, Operator, Result};
use opendal_http_transport_reqwest::ReqwestTransport;
use opendal_service_vercel_blob::VercelBlob;

fn live_operator() -> Result<Operator> {
    let token = env::var("OPENDAL_VERCEL_BLOB_TOKEN")
        .expect("set OPENDAL_VERCEL_BLOB_TOKEN to run the Vercel Blob live test");
    assert!(
        !token.is_empty(),
        "OPENDAL_VERCEL_BLOB_TOKEN must not be empty"
    );
    let base_root = env::var("OPENDAL_VERCEL_BLOB_ROOT")
        .expect("set OPENDAL_VERCEL_BLOB_ROOT to run the Vercel Blob live test");
    let base_root = base_root.trim_matches('/');
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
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

#[tokio::test]
#[ignore = "requires a disposable Vercel Blob scope and live credentials"]
async fn blob_write_stat_read_copy_list_delete() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(120), async {
        let op = live_operator()?;
        let payload = b"opendal-vercel-blob-live-test";
        let result: Result<()> = async {
            op.write("roundtrip.txt", payload.as_slice()).await?;
            let meta = op.stat("roundtrip.txt").await?;
            assert_eq!(meta.content_length(), payload.len() as u64);
            let body = op.read("roundtrip.txt").await?;
            assert_eq!(body.to_bytes().as_ref(), payload);

            let entries = op.list("/").await?;
            let paths: Vec<String> = entries
                .iter()
                .map(|entry| entry.path().to_string())
                .collect();
            assert!(
                paths.iter().any(|path| path == "roundtrip.txt"),
                "listing did not include written blob: {paths:?}"
            );

            op.copy("roundtrip.txt", "copy.txt").await?;
            let copied = op.read("copy.txt").await?;
            assert_eq!(copied.to_bytes().as_ref(), payload);
            let entries = op.list("/").await?;
            let paths: Vec<String> = entries
                .iter()
                .map(|entry| entry.path().to_string())
                .collect();
            assert!(
                paths.iter().any(|path| path == "copy.txt"),
                "listing did not include copied blob: {paths:?}"
            );

            op.delete("copy.txt").await?;
            assert_eq!(
                op.stat("copy.txt").await.unwrap_err().kind(),
                ErrorKind::NotFound
            );
            Ok(())
        }
        .await;

        let _ = op.delete("copy.txt").await;
        let _ = op.delete("roundtrip.txt").await;
        result
    })
    .await
    .expect("live test timed out")
}
