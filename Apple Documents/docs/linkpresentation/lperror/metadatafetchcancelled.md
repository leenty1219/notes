---
title: "metadataFetchCancelled"
path: /documentation/linkpresentation/lperror/metadatafetchcancelled
url: https://developer.apple.com/documentation/linkpresentation/lperror/metadatafetchcancelled
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# metadataFetchCancelled

*Type Property*

An error indicating that the metadata fetch was canceled by the client.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var metadataFetchCancelled: LPError.Code { get }
```

## See Also

### Error codes

- [`metadataFetchFailed`](metadatafetchfailed.md) — An error indicating that a metadata fetch failed.
- [`metadataFetchTimedOut`](metadatafetchtimedout.md) — An error indicating that the metadata fetch took longer than allowed.
- [`unknown`](unknown.md)
- [`LPError.Code`](code.md) — Possible error values that can be returned from LinkPresentation APIs.
