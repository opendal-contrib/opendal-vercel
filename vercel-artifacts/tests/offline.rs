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

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::stream;
use http::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE};
use http::{Method, Request, Response, StatusCode};
use opendal_core::{
    Buffer, ErrorKind, HttpBody, HttpTransport, HttpTransporter, OperationContext, Operator, Result,
};
use opendal_service_vercel_artifacts::VercelArtifacts;

#[derive(Clone, Debug)]
struct RecordedRequest {
    method: Method,
    uri: String,
    authorization: Option<String>,
    content_type: Option<String>,
    content_length: Option<String>,
    body: Vec<u8>,
}

struct ScriptedResponse {
    status: StatusCode,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl ScriptedResponse {
    fn new(status: StatusCode, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

#[derive(Clone, Default)]
struct LocalTransport {
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    responses: Arc<Mutex<VecDeque<ScriptedResponse>>>,
}

impl LocalTransport {
    fn new(responses: impl IntoIterator<Item = ScriptedResponse>) -> Self {
        Self {
            requests: Arc::new(Mutex::new(Vec::new())),
            responses: Arc::new(Mutex::new(responses.into_iter().collect())),
        }
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl HttpTransport for LocalTransport {
    async fn fetch(&self, req: Request<Buffer>) -> Result<Response<HttpBody>> {
        let (parts, body) = req.into_parts();
        self.requests.lock().unwrap().push(RecordedRequest {
            method: parts.method,
            uri: parts.uri.to_string(),
            authorization: parts
                .headers
                .get(AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string),
            content_type: parts
                .headers
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string),
            content_length: parts
                .headers
                .get(CONTENT_LENGTH)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string),
            body: body.to_bytes().to_vec(),
        });

        let scripted = self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected request");
        let mut builder = Response::builder().status(scripted.status);
        for (name, value) in scripted.headers {
            builder = builder.header(name, value);
        }
        let len = scripted.body.len() as u64;
        Ok(builder
            .body(HttpBody::new(
                stream::iter([Ok(Buffer::from(scripted.body))]),
                Some(len),
            ))
            .unwrap())
    }
}

fn build_operator(builder: VercelArtifacts, transport: &LocalTransport) -> Operator {
    let ctx = OperationContext::new().with_http_transport(HttpTransporter::new(transport.clone()));
    Operator::new(builder).unwrap().with_context(ctx)
}

#[tokio::test]
async fn default_endpoint_and_access_token_are_used() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let transport = LocalTransport::new([
            ScriptedResponse::new(StatusCode::OK, Vec::new()).header("content-length", "4")
        ]);
        let op = build_operator(
            VercelArtifacts::default().access_token("sample-access-token"),
            &transport,
        );

        let meta = op.stat("abc123").await.unwrap();
        assert_eq!(meta.content_length(), 4);

        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, Method::HEAD);
        assert_eq!(
            requests[0].uri,
            "https://api.vercel.com/v8/artifacts/abc123"
        );
        assert_eq!(
            requests[0].authorization.as_deref(),
            Some("Bearer sample-access-token")
        );
    })
    .await
    .expect("test timed out");
}

#[tokio::test]
async fn optional_endpoint_and_team_settings_are_wired() {
    let cases = [
        (None, None, None, "https://api.vercel.com/v8/artifacts/key"),
        (
            Some("https://cache.example.com/"),
            None,
            None,
            "https://cache.example.com/v8/artifacts/key",
        ),
        (
            None,
            Some("team_abc"),
            None,
            "https://api.vercel.com/v8/artifacts/key?teamId=team_abc",
        ),
        (
            None,
            None,
            Some("my-team"),
            "https://api.vercel.com/v8/artifacts/key?slug=my-team",
        ),
        (
            Some("https://cache.example.com"),
            Some("team_abc"),
            Some("my-team"),
            "https://cache.example.com/v8/artifacts/key?teamId=team_abc&slug=my-team",
        ),
    ];

    tokio::time::timeout(Duration::from_secs(10), async {
        for (endpoint, team_id, team_slug, expected_uri) in cases {
            let transport =
                LocalTransport::new([
                    ScriptedResponse::new(StatusCode::OK, Vec::new()).header("content-length", "0")
                ]);
            let mut builder = VercelArtifacts::default().access_token("sample-access-token");
            if let Some(endpoint) = endpoint {
                builder = builder.endpoint(endpoint);
            }
            if let Some(team_id) = team_id {
                builder = builder.team_id(team_id);
            }
            if let Some(team_slug) = team_slug {
                builder = builder.team_slug(team_slug);
            }
            let op = build_operator(builder, &transport);

            op.stat("key").await.unwrap();
            let requests = transport.requests();
            assert_eq!(requests.len(), 1);
            assert_eq!(requests[0].uri, expected_uri);
        }
    })
    .await
    .expect("test timed out");
}

#[tokio::test]
async fn write_and_read_through_operator() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let transport = LocalTransport::new([
            ScriptedResponse::new(StatusCode::OK, b"{}".to_vec()),
            ScriptedResponse::new(StatusCode::OK, b"hello".to_vec()).header("content-length", "5"),
        ]);
        let op = build_operator(
            VercelArtifacts::default().access_token("secret-token"),
            &transport,
        );

        op.write("artifact-1", b"hello".as_slice()).await.unwrap();
        let body = op.read("artifact-1").await.unwrap();
        assert_eq!(body.to_bytes().as_ref(), b"hello");

        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].method, Method::PUT);
        assert_eq!(
            requests[0].uri,
            "https://api.vercel.com/v8/artifacts/artifact-1"
        );
        assert_eq!(
            requests[0].authorization.as_deref(),
            Some("Bearer secret-token")
        );
        assert_eq!(
            requests[0].content_type.as_deref(),
            Some("application/octet-stream")
        );
        assert_eq!(requests[0].content_length.as_deref(), Some("5"));
        assert_eq!(requests[0].body, b"hello");

        assert_eq!(requests[1].method, Method::GET);
        assert_eq!(
            requests[1].uri,
            "https://api.vercel.com/v8/artifacts/artifact-1"
        );
        assert_eq!(
            requests[1].authorization.as_deref(),
            Some("Bearer secret-token")
        );
    })
    .await
    .expect("test timed out");
}

#[tokio::test]
async fn missing_artifact_is_classified_as_not_found() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let transport =
            LocalTransport::new([ScriptedResponse::new(StatusCode::NOT_FOUND, b"missing")]);
        let op = build_operator(
            VercelArtifacts::default().access_token("secret-token"),
            &transport,
        );

        let err = op.read("missing-artifact").await.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);
    })
    .await
    .expect("test timed out");
}

#[test]
fn missing_access_token_is_rejected() {
    let err = Operator::new(VercelArtifacts::default()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::ConfigInvalid);
}
