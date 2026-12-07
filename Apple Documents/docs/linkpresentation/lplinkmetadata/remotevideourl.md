---
title: "remoteVideoURL"
path: /documentation/linkpresentation/lplinkmetadata/remotevideourl
url: https://developer.apple.com/documentation/linkpresentation/lplinkmetadata/remotevideourl
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# remoteVideoURL

*Instance Property*

A remote URL corresponding to a representative video for the URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var remoteVideoURL: URL? { get set }
```

## Discussion

This may reference a remote video file that [`AVFoundation`](../../avfoundation.md) can stream.

## See Also

### Getting the link’s video

- [`videoProvider`](videoprovider.md) — An object that retrieves data corresponding to a representative video for the URL.
