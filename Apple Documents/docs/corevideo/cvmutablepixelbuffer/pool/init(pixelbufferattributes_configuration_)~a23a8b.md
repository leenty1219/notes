---
title: "init(pixelBufferAttributes:configuration:)"
path: /documentation/corevideo/cvmutablepixelbuffer/pool/init(pixelbufferattributes:configuration:)
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/pool/init(pixelbufferattributes:configuration:)
kind: init
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(pixelBufferAttributes:configuration:)

*Initializer*

Create a new pixel buffer pool which creates pixel buffers using `pixelBufferAttributes`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(pixelBufferAttributes attributes: CVPixelBufferCreationAttributes, configuration: CVMutablePixelBuffer.Pool.Configuration = .init()) throws
```

## Parameters

- `configuration`: Change how the pool allocates and reuses pixel buffer backings.
