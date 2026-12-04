---
title: "sourcePixelBufferAttributes"
path: /documentation/avfoundation/avassetwriterinputtaggedpixelbuffergroupadaptor/sourcepixelbufferattributes
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputtaggedpixelbuffergroupadaptor/sourcepixelbufferattributes
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# sourcePixelBufferAttributes

*Instance Property*

The attributes of buffers that the adaptor’s pixel buffer pool vends.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var sourcePixelBufferAttributes: [String : any Sendable]? { get }
```

## Discussion

The value of this property is a dictionary containing pixel buffer attribute keys defined in `<CoreVideo/CVPixelBuffer.h>`.

## See Also

### Configuring the buffer pool

- [`pixelBufferPool`](pixelbufferpool.md) — A pixel buffer pool that vends and efficiently recycles the pixel buffers of tagged buffer groups. *(deprecated)*
