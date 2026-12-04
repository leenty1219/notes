---
title: "kCVReturnInvalidSize"
path: /documentation/corevideo/kcvreturninvalidsize
url: https://developer.apple.com/documentation/corevideo/kcvreturninvalidsize
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnInvalidSize

*Global Variable*

The buffer cannot support the requested buffer size (usually too big).

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnInvalidSize: CVReturn { get }
```

## See Also

### Pixel Buffer

- [`kCVReturnInvalidPixelBufferAttributes`](kcvreturninvalidpixelbufferattributes.md) — A buffer cannot be created with the specified attributes.
- [`kCVReturnInvalidPixelFormat`](kcvreturninvalidpixelformat.md) — The buffer does not support the specified pixel format.
- [`kCVReturnPixelBufferNotMetalCompatible`](kcvreturnpixelbuffernotmetalcompatible.md) — The pixel buffer is not compatible with Metal due to an unsupported buffer size, pixel format, or attribute.
- [`kCVReturnPixelBufferNotOpenGLCompatible`](kcvreturnpixelbuffernotopenglcompatible.md) — The pixel buffer is not compatible with OpenGL due to an unsupported buffer size, pixel format, or attribute.
