---
title: "metadataFetchFailed"
path: /documentation/linkpresentation/lperror/metadatafetchfailed
url: https://developer.apple.com/documentation/linkpresentation/lperror/metadatafetchfailed
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# metadataFetchFailed

*Type Property*

An error indicating that a metadata fetch failed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var metadataFetchFailed: LPError.Code { get }
```

## See Also

### Error codes

- [`metadataFetchCancelled`](metadatafetchcancelled.md) — An error indicating that the metadata fetch was canceled by the client.
- [`metadataFetchTimedOut`](metadatafetchtimedout.md) — An error indicating that the metadata fetch took longer than allowed.
- [`unknown`](unknown.md)
- [`LPError.Code`](code.md) — Possible error values that can be returned from LinkPresentation APIs.
