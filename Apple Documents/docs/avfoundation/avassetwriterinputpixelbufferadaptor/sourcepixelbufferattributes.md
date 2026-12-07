---
title: "sourcePixelBufferAttributes"
path: /documentation/avfoundation/avassetwriterinputpixelbufferadaptor/sourcepixelbufferattributes
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputpixelbufferadaptor/sourcepixelbufferattributes
kind: property
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# sourcePixelBufferAttributes

*Instance Property*

The attributes of the pixel buffers that the pool contains.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var sourcePixelBufferAttributes: [String : any Sendable]? { get }
```

## See Also

### Accessing the pool

- [`pixelBufferPool`](pixelbufferpool.md) — A pool of pixel buffers to append to the adaptor’s input. *(deprecated)*
