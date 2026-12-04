---
title: "sourcePixelBufferAttributes"
path: /documentation/avfoundation/avassetwriterinput/pixelbufferreceiver/sourcepixelbufferattributes
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/pixelbufferreceiver/sourcepixelbufferattributes
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# sourcePixelBufferAttributes

*Instance Property*

The pixel buffer attributes of pixel buffers that will be vended by the receiver’s pixel buffer pool.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var sourcePixelBufferAttributes: CVPixelBufferCreationAttributes? { get }
```

## See Also

### Accessing the pixel buffer pool

- [`pixelBufferPool`](pixelbufferpool.md) — A pixel buffer pool that will vend and efficiently recycle pixel buffer objects that can be appended to the receiver.
