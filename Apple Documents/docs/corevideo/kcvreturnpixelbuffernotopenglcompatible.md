---
title: "kCVReturnPixelBufferNotOpenGLCompatible"
path: /documentation/corevideo/kcvreturnpixelbuffernotopenglcompatible
url: https://developer.apple.com/documentation/corevideo/kcvreturnpixelbuffernotopenglcompatible
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnPixelBufferNotOpenGLCompatible

*Global Variable*

The pixel buffer is not compatible with OpenGL due to an unsupported buffer size, pixel format, or attribute.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnPixelBufferNotOpenGLCompatible: CVReturn { get }
```

## See Also

### Pixel Buffer

- [`kCVReturnInvalidPixelBufferAttributes`](kcvreturninvalidpixelbufferattributes.md) — A buffer cannot be created with the specified attributes.
- [`kCVReturnInvalidPixelFormat`](kcvreturninvalidpixelformat.md) — The buffer does not support the specified pixel format.
- [`kCVReturnInvalidSize`](kcvreturninvalidsize.md) — The buffer cannot support the requested buffer size (usually too big).
- [`kCVReturnPixelBufferNotMetalCompatible`](kcvreturnpixelbuffernotmetalcompatible.md) — The pixel buffer is not compatible with Metal due to an unsupported buffer size, pixel format, or attribute.
