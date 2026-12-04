---
title: "cancel()"
path: /documentation/linkpresentation/lpmetadataprovider/cancel()
url: https://developer.apple.com/documentation/linkpresentation/lpmetadataprovider/cancel()
kind: method
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 18.0+, visionOS 1.0+, watchOS 9.0+"
---

# cancel()

*Instance Method*

Cancels a metadata request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 18.0+, visionOS 1.0+, watchOS 9.0+

```swift
func cancel()
```

## Discussion

This method invokes the completion handler with the error code [`LPError.Code.metadataFetchCancelled`](../lperror/code/metadatafetchcancelled.md) if the request hasn’t already completed.

## See Also

### Fetching metadata

- [`startFetchingMetadata(for:completionHandler:)`](startfetchingmetadata(for_completionhandler_)-54z5i~b6b99b.md) — Fetches metadata for the given URL.
- [`shouldFetchSubresources`](shouldfetchsubresources.md) — A Boolean value indicating whether to download subresources specified by the metadata.
- [`timeout`](timeout.md) — The time interval after which the request automatically fails if it hasn’t already completed.
