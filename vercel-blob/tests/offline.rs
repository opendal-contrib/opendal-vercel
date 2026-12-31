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

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::stream;
use http::header::{AUTHORIZATION, CONTENT_LENGTH};
use http::{Method, Request, Response, StatusCode, Uri};
use opendal_core::raw::percent_decode_path;
use opendal_core::{
    Buffer, ErrorKind, HttpBody, HttpTransport, HttpTransporter, OperationContext, Operator, Result,
};
use opendal_service_vercel_blob::VercelBlob;

#[derive(Clone, Debug)]
struct RecordedRequest {
    method: Method,
    uri: String,
    authorization: Option<String>,
    content_length: Option<String>,
    x_content_type: Option<String>,
    add_random_suffix: Option<String>,
    body: Vec<u8>,
}

#[derive(Default)]
struct State {
    blobs: BTreeMap<String, Vec<u8>>,
}

#[derive(Clone, Default)]
struct LocalBlobTransport {
    state: Arc<Mutex<State>>,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
}

impl LocalBlobTransport {
    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }

    fn blob_url(pathname: &str) -> String {
        format!("https://store.public.blob.vercel-storage.com/{pathname}")
    }

    fn path_from_url(url: &str) -> Option<String> {
        url.strip_prefix("https://store.public.blob.vercel-storage.com/")
            .map(str::to_string)
    }

    fn respond(
        status: StatusCode,
        headers: Vec<(&'static str, String)>,
        body: impl Into<Vec<u8>>,
    ) -> Response<HttpBody> {
        let body = body.into();
        let len = body.len() as u64;
        let mut builder = Response::builder().status(status);
        for (name, value) in headers {
            builder = builder.header(name, value);
        }
        builder
            .body(HttpBody::new(
                stream::iter([Ok(Buffer::from(body))]),
                Some(len),
            ))
            .unwrap()
    }

    fn blob_json(pathname: &str, size: u64) -> String {
        format!(
            r#"{{"url":"{}","pathname":"{pathname}","size":{size},"uploadedAt":"2026-01-01T00:00:00Z","contentDisposition":"inline","contentType":"text/plain"}}"#,
            Self::blob_url(pathname)
        )
    }
}

fn query_value(uri: &Uri, key: &str) -> Option<String> {
    uri.query()?
        .split('&')
        .filter(|pair| !pair.is_empty())
        .find_map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode_path(name) == key).then(|| percent_decode_path(value))
        })
}

impl HttpTransport for LocalBlobTransport {
    async fn fetch(&self, req: Request<Buffer>) -> Result<Response<HttpBody>> {
        let (parts, body) = req.into_parts();
        let body = body.to_bytes().to_vec();
        let header = |name: &str| {
            parts
                .headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
        };
        self.requests.lock().unwrap().push(RecordedRequest {
            method: parts.method.clone(),
            uri: parts.uri.to_string(),
            authorization: parts
                .headers
                .get(AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string),
            content_length: parts
                .headers
                .get(CONTENT_LENGTH)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string),
            x_content_type: header("x-content-type"),
            add_random_suffix: header("x-add-random-suffix"),
            body: body.clone(),
        });

        let uri = parts.uri;
        let method = parts.method;

        if method == Method::GET && uri.host() == Some("store.public.blob.vercel-storage.com") {
            let path = percent_decode_path(uri.path().trim_start_matches('/'));
            let state = self.state.lock().unwrap();
            return match state.blobs.get(&path) {
                Some(data) => Ok(Self::respond(
                    StatusCode::OK,
                    vec![
                        ("content-length", data.len().to_string()),
                        ("content-type", "text/plain".to_string()),
                    ],
                    data.clone(),
                )),
                None => Ok(Self::respond(StatusCode::NOT_FOUND, vec![], Vec::new())),
            };
        }

        if method == Method::GET && uri.host() == Some("blob.vercel-storage.com") {
            if let Some(url) = query_value(&uri, "url") {
                let pathname = Self::path_from_url(&url).unwrap_or_default();
                let state = self.state.lock().unwrap();
                let Some(data) = state.blobs.get(&pathname) else {
                    return Ok(Self::respond(StatusCode::NOT_FOUND, vec![], Vec::new()));
                };
                return Ok(Self::respond(
                    StatusCode::OK,
                    vec![],
                    Self::blob_json(&pathname, data.len() as u64).into_bytes(),
                ));
            }

            let prefix = query_value(&uri, "prefix").unwrap_or_default();
            let state = self.state.lock().unwrap();
            let blobs = state
                .blobs
                .iter()
                .filter(|(pathname, _)| pathname.starts_with(&prefix))
                .map(|(pathname, data)| Self::blob_json(pathname, data.len() as u64))
                .collect::<Vec<_>>()
                .join(",");
            let json = format!(r#"{{"hasMore":false,"cursor":null,"blobs":[{blobs}]}}"#);
            return Ok(Self::respond(StatusCode::OK, vec![], json.into_bytes()));
        }

        if method == Method::PUT && uri.host() == Some("blob.vercel-storage.com") {
            let target = percent_decode_path(uri.path().trim_start_matches('/'));
            let mut state = self.state.lock().unwrap();
            if let Some(from_url) = query_value(&uri, "fromUrl") {
                let Some(source) = Self::path_from_url(&from_url) else {
                    return Ok(Self::respond(StatusCode::BAD_REQUEST, vec![], Vec::new()));
                };
                let Some(data) = state.blobs.get(&source).cloned() else {
                    return Ok(Self::respond(StatusCode::NOT_FOUND, vec![], Vec::new()));
                };
                state.blobs.insert(target, data);
            } else {
                state.blobs.insert(target, body);
            }
            return Ok(Self::respond(StatusCode::OK, vec![], b"{}".to_vec()));
        }

        if method == Method::POST && uri.path() == "/delete" {
            let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
            let mut state = self.state.lock().unwrap();
            for url in value["urls"].as_array().unwrap() {
                if let Some(pathname) = url.as_str().and_then(Self::path_from_url) {
                    state.blobs.remove(&pathname);
                }
            }
            return Ok(Self::respond(StatusCode::OK, vec![], b"{}".to_vec()));
        }

        Ok(Self::respond(
            StatusCode::METHOD_NOT_ALLOWED,
            vec![],
            Vec::new(),
        ))
    }
}

fn build_operator(root: &str, token: &str, transport: &LocalBlobTransport) -> Result<Operator> {
    let ctx = OperationContext::new().with_http_transport(HttpTransporter::new(transport.clone()));
    Ok(Operator::new(VercelBlob::default().root(root).token(token))?.with_context(ctx))
}

#[tokio::test]
async fn root_and_token_drive_operator_roundtrip() {
    tokio::time::timeout(Duration::from_secs(10), async {
        let transport = LocalBlobTransport::default();
        let op = build_operator("/path/to/dir", "sample-blob-token", &transport).unwrap();
        let payload = b"blob payload";

        op.write_with("file.txt", payload.as_slice())
            .content_type("text/plain")
            .await
            .unwrap();

        let meta = op.stat("file.txt").await.unwrap();
        assert_eq!(meta.content_length(), payload.len() as u64);
        assert_eq!(meta.content_type(), Some("text/plain"));

        let body = op.read("file.txt").await.unwrap();
        assert_eq!(body.to_bytes().as_ref(), payload);

        let entries = op.list("/").await.unwrap();
        let paths: Vec<_> = entries.iter().map(|entry| entry.path()).collect();
        assert_eq!(paths, vec!["file.txt"]);

        op.copy("file.txt", "copy.txt").await.unwrap();
        assert_eq!(
            op.read("copy.txt").await.unwrap().to_bytes().as_ref(),
            payload
        );

        let entries = op.list("/").await.unwrap();
        let mut paths: Vec<_> = entries
            .iter()
            .map(|entry| entry.path().to_string())
            .collect();
        paths.sort();
        assert_eq!(paths, vec!["copy.txt", "file.txt"]);

        op.delete("copy.txt").await.unwrap();
        assert_eq!(
            op.stat("copy.txt").await.unwrap_err().kind(),
            ErrorKind::NotFound
        );
        op.delete("file.txt").await.unwrap();
        assert!(op.list("/").await.unwrap().is_empty());

        let requests = transport.requests();
        assert!(!requests.is_empty());
        assert_eq!(requests[0].method, Method::PUT);
        assert_eq!(
            requests[0].uri,
            "https://blob.vercel-storage.com/path/to/dir/file.txt"
        );
        assert_eq!(
            requests[0].authorization.as_deref(),
            Some("Bearer sample-blob-token")
        );
        assert_eq!(requests[0].add_random_suffix.as_deref(), Some("0"));
        assert_eq!(requests[0].x_content_type.as_deref(), Some("text/plain"));
        assert_eq!(
            requests[0].content_length.as_deref(),
            Some(payload.len().to_string().as_str())
        );
        assert_eq!(requests[0].body, payload);

        for request in &requests {
            if request.uri.starts_with("https://blob.vercel-storage.com") {
                assert_eq!(
                    request.authorization.as_deref(),
                    Some("Bearer sample-blob-token"),
                    "API request lacked bearer token: {}",
                    request.uri
                );
            }
            if request
                .uri
                .starts_with("https://store.public.blob.vercel-storage.com")
            {
                assert_eq!(
                    request.authorization, None,
                    "data download must not send bearer token"
                );
            }
        }
        assert!(requests.iter().any(|request| {
            request.method == Method::GET
                && request
                    .uri
                    .starts_with("https://store.public.blob.vercel-storage.com/")
        }));
    })
    .await
    .expect("test timed out");
}

#[test]
fn missing_or_empty_token_is_rejected() {
    let err = Operator::new(VercelBlob::default()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::ConfigInvalid);

    let err = Operator::new(VercelBlob::default().token("")).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::ConfigInvalid);
}
