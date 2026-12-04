---
title: "CVPixelBuffer"
path: /documentation/corevideo/cvpixelbuffer
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffer
kind: typealias
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPixelBuffer

*Type Alias*

A reference to a Core Video pixel buffer object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
typealias CVPixelBuffer = CVImageBuffer
```

## Discussion

The pixel buffer stores an image in main memory.

## See Also

### Data Types

- [`CVPixelBufferLockFlags`](cvpixelbufferlockflags.md) — The flags to pass to [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) and [`CVPixelBufferUnlockBaseAddress(_:_:)`](cvpixelbufferunlockbaseaddress(____)~98a37c.md).
- [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) — A structure for describing planar components.
- [`CVPlanarPixelBufferInfo`](cvplanarpixelbufferinfo.md) — A structure for describing planar buffers.
- [`CVPlanarPixelBufferInfo_YCbCrPlanar`](cvplanarpixelbufferinfo_ycbcrplanar.md) — A structure for describing YCbCr planar buffers.
- [`CVPlanarPixelBufferInfo_YCbCrBiPlanar`](cvplanarpixelbufferinfo_ycbcrbiplanar.md) — A structure for describing YCbCr biplanar buffers.
