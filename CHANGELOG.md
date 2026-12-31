# Changelog

## [Unreleased]

### Fixed

- Decode Vercel Blob error responses as JSON and return the service error code with its optional message, falling back to the raw response body for non-JSON payloads. Remove the unused `quick-xml` dependency.
