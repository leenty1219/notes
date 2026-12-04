---
title: "CVPixelBufferPoolGetAttributes(_:)"
path: /documentation/corevideo/cvpixelbufferpoolgetattributes(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolgetattributes(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferPoolGetAttributes(_:)

*Function*

The pool attributes dictionary for a pixel buffer pool.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferPoolGetAttributes(_ pool: CVPixelBufferPool) -> CFDictionary?
```

## Parameters

- `pool`: The pixel buffer pool that contains the attributes to retrieve.

## Return Value

A Core Foundation dictionary containing the pool attributes, or [`nil`](../objectivec/nil-227m0.md) if the function fails.

## See Also

### Inspecting pools

- [`CVPixelBufferPoolGetPixelBufferAttributes(_:)`](cvpixelbufferpoolgetpixelbufferattributes(__)~ff80f7.md) — The attributes of pixel buffers which the system creates using the pool you specify.
- [`CVPixelBufferPoolGetTypeID()`](cvpixelbufferpoolgettypeid().md) — Returns the Core Foundation type identifier of the pixel buffer pool type.
