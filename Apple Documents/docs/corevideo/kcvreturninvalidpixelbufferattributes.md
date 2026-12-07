---
title: "kCVReturnInvalidPixelBufferAttributes"
path: /documentation/corevideo/kcvreturninvalidpixelbufferattributes
url: https://developer.apple.com/documentation/corevideo/kcvreturninvalidpixelbufferattributes
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnInvalidPixelBufferAttributes

*Global Variable*

A buffer cannot be created with the specified attributes.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnInvalidPixelBufferAttributes: CVReturn { get }
```

## See Also

### Pixel Buffer

- [`kCVReturnInvalidPixelFormat`](kcvreturninvalidpixelformat.md) — The buffer does not support the specified pixel format.
- [`kCVReturnInvalidSize`](kcvreturninvalidsize.md) — The buffer cannot support the requested buffer size (usually too big).
- [`kCVReturnPixelBufferNotMetalCompatible`](kcvreturnpixelbuffernotmetalcompatible.md) — The pixel buffer is not compatible with Metal due to an unsupported buffer size, pixel format, or attribute.
- [`kCVReturnPixelBufferNotOpenGLCompatible`](kcvreturnpixelbuffernotopenglcompatible.md) — The pixel buffer is not compatible with OpenGL due to an unsupported buffer size, pixel format, or attribute.
