---
title: "shouldFetchSubresources"
path: /documentation/linkpresentation/lpmetadataprovider/shouldfetchsubresources
url: https://developer.apple.com/documentation/linkpresentation/lpmetadataprovider/shouldfetchsubresources
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 18.0+, visionOS 1.0+, watchOS 9.0+"
---

# shouldFetchSubresources

*Instance Property*

A Boolean value indicating whether to download subresources specified by the metadata.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 18.0+, visionOS 1.0+, watchOS 9.0+

```swift
var shouldFetchSubresources: Bool { get set }
```

## Discussion

Subresources include the icon, image, or video. When set to `false`, the returned [`LPLinkMetadata`](../lplinkmetadata.md) object consists only of metadata retrieved from the main resource identified by the url passed to [`startFetchingMetadata(for:completionHandler:)`](startfetchingmetadata(for_completionhandler_)-54z5i~b6b99b.md).

The default value is `true`.

## See Also

### Fetching metadata

- [`startFetchingMetadata(for:completionHandler:)`](startfetchingmetadata(for_completionhandler_)-54z5i~b6b99b.md) — Fetches metadata for the given URL.
- [`cancel()`](cancel().md) — Cancels a metadata request.
- [`timeout`](timeout.md) — The time interval after which the request automatically fails if it hasn’t already completed.
