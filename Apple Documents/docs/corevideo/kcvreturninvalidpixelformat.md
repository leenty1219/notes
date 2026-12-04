---
title: "kCVReturnInvalidPixelFormat"
path: /documentation/corevideo/kcvreturninvalidpixelformat
url: https://developer.apple.com/documentation/corevideo/kcvreturninvalidpixelformat
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnInvalidPixelFormat

*Global Variable*

The buffer does not support the specified pixel format.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnInvalidPixelFormat: CVReturn { get }
```

## See Also

### Pixel Buffer

- [`kCVReturnInvalidPixelBufferAttributes`](kcvreturninvalidpixelbufferattributes.md) — A buffer cannot be created with the specified attributes.
- [`kCVReturnInvalidSize`](kcvreturninvalidsize.md) — The buffer cannot support the requested buffer size (usually too big).
- [`kCVReturnPixelBufferNotMetalCompatible`](kcvreturnpixelbuffernotmetalcompatible.md) — The pixel buffer is not compatible with Metal due to an unsupported buffer size, pixel format, or attribute.
- [`kCVReturnPixelBufferNotOpenGLCompatible`](kcvreturnpixelbuffernotopenglcompatible.md) — The pixel buffer is not compatible with OpenGL due to an unsupported buffer size, pixel format, or attribute.
