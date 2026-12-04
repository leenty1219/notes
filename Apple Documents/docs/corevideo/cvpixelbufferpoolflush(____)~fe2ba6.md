---
title: "CVPixelBufferPoolFlush(_:_:)"
path: /documentation/corevideo/cvpixelbufferpoolflush(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolflush(_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPixelBufferPoolFlush(_:_:)

*Function*

Frees pixel buffers from the pool based on the options that you specify.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
func CVPixelBufferPoolFlush(_ pool: CVPixelBufferPool, _ options: CVPixelBufferPoolFlushFlags)
```

## Parameters

- `pool`: The pixel buffer pool to free.
- `options`: Set to [`excessBuffers`](cvpixelbufferpoolflushflags/excessbuffers.md) to free all unused buffers regardless of their age. Pass an empty set to free only all aged-out buffers, or set it to [`excessBuffers`](cvpixelbufferpoolflushflags/excessbuffers.md) to free all unused buffers regardless of age.
