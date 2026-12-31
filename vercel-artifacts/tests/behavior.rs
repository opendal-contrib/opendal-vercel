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
use opendal_service_vercel_artifacts::VercelArtifacts;

fn live_operator() -> Result<Operator> {
    let access_token = env::var("OPENDAL_VERCEL_ARTIFACTS_ACCESS_TOKEN")
        .expect("set OPENDAL_VERCEL_ARTIFACTS_ACCESS_TOKEN to run the Vercel Artifacts live test");
    assert!(
        !access_token.is_empty(),
        "OPENDAL_VERCEL_ARTIFACTS_ACCESS_TOKEN must not be empty"
    );

    let mut builder = VercelArtifacts::default().access_token(&access_token);
    if let Ok(endpoint) = env::var("OPENDAL_VERCEL_ARTIFACTS_ENDPOINT")
        && !endpoint.is_empty()
    {
        builder = builder.endpoint(&endpoint);
    }
    if let Ok(team_id) = env::var("OPENDAL_VERCEL_ARTIFACTS_TEAM_ID")
        && !team_id.is_empty()
    {
        builder = builder.team_id(&team_id);
    }
    if let Ok(team_slug) = env::var("OPENDAL_VERCEL_ARTIFACTS_TEAM_SLUG")
        && !team_slug.is_empty()
    {
        builder = builder.team_slug(&team_slug);
    }

    let ctx = OperationContext::new()
        .with_http_transport(HttpTransporter::new(ReqwestTransport::default()));
    Ok(Operator::new(builder)?.with_context(ctx))
}

fn unique_key() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("opendal-live-test-{}-{nanos}", std::process::id())
}

#[tokio::test]
#[ignore = "requires a disposable Vercel Artifacts scope and live credentials"]
async fn artifact_write_stat_read() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(60), async {
        let op = live_operator()?;

        let missing = unique_key();
        assert_eq!(
            op.stat(&missing).await.unwrap_err().kind(),
            ErrorKind::NotFound
        );

        let key = unique_key();
        let payload = b"opendal-vercel-artifacts-live-test";
        op.write(key.as_str(), payload.as_slice()).await?;

        let meta = op.stat(&key).await?;
        assert_eq!(meta.content_length(), payload.len() as u64);

        let body = op.read(&key).await?;
        assert_eq!(body.to_bytes().as_ref(), payload);
        Ok(())
    })
    .await
    .expect("live test timed out")
}
