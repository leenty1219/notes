---
title: "timeout"
path: /documentation/linkpresentation/lpmetadataprovider/timeout
url: https://developer.apple.com/documentation/linkpresentation/lpmetadataprovider/timeout
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 18.0+, visionOS 1.0+, watchOS 9.0+"
---

# timeout

*Instance Property*

The time interval after which the request automatically fails if it hasn’t already completed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 18.0+, visionOS 1.0+, watchOS 9.0+

```swift
var timeout: TimeInterval { get set }
```

## Discussion

The default timeout interval is 30 seconds. If a metadata fetch takes longer than the timeout interval, the completion handler is called with the error code [`LPError.Code.metadataFetchTimedOut`](../lperror/code/metadatafetchtimedout.md).

## See Also

### Fetching metadata

- [`startFetchingMetadata(for:completionHandler:)`](startfetchingmetadata(for_completionhandler_)-54z5i~b6b99b.md) — Fetches metadata for the given URL.
- [`cancel()`](cancel().md) — Cancels a metadata request.
- [`shouldFetchSubresources`](shouldfetchsubresources.md) — A Boolean value indicating whether to download subresources specified by the metadata.
