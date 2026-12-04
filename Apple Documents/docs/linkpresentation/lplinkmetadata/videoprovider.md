---
title: "videoProvider"
path: /documentation/linkpresentation/lplinkmetadata/videoprovider
url: https://developer.apple.com/documentation/linkpresentation/lplinkmetadata/videoprovider
kind: property
module: Link Presentation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# videoProvider

*Instance Property*

An object that retrieves data corresponding to a representative video for the URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var videoProvider: NSItemProvider? { get set }
```

## Discussion

The item provider returns a video that [`AVFoundation`](../../avfoundation.md) can play.

## See Also

### Getting the link’s video

- [`remoteVideoURL`](remotevideourl.md) — A remote URL corresponding to a representative video for the URL.
