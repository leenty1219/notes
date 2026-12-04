---
title: "CVPixelBufferPoolGetTypeID()"
path: /documentation/corevideo/cvpixelbufferpoolgettypeid()
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolgettypeid()
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferPoolGetTypeID()

*Function*

Returns the Core Foundation type identifier of the pixel buffer pool type.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferPoolGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation type identifier for this pixel buffer.

## See Also

### Inspecting pools

- [`CVPixelBufferPoolGetAttributes(_:)`](cvpixelbufferpoolgetattributes(__)~7518ff.md) — The pool attributes dictionary for a pixel buffer pool.
- [`CVPixelBufferPoolGetPixelBufferAttributes(_:)`](cvpixelbufferpoolgetpixelbufferattributes(__)~ff80f7.md) — The attributes of pixel buffers which the system creates using the pool you specify.
